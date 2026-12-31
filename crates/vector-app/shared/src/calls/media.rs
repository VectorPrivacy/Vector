//! The media engine: microphone to Opus datagrams, datagrams to the speaker.
//!
//! Everything runs at `ENGINE_RATE` in 20 ms frames, captured mono and played stereo. Two
//! rings cross the audio callbacks: the microphone's samples come in on one, and what the
//! mixer is about to play goes out on another so the echo canceller has its reference.

use super::aec::{EchoCanceller, SpeexAec};
use super::cleanup::VoiceCleanup;
use super::codec::{Decoder, Encoder, ShareEncoder};
use super::settings::AudioSettings;
use super::declick::Declicker;
use super::gate::{Pause, SpeechGate};
use super::jitter::{Jitter, Pop, MAX_PLC_RUN};
use super::rate::{LinkSample, MeshRate, RateControl, HOLD_PROBE_EVERY, START_KBPS};
use super::resample::Resampler;
use super::ring::SpscRing;
use super::settings;
use super::spatial::{Ear, Scene};
use super::transport::{pack, pack_voice, unpack, FLAG_MUTED, FLAG_SHARE, FLAG_SPARSE_OK};
use super::{AEC_TAIL_MS, ENGINE_RATE, FRAME, FRAME_MS};
pub use super::stats::MediaStats;
pub use vector_core::calls::share::ShareInput;
use vector_core::calls::platform::CallAudio;
use crate::audio_engine::{AudioEngine, LiveLink};
use crate::audio_io;
use iroh::endpoint::Connection;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Milliseconds on a clock that starts with the process: what the jitter buffer times by.
pub(crate) fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// A mesh uploads each frame once per peer, so a voice Channel climbs no higher than a
/// 1:1 call starts.
const VOICE_MAX_KBPS: u32 = START_KBPS;

/// The least the decoder keeps in the play ring ahead of the speaker. Small on purpose:
/// the jitter buffer holds the margin, the ring only covers the callback's stride.
const PLAY_AHEAD_MS: u32 = 30;

/// The play ring's target in frames at `out_rate`: the device's largest callback plus one
/// decoded frame, since Linux devices often ask for more than `PLAY_AHEAD_MS` at a time.
pub(crate) fn play_ahead(out_rate: u32) -> usize {
    let frame = out_rate * FRAME_MS / 1000;
    let most = out_rate / 2;
    (out_rate * PLAY_AHEAD_MS / 1000).max(crate::audio_engine::output_stride() + frame).min(most) as usize
}

/// Interleaved stereo frames at the engine rate onto a stereo ring at the device rate.
pub(crate) struct StereoOut {
    l: Resampler,
    r: Resampler,
    split: ([f32; FRAME], [f32; FRAME]),
    out: (Vec<f32>, Vec<f32>),
    interleaved: Vec<f32>,
}

impl StereoOut {
    pub(crate) fn new(out_rate: u32) -> Self {
        Self {
            l: Resampler::new(ENGINE_RATE, out_rate),
            r: Resampler::new(ENGINE_RATE, out_rate),
            split: ([0.0; FRAME], [0.0; FRAME]),
            out: (Vec::with_capacity(4096), Vec::with_capacity(4096)),
            interleaved: Vec::with_capacity(8192),
        }
    }

    /// One frame of FRAME * 2 interleaved samples in [-1, 1], resampled and pushed to `ring`.
    pub(crate) fn push(&mut self, frame: &[f32], ring: &SpscRing) {
        debug_assert_eq!(frame.len(), FRAME * 2);
        for (i, lr) in frame.chunks_exact(2).enumerate() {
            self.split.0[i] = lr[0];
            self.split.1[i] = lr[1];
        }
        self.l.process(&self.split.0, &mut self.out.0);
        self.r.process(&self.split.1, &mut self.out.1);
        self.interleaved.clear();
        for (l, r) in self.out.0.iter().zip(self.out.1.iter()) {
            self.interleaved.push(*l);
            self.interleaved.push(*r);
        }
        ring.push(&self.interleaved);
        self.out.0.clear();
        self.out.1.clear();
    }
}

/// Where captured frames go: one call's peer, or everyone in a voice Channel's call, each with
/// the counters its receiver keeps.
#[derive(Clone)]
pub(crate) enum Outbound {
    One(Connection),
    Many(Arc<Mutex<Vec<VoiceLink>>>, Arc<Mutex<Option<Arc<Scene>>>>),
}

/// One peer of a voice Channel as the sender sees them.
pub(crate) struct VoiceLink {
    pub endpoint: [u8; 32],
    pub conn: Connection,
    pub stats: Arc<MediaStats>,
    pub ear: Ear,
}

impl Outbound {
    /// Once per frame, before encoding it: who is near enough to be sent it. False when nobody is.
    fn aim(&self) -> bool {
        let Outbound::Many(links, scene) = self else { return true };
        let scene = scene.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut any = false;
        for l in links.lock().unwrap_or_else(|e| e.into_inner()).iter_mut() {
            any |= l.ear.listens(scene.as_deref(), &l.endpoint);
        }
        any
    }

    /// `lean` goes instead of `datagram` to the links it names, by stable id, and a `held` link
    /// gets only `probe`, when there is one. A peer out of earshot gets `empty`. A peer that
    /// takes a sparse stream is sent nothing outside `due`, which a voice Channel judges per
    /// peer from whether the frame is `quiet`.
    #[allow(clippy::too_many_arguments)]
    fn send(&self, datagram: bytes::Bytes, quiet: bool, due: bool, empty: &bytes::Bytes, lean: Option<(bytes::Bytes, &[u64])>, held: &[u64], probe: Option<&bytes::Bytes>, stats: &MediaStats) {
        let sent = |c: &Connection, d: bytes::Bytes| match c.send_datagram(d) {
            Ok(()) => stats.sent.fetch_add(1, Ordering::Relaxed),
            Err(_) => stats.send_dropped.fetch_add(1, Ordering::Relaxed),
        };
        let to = |c: &Connection, peer: &MediaStats, due: bool, inside: bool| {
            let id = c.stable_id() as u64;
            if held.binary_search(&id).is_ok() {
                if let Some(p) = probe {
                    sent(c, p.clone());
                }
                return;
            }
            if !due && peer.peer_sparse.load(Ordering::Relaxed) {
                return;
            }
            match &lean {
                _ if !inside => sent(c, empty.clone()),
                Some((l, links)) if links.binary_search(&id).is_ok() => sent(c, l.clone()),
                _ => sent(c, datagram.clone()),
            };
        };
        match self {
            Outbound::One(c) => to(c, stats, due, true),
            Outbound::Many(links, _) => {
                for l in links.lock().unwrap_or_else(|e| e.into_inner()).iter_mut() {
                    let due = l.ear.due(quiet);
                    to(&l.conn, &l.stats, due, l.ear.inside());
                }
            }
        }
    }

    /// The one connection a 1:1 call tunes its rate and link simulation to.
    fn one(&self) -> Option<&Connection> {
        match self {
            Outbound::One(c) => Some(c),
            Outbound::Many(..) => None,
        }
    }
}

/// A frame's loudness on a 0 to 1 scale: -60 dBFS is silence, 0 dBFS full.
pub(crate) fn level_of(frame: &[i16]) -> f32 {
    let sum: f64 = frame.iter().map(|s| (*s as f64).powi(2)).sum();
    let rms = (sum / frame.len().max(1) as f64).sqrt() / 32768.0;
    if rms <= 0.0 {
        return 0.0;
    }
    let db = 20.0 * rms.log10();
    ((db + 60.0) / 60.0).clamp(0.0, 1.0) as f32
}

pub struct MediaEngine {
    stop: Arc<AtomicBool>,
    pub muted: Arc<AtomicBool>,
    /// False when the call went ahead without a microphone (access refused, or none there).
    mic: Arc<AtomicBool>,
    pub stats: Arc<MediaStats>,
    pub link: Arc<LiveLink>,
    on_mixer: bool,
    threads: Vec<std::thread::JoinHandle<()>>,
    rx_task: Option<tokio::task::JoinHandle<()>>,
}

impl MediaEngine {
    /// With a connection this is a call; without one it is a microphone test: the
    /// same capture chain, levels only, nothing sent and nothing played.
    /// `stats` carries the counters across a restart: the liveness check and the
    /// stats UI hold one Arc for the call's life, and fresh ones would read as a
    /// peer gone silent.
    pub fn start(
        conn: Option<Connection>,
        volume: f32,
        stats: Option<Arc<MediaStats>>,
        share: Option<Arc<ShareInput>>,
        share_volume: f32,
    ) -> Result<Self, String> {
        let mixer = AudioEngine::get()?;
        let out_rate = mixer.device_sample_rate()?;
        let link = Arc::new(LiveLink {
            play: SpscRing::new(out_rate as usize * 2),
            tap: SpscRing::new(out_rate as usize),
            gain: std::sync::atomic::AtomicU32::new(volume.to_bits()),
            share_play: SpscRing::new(out_rate as usize * 2),
            share_tap: SpscRing::new(out_rate as usize),
            share_gain: std::sync::atomic::AtomicU32::new(share_volume.to_bits()),
        });
        let on_mixer = conn.is_some();
        if on_mixer {
            mixer.attach_live(Arc::clone(&link))?;
        }
        settings::load();

        let stop = Arc::new(AtomicBool::new(false));
        let muted = Arc::new(AtomicBool::new(false));
        let mic = Arc::new(AtomicBool::new(true));
        let stats = stats.unwrap_or_else(|| Arc::new(MediaStats::default()));
        let jitter = Arc::new(Mutex::new(Jitter::default()));
        let share_jitter = Arc::new(Mutex::new(Jitter::default()));

        // Capture: the thread owns the cpal stream (it is not Send) and runs the encode loop.
        let spawn_capture = |mic_wanted: bool, abandoned: Arc<AtomicBool>| {
            let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), String>>();
            let stop = Arc::clone(&stop);
            let muted = Arc::clone(&muted);
            let mic = Arc::clone(&mic);
            let stats = Arc::clone(&stats);
            let link = Arc::clone(&link);
            let out = conn.clone().map(Outbound::One);
            std::thread::Builder::new()
                .name("calls-capture".into())
                .spawn(move || capture_thread(out, link, out_rate, stop, muted, mic, stats, ready_tx, mic_wanted, abandoned))
                .map(|t| (t, ready_rx))
                .map_err(|e| e.to_string())
        };
        let fail = |e: String| {
            if on_mixer {
                mixer.detach_live();
            }
            stop.store(true, Ordering::SeqCst);
            Err(e)
        };
        let abandoned = Arc::new(AtomicBool::new(false));
        let (mut capture, ready_rx) = spawn_capture(true, Arc::clone(&abandoned))?;
        match ready_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                let _ = capture.join();
                return fail(e);
            }
            // A microphone stuck opening (a device mid-unplug) never ends a call: that attempt
            // is left to exit when it returns, and the call goes on muted.
            Err(_) if conn.is_some() => {
                abandoned.store(true, Ordering::SeqCst);
                vector_core::log_warn!("[Calls] the microphone did not open in time, the call goes on muted");
                mic.store(false, Ordering::Relaxed);
                let (silent, ready_rx) = spawn_capture(false, Arc::new(AtomicBool::new(false)))?;
                match ready_rx.recv_timeout(Duration::from_secs(5)) {
                    Ok(Ok(())) => capture = silent,
                    Ok(Err(e)) => return fail(e),
                    Err(_) => return fail("audio did not start".into()),
                }
            }
            Err(_) => return fail("microphone did not start".into()),
        }

        let Some(conn) = conn else {
            return Ok(Self { stop, muted, mic, stats, link, on_mixer, threads: vec![capture], rx_task: None });
        };

        // Receive: datagrams into the jitter buffers until the connection closes; the
        // voice and the shared screen's sound each keep their own.
        let rx_task = {
            let jitter = Arc::clone(&jitter);
            let share_jitter = Arc::clone(&share_jitter);
            let stats = Arc::clone(&stats);
            let conn = conn.clone();
            vector_core::db::spawn_bound(async move {
                while let Ok(datagram) = conn.read_datagram().await {
                    if let Some(frame) = unpack(&datagram) {
                        if frame.flags & FLAG_SHARE != 0 {
                            stats.share_received.fetch_add(1, Ordering::Relaxed);
                            let mut j = share_jitter.lock().unwrap_or_else(|e| e.into_inner());
                            j.push(frame.seq, frame.ts_ms, false, frame.payload, now_ms(), &stats);
                        } else {
                            stats.received.fetch_add(1, Ordering::Relaxed);
                            if frame.flags & FLAG_SPARSE_OK != 0 {
                                stats.peer_sparse.store(true, Ordering::Relaxed);
                            }
                            let mut j = jitter.lock().unwrap_or_else(|e| e.into_inner());
                            j.push(frame.seq, frame.ts_ms, frame.flags & FLAG_MUTED != 0, frame.payload, now_ms(), &stats);
                        }
                    }
                }
            })
        };

        // Playout: decode into the play ring as the speaker drains it.
        let playout = {
            let stop = Arc::clone(&stop);
            let stats = Arc::clone(&stats);
            let link = Arc::clone(&link);
            std::thread::Builder::new()
                .name("calls-playout".into())
                .spawn(move || playout_thread(link, out_rate, jitter, stop, stats))
                .map_err(|e| e.to_string())?
        };

        // The shared screen's sound, both ways.
        let share_out = {
            let stop = Arc::clone(&stop);
            let stats = Arc::clone(&stats);
            let link = Arc::clone(&link);
            std::thread::Builder::new()
                .name("calls-share-playout".into())
                .spawn(move || share_playout_thread(link, out_rate, share_jitter, stop, stats))
                .map_err(|e| e.to_string())?
        };
        let mut threads = vec![capture, playout, share_out];
        if let Some(share) = share {
            let stop = Arc::clone(&stop);
            let stats = Arc::clone(&stats);
            let link = Arc::clone(&link);
            let conn = conn.clone();
            let t = std::thread::Builder::new()
                .name("calls-share".into())
                .spawn(move || share_thread(conn, share, link, out_rate, stop, stats))
                .map_err(|e| e.to_string())?;
            threads.push(t);
        }

        Ok(Self { stop, muted, mic, stats, link, on_mixer, threads, rx_task: Some(rx_task) })
    }
}

impl CallAudio for MediaEngine {
    fn stats(&self) -> Arc<MediaStats> {
        Arc::clone(&self.stats)
    }
    fn set_muted(&self, on: bool) {
        self.muted.store(on, Ordering::Relaxed);
    }
    fn has_mic(&self) -> bool {
        self.mic.load(Ordering::Relaxed)
    }
    fn set_volume(&self, volume: f32) {
        self.link.set_gain(volume);
    }
    fn set_share_volume(&self, volume: f32) {
        self.link.set_share_gain(volume);
    }
}

impl Drop for MediaEngine {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.rx_task.take() {
            t.abort();
        }
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
        if self.on_mixer {
            if let Ok(mixer) = AudioEngine::get() {
                mixer.detach_live();
            }
        }
    }
}

/// Debug builds only: `VECTOR_CALL_NETSIM=delay_ms,jitter_ms,loss_pct` holds each outgoing
/// datagram for delay plus a random share of jitter, drops the given percentage, and lets
/// the random delays reorder, so a bad link can be heard on a good one.
struct NetSim {
    delay: Duration,
    jitter: Duration,
    loss: f32,
    queue: VecDeque<(Instant, bytes::Bytes)>,
}

impl NetSim {
    fn from_env() -> Option<Self> {
        if !cfg!(debug_assertions) {
            return None;
        }
        let spec = std::env::var("VECTOR_CALL_NETSIM").ok()?;
        let mut parts = spec.split(',').map(|p| p.trim().parse::<f32>().unwrap_or(0.0));
        let delay = parts.next().unwrap_or(0.0);
        let jitter = parts.next().unwrap_or(0.0);
        let loss = parts.next().unwrap_or(0.0);
        log_info!("[CALLS] NetSim on: delay {delay} ms, jitter {jitter} ms, loss {loss}%");
        Some(Self {
            delay: Duration::from_millis(delay as u64),
            jitter: Duration::from_millis(jitter as u64),
            loss: loss / 100.0,
            queue: VecDeque::new(),
        })
    }

    fn offer(&mut self, datagram: bytes::Bytes) {
        if rand::random::<f32>() < self.loss {
            return;
        }
        let extra = self.jitter.mul_f32(rand::random::<f32>());
        self.queue.push_back((Instant::now() + self.delay + extra, datagram));
    }

    /// Sends what is due, in due order, so random delays can overtake each other.
    fn pump(&mut self, conn: &Connection, stats: &MediaStats) {
        let now = Instant::now();
        let mut i = 0;
        while i < self.queue.len() {
            if self.queue[i].0 <= now {
                let (_, d) = self.queue.remove(i).unwrap();
                match conn.send_datagram(d) {
                    Ok(()) => stats.sent.fetch_add(1, Ordering::Relaxed),
                    Err(_) => stats.send_dropped.fetch_add(1, Ordering::Relaxed),
                };
            } else {
                i += 1;
            }
        }
    }
}

/// A self-running test call sends a generated tone: nobody at that machine agreed to its microphone.
pub static GENERATED_INPUT: AtomicBool = AtomicBool::new(false);

/// What stands in for the microphone, looped on the clock a microphone would keep: that tone, or
/// in debug builds `VECTOR_CALL_TEST_INPUT=<raw f32le, 48 kHz mono>`.
fn test_input() -> Option<Vec<f32>> {
    if GENERATED_INPUT.load(Ordering::Relaxed) {
        // A whole number of waves a second, so the loop has no seam.
        return Some((0..ENGINE_RATE).map(|i| (i as f32 / ENGINE_RATE as f32 * 220. * std::f32::consts::TAU).sin() * 0.1).collect());
    }
    if !cfg!(debug_assertions) {
        return None;
    }
    let path = std::env::var("VECTOR_CALL_TEST_INPUT").ok()?;
    let pcm: Vec<f32> = std::fs::read(&path).ok()?.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    log_info!("[CALLS] test input on: {path}, {:.1}s", pcm.len() as f32 / ENGINE_RATE as f32);
    (!pcm.is_empty()).then_some(pcm)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn capture_thread(
    out: Option<Outbound>,
    link: Arc<LiveLink>,
    out_rate: u32,
    stop: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    mic: Arc<AtomicBool>,
    stats: Arc<MediaStats>,
    ready: std::sync::mpsc::Sender<Result<(), String>>,
    mic_wanted: bool,
    abandoned: Arc<AtomicBool>,
) {
    let dead = Arc::new(AtomicBool::new(false));
    let setup = || -> Result<(audio_io::Stream, Arc<SpscRing>, u32), String> {
        let input = audio_io::input()?;
        let in_rate = input.rate;
        let channels = input.channels.max(1) as usize;
        let ring = Arc::new(SpscRing::new(in_rate as usize));
        let cb_ring = Arc::clone(&ring);
        let dead = Arc::clone(&dead);
        let stream = input.start(
            move |data| {
                let mut mono = [0f32; 512];
                for chunk in data.chunks(channels * mono.len()) {
                    let mut n = 0;
                    for frame in chunk.chunks(channels) {
                        mono[n] = frame.iter().sum::<f32>() / channels as f32;
                        n += 1;
                    }
                    cb_ring.push(&mono[..n]);
                }
            },
            move |err| {
                eprintln!("[Calls] input stream error: {err}");
                dead.store(true, Ordering::Relaxed);
            },
        )?;
        AudioEngine::input_opened();
        Ok((stream, ring, in_rate))
    };

    let fake = test_input();
    let opened = if fake.is_some() {
        Err(String::new())
    } else if !mic_wanted {
        Err("the microphone did not open in time".to_string())
    } else if crate::mic_access::granted() {
        setup()
    } else {
        Err(crate::mic_access::DENIED.to_string())
    };
    // Gave up on while it was opening: a replacement already runs the call.
    if abandoned.load(Ordering::SeqCst) {
        return;
    }
    let (_stream, cap_ring, in_rate) = match opened {
        Ok((stream, ring, rate)) => (Some(stream), ring, rate),
        Err(_) if fake.is_some() => (None, Arc::new(SpscRing::new(ENGINE_RATE as usize)), ENGINE_RATE),
        // A call goes on without a microphone: muted, but still hearing the peer and still
        // sending the muted frames that tell them we are here.
        Err(e) if out.is_some() => {
            vector_core::log_warn!("[Calls] no microphone, the call goes on muted: {e}");
            mic.store(false, Ordering::Relaxed);
            (None, Arc::new(SpscRing::new(ENGINE_RATE as usize)), ENGINE_RATE)
        }
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let clocked = _stream.is_none();
    let silent = clocked && fake.is_none();
    let mut silent_samples: u64 = 0;
    let mut aec = match SpeexAec::new(ENGINE_RATE, FRAME, AEC_TAIL_MS) {
        Ok(a) => a,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let mut enc = match Encoder::new() {
        Ok(e) => e,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    // Both rings start together so far-end frame k precedes the echo it causes.
    link.tap.skip(link.tap.len());
    cap_ring.skip(cap_ring.len());
    let _ = ready.send(Ok(()));

    let mut near_rs = Resampler::new(in_rate, ENGINE_RATE);
    let mut declick = Declicker::new(ENGINE_RATE);
    let mut cleanup = VoiceCleanup::new();
    let mut far_rs = Resampler::new(out_rate, ENGINE_RATE);
    let mut near = Vec::with_capacity(ENGINE_RATE as usize);
    let mut far = Vec::with_capacity(ENGINE_RATE as usize);
    let mut scratch = vec![0f32; 4096];
    let mut near_i16 = [0i16; FRAME];
    let mut far_i16 = [0i16; FRAME];
    let mut clean = [0i16; FRAME];
    let mut packet = [0u8; 1500];
    let gated = matches!(out, Some(Outbound::Many(..)));
    let mut gate = SpeechGate::default();
    let mut pause = Pause::default();
    let started = Instant::now();
    let mut seq: u16 = stats.next_seq.load(Ordering::Relaxed) as u16;
    let mut netsim = NetSim::from_env();
    let mut rate = RateControl::new();
    let mut mesh = MeshRate::new(VOICE_MAX_KBPS);
    // The second encoder and the links it serves: only while a link can't carry the main one.
    let mut lean: Option<(Encoder, Vec<u64>)> = None;
    // Links with a backlog building: fed only a probe until they drain.
    let mut held: Vec<u64> = Vec::new();
    let mut lean_packet = [0u8; 1500];
    if let Some(conn) = out.as_ref().and_then(Outbound::one) {
        let net = conn.stats();
        rate.prime(net.udp_tx.datagrams, net.lost_packets);
    }
    stats.bitrate_kbps.store(rate.kbps(), Ordering::Relaxed);
    let mut rate_tick = Instant::now();
    // Far-end may run ahead of near-end by this much before the excess is dropped.
    let far_slack = FRAME * 5;

    while !stop.load(Ordering::Relaxed) {
        if dead.swap(false, Ordering::Relaxed) {
            // The microphone vanished: the mixer's watchdog reopens everything.
            AudioEngine::kick();
        }
        let n = cap_ring.pop(&mut scratch);
        if n > 0 {
            near_rs.process(&scratch[..n], &mut near);
        }
        if clocked {
            // Silence on the clock a microphone would keep, so frames still go out on time.
            let due = (started.elapsed().as_secs_f64() * ENGINE_RATE as f64) as u64;
            let add = due.saturating_sub(silent_samples) as usize;
            match &fake {
                Some(t) => near.extend((0..add as u64).map(|i| t[((silent_samples + i) % t.len() as u64) as usize])),
                None => near.extend(std::iter::repeat_n(0.0, add)),
            }
            silent_samples += add as u64;
        }
        let m = link.tap.pop(&mut scratch);
        if m > 0 {
            far_rs.process(&scratch[..m], &mut far);
        }
        if far.len() > near.len() + far_slack {
            let excess = far.len() - near.len() - far_slack;
            far.drain(..excess);
        }

        while near.len() >= FRAME {
            for (dst, src) in near_i16.iter_mut().zip(near.drain(..FRAME)) {
                *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
            }
            if far.len() >= FRAME {
                for (dst, src) in far_i16.iter_mut().zip(far.drain(..FRAME)) {
                    *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
                }
            } else {
                far_i16.fill(0);
            }
            declick.process(&mut near_i16);
            stats.clicks_cut.store(declick.triggers() as u64, Ordering::Relaxed);
            let switches = settings::current();
            aec.configure(switches);
            aec.process(&near_i16, &far_i16, &mut clean);
            cleanup.process(&mut clean, switches);
            let gain = settings::mic_gain();
            if gain < 1.0 {
                for s in clean.iter_mut() {
                    *s = (*s as f32 * gain) as i16;
                }
            }
            let level = level_of(&clean);
            stats.mic_level.store(level.to_bits(), Ordering::Relaxed);
            let speaking = gate.open(level);

            let Some(out) = out.as_ref() else {
                seq = seq.wrapping_add(1);
                stats.next_seq.store(seq as u32, Ordering::Relaxed);
                continue;
            };
            let ts = started.elapsed().as_millis() as u32;
            // With noise suppression off a Channel hears the room too: nobody is gated out.
            let anyone = out.aim();
            let quiet = silent || muted.load(Ordering::Relaxed) || (gated && switches.noise_suppress && !speaking);
            let encoded = |enc: &mut Encoder, buf: &mut [u8]| match enc.encode(&clean, buf) {
                Ok(len) => pack_voice(seq, ts, Some(&buf[..len])),
                Err(_) => pack_voice(seq, ts, None),
            };
            let due = pause.due(quiet);
            let empty = pack_voice(seq, ts, None);
            // Nothing is encoded for a room nobody is near enough to hear.
            let voiced = !quiet && anyone;
            let datagram = if voiced { encoded(&mut enc, &mut packet) } else { empty.clone() };
            let lean_out = match lean.as_mut() {
                Some((lean_enc, links)) if voiced => Some((encoded(lean_enc, &mut lean_packet), links.as_slice())),
                _ => None,
            };
            let probe = (!held.is_empty() && seq % HOLD_PROBE_EVERY == 0).then(|| pack_voice(seq, ts, None));
            match (netsim.as_mut(), out.one()) {
                (Some(sim), Some(_)) => {
                    if due || !stats.peer_sparse.load(Ordering::Relaxed) {
                        sim.offer(datagram);
                    }
                }
                _ => out.send(datagram, quiet, due, &empty, lean_out, &held, probe.as_ref(), &stats),
            }
            seq = seq.wrapping_add(1);
            stats.next_seq.store(seq as u32, Ordering::Relaxed);
        }
        if let (Some(sim), Some(conn)) = (netsim.as_mut(), out.as_ref().and_then(Outbound::one)) {
            sim.pump(conn, &stats);
        }
        if let Some(conn) = out.as_ref().and_then(Outbound::one) {
            if rate_tick.elapsed() >= Duration::from_secs(1) {
                rate_tick = Instant::now();
                // Every QUIC packet goes out as one UDP datagram, so this is packets sent.
                let net = conn.stats();
                let (relay, rtt_ms) = selected_path(conn);
                if let Some(setting) = rate.observe(net.udp_tx.datagrams, net.lost_packets, rtt_ms, relay) {
                    if enc.set_rate(setting.kbps, setting.fec_pct).is_ok() {
                        stats.bitrate_kbps.store(setting.kbps, Ordering::Relaxed);
                    }
                }
                let now_held = if rate.held() { vec![conn.stable_id() as u64] } else { Vec::new() };
                if now_held.is_empty() != held.is_empty() {
                    log_info!("[CALLS] link {}: round trip {rtt_ms} ms", if now_held.is_empty() { "fed again" } else { "held, a backlog is building" });
                }
                held = now_held;
                stats.net_loss.store(rate.loss_pct().to_bits(), Ordering::Relaxed);
            }
        }
        if let Some(Outbound::Many(conns, _)) = out.as_ref() {
            if rate_tick.elapsed() >= Duration::from_secs(1) {
                rate_tick = Instant::now();
                let conns: Vec<Connection> = conns.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|l| l.conn.clone()).collect();
                let samples: Vec<LinkSample> = conns
                    .iter()
                    .map(|c| {
                        let net = c.stats();
                        let (relay, rtt_ms) = selected_path(c);
                        LinkSample { id: c.stable_id() as u64, sent_packets: net.udp_tx.datagrams, lost_packets: net.lost_packets, rtt_ms, relay }
                    })
                    .collect();
                if let Some(tiers) = mesh.observe(&samples) {
                    if enc.set_rate(tiers.main.kbps, tiers.main.fec_pct).is_ok() {
                        stats.bitrate_kbps.store(tiers.main.kbps, Ordering::Relaxed);
                    }
                    let had = lean.is_some();
                    let lean_setting = tiers.lean.as_ref().map(|l| (l.setting, l.links.len()));
                    lean = tiers.lean.and_then(|l| {
                        let mut lean_enc = match lean.take() {
                            Some((e, _)) => e,
                            None => Encoder::new().ok()?,
                        };
                        lean_enc.set_rate(l.setting.kbps, l.setting.fec_pct).ok()?;
                        Some((lean_enc, l.links))
                    });
                    match (&lean, had) {
                        (Some((_, links)), false) => log_info!("[voice] {} weak link(s) on a lean stream", links.len()),
                        (None, true) => log_info!("[voice] every link back on the main stream"),
                        _ => {}
                    }
                    if tiers.held != held {
                        log_info!("[voice] {} link(s) held for a backlog", tiers.held.len());
                    }
                    held = tiers.held;
                    log_debug!("[voice] main {} kbps fec {}%, lean {lean_setting:?}", tiers.main.kbps, tiers.main.fec_pct);
                }
                stats.net_loss.store(mesh.loss_pct().to_bits(), Ordering::Relaxed);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Whether the path in use goes through a relay, and its round trip (0 when unknown).
fn selected_path(conn: &iroh::endpoint::Connection) -> (bool, u32) {
    let paths = conn.paths();
    match paths.iter().find(|p| p.is_selected()).or_else(|| paths.iter().next()) {
        Some(p) => (p.is_relay(), p.rtt().as_millis() as u32),
        None => (true, 0),
    }
}

/// Reference lead past which the share canceller starts over: a capture stall this
/// long has overflowed the tap ring, and the pairing the cancellation rests on is gone.
const SHARE_MAX_LEAD: usize = FRAME * 30;
/// How long the share waits for its reference before it sends a frame uncancelled.
const SHARE_FAR_WAIT: u32 = 40;
/// The lag probe: a half second of both signals at 8 kHz, searched over ±250 ms.
const LAG_DECIMATE: usize = 6;
const LAG_WINDOW: usize = ENGINE_RATE as usize / 2 / LAG_DECIMATE;
const LAG_SEARCH: usize = ENGINE_RATE as usize / 4 / LAG_DECIMATE;
/// A correlation peak weaker than this is noise, not the echo.
const LAG_MIN_CORR: f32 = 0.25;
/// Where the echo is kept relative to its reference: trailing by a margin, so
/// arrival jitter never turns it into a lead, and well inside the tail.
const LAG_TARGET_MS: i64 = 60;
const LAG_LOW_MS: i64 = 20;
const LAG_HIGH_MS: i64 = 150;

/// Where the echo sits relative to the reference it is paired with, measured
/// rather than assumed: the capture's return trip through the OS mixer and the
/// webview is unknown per platform, and a canceller fed its reference after the
/// echo cancels nothing at all.
struct LagProbe {
    near: Vec<f32>,
    far: Vec<f32>,
}

impl LagProbe {
    fn new() -> Self {
        Self { near: Vec::with_capacity(LAG_WINDOW), far: Vec::with_capacity(LAG_WINDOW) }
    }

    fn reset(&mut self) {
        self.near.clear();
        self.far.clear();
    }

    /// One paired frame, decimated; the window slides.
    fn push(&mut self, near_l: &[i16], near_r: &[i16], far: &[i16]) {
        for i in (0..near_l.len()).step_by(LAG_DECIMATE) {
            self.near.push((near_l[i] as f32 + near_r[i] as f32) / 65536.0);
            self.far.push(far[i] as f32 / 32768.0);
        }
        if self.near.len() > LAG_WINDOW {
            let excess = self.near.len() - LAG_WINDOW;
            self.near.drain(..excess);
            self.far.drain(..excess);
        }
    }

    fn full(&self) -> bool {
        self.near.len() >= LAG_WINDOW
    }

    /// The lag in engine samples and the normalised peak. Positive: the echo trails
    /// its reference, which the canceller's tail absorbs; negative: it leads, which
    /// nothing absorbs.
    fn estimate(&self) -> Option<(i64, f32)> {
        let n = self.near.len();
        let en: f32 = self.near.iter().map(|x| x * x).sum();
        let ef: f32 = self.far.iter().map(|x| x * x).sum();
        if en < 1e-4 || ef < 1e-4 {
            return None;
        }
        let norm = (en * ef).sqrt();
        let mut best = (0i64, f32::MIN);
        for lag in -(LAG_SEARCH as i64)..=(LAG_SEARCH as i64) {
            let (lo, hi) = if lag >= 0 { (lag as usize, n) } else { (0, (n as i64 + lag) as usize) };
            let mut acc = 0f32;
            for i in lo..hi {
                acc += self.near[i] * self.far[(i as i64 - lag) as usize];
            }
            let c = acc / norm;
            if c > best.1 {
                best = (lag, c);
            }
        }
        Some((best.0 * LAG_DECIMATE as i64, best.1))
    }
}

/// The shared screen's sound out: the webview's capture, minus everything this
/// process played (the voices most of all), as stereo Opus on its own datagrams.
/// A loopback capture is a digital mix, so the canceller has no room to contend
/// with, only the offset between the reference and the capture's return. That
/// offset is measured by the probe and corrected in whichever direction it lies,
/// not trimmed to a guess: a reference fed after its echo cancels nothing.
fn share_thread(
    conn: Connection,
    share: Arc<ShareInput>,
    link: Arc<LiveLink>,
    out_rate: u32,
    stop: Arc<AtomicBool>,
    stats: Arc<MediaStats>,
) {
    let (mut aec_l, mut aec_r) = match (SpeexAec::new(ENGINE_RATE, FRAME, AEC_TAIL_MS), SpeexAec::new(ENGINE_RATE, FRAME, AEC_TAIL_MS)) {
        (Ok(l), Ok(r)) => (l, r),
        _ => {
            eprintln!("[Calls] share canceller unavailable");
            return;
        }
    };
    // Cancel only: gain riding and noise suppression would chew on music.
    let music = AudioSettings { auto_gain: false, echo_cancel: true, noise_suppress: false, ..AudioSettings::default() };
    aec_l.configure(music);
    aec_r.configure(music);
    let mut enc = match ShareEncoder::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("[Calls] {e}");
            return;
        }
    };
    let mut src_rate = 0u32;
    let mut rs_l = Resampler::new(48_000, ENGINE_RATE);
    let mut rs_r = Resampler::new(48_000, ENGINE_RATE);
    let mut far_rs = Resampler::new(out_rate, ENGINE_RATE);
    let mut scratch = vec![0f32; 8192];
    let (mut in_l, mut in_r) = (Vec::with_capacity(8192), Vec::with_capacity(8192));
    let (mut left, mut right, mut far) = (Vec::with_capacity(ENGINE_RATE as usize), Vec::with_capacity(ENGINE_RATE as usize), Vec::with_capacity(ENGINE_RATE as usize));
    let (mut near_l, mut near_r, mut far_i16) = ([0i16; FRAME], [0i16; FRAME], [0i16; FRAME]);
    let (mut clean_l, mut clean_r) = ([0i16; FRAME], [0i16; FRAME]);
    let mut stereo = [0i16; FRAME * 2];
    let mut packet = [0u8; 4000];
    let started = Instant::now();
    let mut seq: u16 = stats.next_share_seq.load(Ordering::Relaxed) as u16;
    let mut was_active = false;
    let mut probe = LagProbe::new();
    let mut probe_next = Instant::now();
    let mut far_wait = 0u32;

    while !stop.load(Ordering::Relaxed) {
        let active = share.active.load(Ordering::Relaxed);
        if !active {
            // Nothing to send: keep both rings from filling, and resync when it starts.
            share.ring().skip(share.ring().len());
            link.share_tap.skip(link.share_tap.len());
            was_active = false;
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        if !was_active {
            was_active = true;
            // Both rings start together: whatever lead the reference then takes is
            // the capture's round trip, which the pairing carries from here on.
            share.ring().skip(share.ring().len());
            link.share_tap.skip(link.share_tap.len());
            left.clear();
            right.clear();
            far.clear();
            probe.reset();
            probe_next = Instant::now() + Duration::from_secs(2);
            far_wait = 0;
        }
        let rate = share.rate();
        if rate != src_rate {
            src_rate = rate;
            rs_l = Resampler::new(rate, ENGINE_RATE);
            rs_r = Resampler::new(rate, ENGINE_RATE);
        }
        let channels = share.channels().clamp(1, 2) as usize;
        let n = share.ring().pop(&mut scratch);
        if n > 0 {
            in_l.clear();
            in_r.clear();
            for frame in scratch[..n - n % channels].chunks(channels) {
                in_l.push(frame[0]);
                in_r.push(frame[channels - 1]);
            }
            rs_l.process(&in_l, &mut left);
            rs_r.process(&in_r, &mut right);
        }
        let m = link.share_tap.pop(&mut scratch);
        if m > 0 {
            far_rs.process(&scratch[..m], &mut far);
        }
        // A lead past the cap means a stall overflowed the tap ring and the pairing
        // is gone: start over rather than cancel against the wrong reference.
        if far.len() > left.len() + SHARE_MAX_LEAD {
            eprintln!("[Calls] share canceller resync: reference {} ms ahead", (far.len() - left.len()) * 1000 / ENGINE_RATE as usize);
            was_active = false;
            continue;
        }
        while left.len() >= FRAME && right.len() >= FRAME {
            // The reference is real time and only ever early: short means it is still
            // on its way, and a frame paired with silence would mistrain the filter.
            if far.len() < FRAME {
                if far_wait < SHARE_FAR_WAIT {
                    far_wait += 1;
                    break;
                }
                far_i16.fill(0);
            } else {
                far_wait = 0;
                for (dst, src) in far_i16.iter_mut().zip(far.drain(..FRAME)) {
                    *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
                }
            }
            for (dst, src) in near_l.iter_mut().zip(left.drain(..FRAME)) {
                *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
            }
            for (dst, src) in near_r.iter_mut().zip(right.drain(..FRAME)) {
                *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
            }
            aec_l.process(&near_l, &far_i16, &mut clean_l);
            aec_r.process(&near_r, &far_i16, &mut clean_r);
            probe.push(&near_l, &near_r, &far_i16);
            if probe.full() && Instant::now() >= probe_next {
                probe_next = Instant::now() + Duration::from_secs(5);
                match probe.estimate() {
                    Some((lag, corr)) if corr >= LAG_MIN_CORR => {
                        let lag_ms = lag * 1000 / ENGINE_RATE as i64;
                        let target = LAG_TARGET_MS * ENGINE_RATE as i64 / 1000;
                        if lag_ms <= LAG_LOW_MS {
                            // Too close to leading: advance the reference until the
                            // echo trails it by the target.
                            let n = ((target - lag) as usize).min(far.len());
                            far.drain(..n);
                            probe.reset();
                            eprintln!("[Calls] share echo lag {lag_ms} ms (corr {corr:.2}): advanced the reference to +{LAG_TARGET_MS} ms");
                        } else if lag_ms > LAG_HIGH_MS {
                            // Trailing further than the tail should carry: hold the
                            // reference back with silence, the capture stays intact.
                            far.splice(0..0, std::iter::repeat_n(0.0, (lag - target) as usize));
                            probe.reset();
                            eprintln!("[Calls] share echo lag {lag_ms} ms (corr {corr:.2}): held the reference back to +{LAG_TARGET_MS} ms");
                        } else {
                            eprintln!("[Calls] share echo lag {lag_ms} ms (corr {corr:.2})");
                        }
                    }
                    Some((_, corr)) => eprintln!("[Calls] share echo lag: no echo found (corr {corr:.2})"),
                    None => {}
                }
            }
            for i in 0..FRAME {
                stereo[i * 2] = clean_l[i];
                stereo[i * 2 + 1] = clean_r[i];
            }
            let ts = started.elapsed().as_millis() as u32;
            if let Ok(len) = enc.encode(&stereo, &mut packet) {
                match conn.send_datagram(pack(seq, ts, FLAG_SHARE, &packet[..len])) {
                    Ok(()) => stats.share_sent.fetch_add(1, Ordering::Relaxed),
                    Err(_) => stats.send_dropped.fetch_add(1, Ordering::Relaxed),
                };
            }
            seq = seq.wrapping_add(1);
            stats.next_share_seq.store(seq as u32, Ordering::Relaxed);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The peer's shared screen sound in: stereo Opus off its own jitter buffer, onto the
/// mixer's second live source, so it plays through the same output as everything
/// else and lands in the echo canceller's reference like everything else.
fn share_playout_thread(
    link: Arc<LiveLink>,
    out_rate: u32,
    jitter: Arc<Mutex<Jitter>>,
    stop: Arc<AtomicBool>,
    stats: Arc<MediaStats>,
) {
    let mut dec = match Decoder::new() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[Calls] {e}");
            return;
        }
    };
    let mut out = StereoOut::new(out_rate);
    let mut pcm = [0i16; FRAME * 2];
    let mut pcm_f32 = [0f32; FRAME * 2];
    let mut plc_run = 0u32;

    while !stop.load(Ordering::Relaxed) {
        if link.share_play.len() >= play_ahead(out_rate) * 2 {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        let next = jitter.lock().unwrap_or_else(|e| e.into_inner()).pop(plc_run, now_ms(), &stats);
        let decoded = match next {
            Pop::Frame(p) => {
                plc_run = 0;
                dec.decode(&p, &mut pcm).is_ok()
            }
            Pop::Fec(successor) => {
                plc_run = 0;
                dec.decode_fec(&successor, &mut pcm).is_ok()
            }
            Pop::Muted => {
                plc_run = 0;
                pcm.fill(0);
                true
            }
            Pop::Conceal => {
                plc_run += 1;
                let ok = dec.conceal(&mut pcm).is_ok();
                let gain = 1.0 - plc_run as f32 / (MAX_PLC_RUN as f32 + 1.0);
                for s in pcm.iter_mut() {
                    *s = (*s as f32 * gain) as i16;
                }
                ok
            }
            Pop::Wait => {
                // Silence between shares must not be concealed into a held tone; the
                // buffer simply waits, and the mixer plays nothing for this source.
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
        };
        if !decoded {
            pcm.fill(0);
        }
        for (dst, src) in pcm_f32.iter_mut().zip(pcm.iter()) {
            *dst = *src as f32 / 32768.0;
        }
        out.push(&pcm_f32, &link.share_play);
    }
}

fn playout_thread(
    link: Arc<LiveLink>,
    out_rate: u32,
    jitter: Arc<Mutex<Jitter>>,
    stop: Arc<AtomicBool>,
    stats: Arc<MediaStats>,
) {
    let mut dec = match Decoder::new() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[Calls] {e}");
            return;
        }
    };
    let mut out = StereoOut::new(out_rate);
    let mut pcm = [0i16; FRAME * 2];
    let mut pcm_f32 = [0f32; FRAME * 2];
    let mut plc_run = 0u32;

    while !stop.load(Ordering::Relaxed) {
        if link.play.len() >= play_ahead(out_rate) * 2 {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        let next = {
            let mut j = jitter.lock().unwrap_or_else(|e| e.into_inner());
            let next = j.pop(plc_run, now_ms(), &stats);
            let depth = j.buffered() as u32 * FRAME_MS + (link.play.len() as u32 / 2 * 1000 / out_rate);
            stats.depth_ms.store(depth, Ordering::Relaxed);
            next
        };
        let decoded = match next {
            Pop::Frame(p) => {
                plc_run = 0;
                dec.decode(&p, &mut pcm).is_ok()
            }
            Pop::Fec(successor) => {
                plc_run = 0;
                stats.rebuilt.fetch_add(1, Ordering::Relaxed);
                dec.decode_fec(&successor, &mut pcm).is_ok()
            }
            Pop::Muted => {
                plc_run = 0;
                pcm.fill(0);
                true
            }
            Pop::Conceal => {
                plc_run += 1;
                stats.concealed.fetch_add(1, Ordering::Relaxed);
                let ok = dec.conceal(&mut pcm).is_ok();
                // Fade the guesses out so a run ends in silence, not a held vowel.
                let gain = 1.0 - plc_run as f32 / (MAX_PLC_RUN as f32 + 1.0);
                for s in pcm.iter_mut() {
                    *s = (*s as f32 * gain) as i16;
                }
                ok
            }
            Pop::Wait => {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
        };
        if !decoded {
            pcm.fill(0);
        }
        stats.peer_level.store(level_of(&pcm).to_bits(), Ordering::Relaxed);
        for (dst, src) in pcm_f32.iter_mut().zip(pcm.iter()) {
            *dst = *src as f32 / 32768.0;
        }
        out.push(&pcm_f32, &link.play);
    }
}

#[cfg(test)]
mod stereo_out_tests {
    use super::*;

    #[test]
    fn a_test_call_makes_its_own_sound() {
        GENERATED_INPUT.store(true, Ordering::Relaxed);
        let tone = test_input().expect("stands in for the microphone");
        assert_eq!(tone.len(), ENGINE_RATE as usize);
        assert!((0.09..=0.1).contains(&tone.iter().fold(0f32, |a, &b| a.max(b))));
        assert!((tone[0] - tone[tone.len() - 1]).abs() < 0.01, "a seam clicks");
        GENERATED_INPUT.store(false, Ordering::Relaxed);
    }

    #[test]
    fn each_side_keeps_its_own_sound_through_a_device_rate() {
        let ring = SpscRing::new(44_100 * 2);
        let mut out = StereoOut::new(44_100);
        let frame: Vec<f32> = (0..FRAME).flat_map(|_| [0.5f32, -0.25]).collect();
        for _ in 0..5 {
            out.push(&frame, &ring);
        }
        let mut got = vec![0f32; ring.len()];
        let n = ring.pop(&mut got);
        assert_eq!(n % 2, 0, "whole stereo frames");
        assert!(((n / 2) as i64 - (5 * 882) as i64).abs() <= 32, "{} frames at 44.1 kHz", n / 2);
        let tail = &got[n / 4 * 2..n];
        assert!(tail.chunks_exact(2).all(|lr| (lr[0] - 0.5).abs() < 0.01 && (lr[1] + 0.25).abs() < 0.01));
    }
}

#[cfg(test)]
mod lag_probe_tests {
    use super::*;

    /// A reference and a capture that is the reference delayed: the probe reports the
    /// delay as a positive lag, and a capture that runs ahead as a negative one.
    fn probe_with_shift(shift: i64) -> Option<(i64, f32)> {
        let mut probe = LagProbe::new();
        let n = ENGINE_RATE as usize; // one second of pseudo-noise
        let mut seed = 0x9e37_79b9u32;
        let src: Vec<i16> = (0..n + 4 * FRAME)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (seed >> 17) as i16 / 2
            })
            .collect();
        let base = 2 * FRAME;
        for f in 0..(n / FRAME) {
            let at = base + f * FRAME;
            let far: Vec<i16> = src[at..at + FRAME].to_vec();
            let from = (at as i64 - shift) as usize;
            let near: Vec<i16> = src[from..from + FRAME].to_vec();
            probe.push(&near, &near, &far);
        }
        probe.estimate()
    }

    #[test]
    fn a_delayed_capture_reads_as_a_positive_lag() {
        let (lag, corr) = probe_with_shift(480).expect("signal present");
        assert!(corr > 0.8, "corr {corr}");
        assert!((lag - 480).abs() <= LAG_DECIMATE as i64, "lag {lag}");
    }

    #[test]
    fn a_capture_that_runs_ahead_reads_as_a_negative_lag() {
        let (lag, corr) = probe_with_shift(-960).expect("signal present");
        assert!(corr > 0.8, "corr {corr}");
        assert!((lag + 960).abs() <= LAG_DECIMATE as i64, "lag {lag}");
    }

    #[test]
    fn silence_is_not_an_echo() {
        let mut probe = LagProbe::new();
        let zero = [0i16; FRAME];
        for _ in 0..(ENGINE_RATE as usize / FRAME) {
            probe.push(&zero, &zero, &zero);
        }
        assert!(probe.estimate().is_none());
    }
}


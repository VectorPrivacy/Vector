//! One microphone for every call at once: opened, echo-cancelled and cleaned once, then sent
//! on each call's own terms. A frame is encoded once per distinct setting, however many calls
//! take it.

use super::aec::{EchoCanceller, SpeexAec};
use super::cleanup::VoiceCleanup;
use super::codec::Encoder;
use super::declick::Declicker;
use super::gate::{Pause, SpeechGate};
use super::media::{level_of, MediaStats, Outbound};
use super::rate::{LinkSample, MeshRate, RateControl, Setting, HOLD_PROBE_EVERY, START_KBPS};
use super::resample::Resampler;
use super::ring::SpscRing;
use super::settings::{self, AudioSettings};
use super::transport::pack_voice;
use super::{AEC_TAIL_MS, ENGINE_RATE, FRAME};
use crate::audio_engine::AudioEngine;
use crate::audio_io;
use iroh::endpoint::Connection;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A mesh uploads each frame once per peer, so a voice Channel climbs no higher than a
/// 1:1 call starts.
const VOICE_MAX_KBPS: u32 = START_KBPS;

/// How long a microphone may take to open before a call goes on without it.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

/// What one call takes of the microphone.
#[derive(Clone)]
pub(crate) struct Feed {
    /// `None` meters the level and sends nothing.
    pub out: Option<Outbound>,
    pub muted: Arc<AtomicBool>,
    /// Kept false while there is no microphone (access refused, or none there).
    pub mic: Arc<AtomicBool>,
    pub stats: Arc<MediaStats>,
}

/// A call's share of the microphone, given back on drop; the last one closes it.
pub(crate) struct MicLease(u64);

enum Command {
    Add(u64, Feed),
    Remove(u64),
}

struct Hub {
    commands: Sender<Command>,
    stop: Arc<AtomicBool>,
    thread: std::thread::JoinHandle<()>,
    members: Vec<u64>,
}

static HUB: Mutex<Option<Hub>> = Mutex::new(None);

/// Start taking the microphone, opening it for the first who asks. A call goes on muted when
/// it can't be had; a meter alone is told why.
pub(crate) fn join(feed: Feed) -> Result<MicLease, String> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut hub = HUB.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(h) = hub.as_mut() {
        if !h.thread.is_finished() && h.commands.send(Command::Add(id, feed.clone())).is_ok() {
            h.members.push(id);
            return Ok(MicLease(id));
        }
    }
    *hub = None;
    *hub = Some(start(id, feed)?);
    Ok(MicLease(id))
}

impl Drop for MicLease {
    fn drop(&mut self) {
        let mut hub = HUB.lock().unwrap_or_else(|e| e.into_inner());
        let Some(h) = hub.as_mut().filter(|h| h.members.contains(&self.0)) else { return };
        h.members.retain(|m| *m != self.0);
        let _ = h.commands.send(Command::Remove(self.0));
        if h.members.is_empty() {
            if let Some(h) = hub.take() {
                h.stop.store(true, Ordering::SeqCst);
                // The microphone is closed by the time this returns.
                let _ = h.thread.join();
            }
        }
    }
}

fn start(id: u64, feed: Feed) -> Result<Hub, String> {
    let out_rate = AudioEngine::get()?.device_sample_rate()?;
    let spawn = |feed: Feed, mic_wanted: bool, abandoned: Arc<AtomicBool>| {
        let stop = Arc::new(AtomicBool::new(false));
        let (commands, inbox) = std::sync::mpsc::channel();
        let (ready_tx, ready) = std::sync::mpsc::channel::<Result<(), String>>();
        commands.send(Command::Add(id, feed)).map_err(|e| e.to_string())?;
        let thread_stop = Arc::clone(&stop);
        let thread = std::thread::Builder::new()
            .name("calls-capture".into())
            .spawn(move || capture_thread(inbox, out_rate, thread_stop, ready_tx, mic_wanted, abandoned))
            .map_err(|e| e.to_string())?;
        Ok::<_, String>((Hub { commands, stop, thread, members: vec![id] }, ready))
    };
    let abandoned = Arc::new(AtomicBool::new(false));
    let (hub, ready) = spawn(feed.clone(), true, Arc::clone(&abandoned))?;
    match ready.recv_timeout(OPEN_TIMEOUT) {
        Ok(Ok(())) => Ok(hub),
        Ok(Err(e)) => {
            let _ = hub.thread.join();
            Err(e)
        }
        // A microphone stuck opening (a device mid-unplug) never ends a call: that attempt
        // is left to exit when it returns, and the call goes on muted.
        Err(_) if feed.out.is_some() => {
            abandoned.store(true, Ordering::SeqCst);
            vector_core::log_warn!("[Calls] the microphone did not open in time, the call goes on muted");
            feed.mic.store(false, Ordering::Relaxed);
            let (hub, ready) = spawn(feed, false, Arc::new(AtomicBool::new(false)))?;
            match ready.recv_timeout(OPEN_TIMEOUT) {
                Ok(Ok(())) => Ok(hub),
                Ok(Err(e)) => Err(e),
                Err(_) => Err("audio did not start".into()),
            }
        }
        Err(_) => {
            abandoned.store(true, Ordering::SeqCst);
            Err("microphone did not start".into())
        }
    }
}

/// The open microphone: the stream (not `Send`, so it lives on the capture thread), its
/// samples and their rate. No stream means silence on a clock.
struct Input {
    stream: Option<audio_io::Stream>,
    ring: Arc<SpscRing>,
    rate: u32,
    dead: Arc<AtomicBool>,
}

impl Input {
    fn open() -> Result<Self, String> {
        if !crate::mic_access::granted() {
            return Err(crate::mic_access::DENIED.to_string());
        }
        let input = audio_io::input()?;
        let rate = input.rate;
        let channels = input.channels.max(1) as usize;
        let ring = Arc::new(SpscRing::new(rate as usize));
        let cb_ring = Arc::clone(&ring);
        let dead = Arc::new(AtomicBool::new(false));
        let lost = Arc::clone(&dead);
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
                lost.store(true, Ordering::Relaxed);
            },
        )?;
        AudioEngine::input_opened();
        Ok(Self { stream: Some(stream), ring, rate, dead })
    }

    fn none() -> Self {
        Self { stream: None, ring: Arc::new(SpscRing::new(ENGINE_RATE as usize)), rate: ENGINE_RATE, dead: Arc::default() }
    }
}

/// The microphone's path to clean frames, rebuilt whole with each device.
struct Chain {
    input: Input,
    aec: SpeexAec,
    cleanup: VoiceCleanup,
    declick: Declicker,
    near_rs: Resampler,
    near: Vec<f32>,
    /// What the speaker played, at the device rate, for the echo canceller.
    reference: Arc<SpscRing>,
    out_rate: u32,
    far_rs: Resampler,
    far: Vec<f32>,
}

impl Chain {
    fn new(input: Input, out_rate: u32) -> Result<Self, String> {
        let reference = Arc::new(SpscRing::new(out_rate as usize));
        let chain = Self {
            aec: SpeexAec::new(ENGINE_RATE, FRAME, AEC_TAIL_MS)?,
            cleanup: VoiceCleanup::new(),
            declick: Declicker::new(ENGINE_RATE),
            near_rs: Resampler::new(input.rate, ENGINE_RATE),
            near: Vec::with_capacity(ENGINE_RATE as usize),
            far_rs: Resampler::new(out_rate, ENGINE_RATE),
            far: Vec::with_capacity(ENGINE_RATE as usize),
            input,
            reference,
            out_rate,
        };
        if let Ok(mixer) = AudioEngine::get() {
            mixer.set_reference(Some(Arc::clone(&chain.reference)));
        }
        // Both rings start together so far-end frame k precedes the echo it causes.
        chain.input.ring.skip(chain.input.ring.len());
        Ok(chain)
    }
}

/// A frame is encoded once for each distinct setting the calls ask for.
#[derive(Default)]
struct Encoders {
    live: Vec<(Setting, Encoder)>,
    /// This frame's packets.
    made: Vec<(Setting, bytes::Bytes)>,
}

impl Encoders {
    /// `wanted` is every setting in use: an encoder serving none of them is retuned rather
    /// than a new one started, so a call changing rate keeps its encoder's history.
    fn packet(&mut self, setting: Setting, wanted: &[Setting], frame: &[i16]) -> Option<bytes::Bytes> {
        if let Some((_, p)) = self.made.iter().find(|(s, _)| *s == setting) {
            return Some(p.clone());
        }
        let at = match self.live.iter().position(|(s, _)| *s == setting) {
            Some(at) => at,
            None => match self.live.iter().position(|(s, _)| !wanted.contains(s)) {
                Some(at) => {
                    self.live[at].1.set_rate(setting.kbps, setting.fec_pct).ok()?;
                    self.live[at].0 = setting;
                    at
                }
                None => {
                    let mut enc = Encoder::new().ok()?;
                    enc.set_rate(setting.kbps, setting.fec_pct).ok()?;
                    self.live.push((setting, enc));
                    self.live.len() - 1
                }
            },
        };
        let mut buf = [0u8; 1500];
        let len = self.live[at].1.encode(frame, &mut buf).ok()?;
        let packet = bytes::Bytes::copy_from_slice(&buf[..len]);
        self.made.push((setting, packet.clone()));
        Some(packet)
    }

    fn next_frame(&mut self) {
        self.made.clear();
    }
}

/// One call's side of the microphone: its own sequence, rate and silences.
struct Uplink {
    id: u64,
    feed: Feed,
    started: Instant,
    seq: u16,
    pause: Pause,
    netsim: Option<NetSim>,
    rate: RateControl,
    mesh: MeshRate,
    main: Setting,
    /// The second setting and the links it serves: only while a link can't carry the main one.
    lean: Option<(Setting, Vec<u64>)>,
    /// Links with a backlog building: fed only a probe until they drain.
    held: Vec<u64>,
    rate_tick: Instant,
}

impl Uplink {
    fn new(id: u64, feed: Feed) -> Self {
        let mut rate = RateControl::new();
        if let Some(conn) = feed.out.as_ref().and_then(Outbound::one) {
            let net = conn.stats();
            rate.prime(net.udp_tx.datagrams, net.lost_packets);
        }
        feed.stats.bitrate_kbps.store(rate.kbps(), Ordering::Relaxed);
        Self {
            id,
            started: Instant::now(),
            seq: feed.stats.next_seq.load(Ordering::Relaxed) as u16,
            pause: Pause::default(),
            netsim: NetSim::from_env(),
            main: Setting { kbps: rate.kbps(), fec_pct: 10 },
            rate,
            mesh: MeshRate::new(VOICE_MAX_KBPS),
            lean: None,
            held: Vec::new(),
            rate_tick: Instant::now(),
            feed,
        }
    }

    fn send(&mut self, frame: &[i16], level: f32, speaking: bool, no_mic: bool, switches: AudioSettings, encoders: &mut Encoders, wanted: &[Setting]) {
        let stats = Arc::clone(&self.feed.stats);
        stats.mic_level.store(level.to_bits(), Ordering::Relaxed);
        let seq = self.seq;
        self.seq = seq.wrapping_add(1);
        stats.next_seq.store(self.seq as u32, Ordering::Relaxed);
        let Some(out) = self.feed.out.as_ref() else { return };
        let ts = self.started.elapsed().as_millis() as u32;
        let anyone = out.aim();
        // With noise suppression off a Channel hears the room too: nobody is gated out.
        let gated = matches!(out, Outbound::Many(..));
        let quiet = no_mic || self.feed.muted.load(Ordering::Relaxed) || (gated && switches.noise_suppress && !speaking);
        let due = self.pause.due(quiet);
        let empty = pack_voice(seq, ts, None);
        // Nothing is encoded for a room nobody is near enough to hear.
        let voiced = !quiet && anyone;
        let mut voice = |setting: Setting| pack_voice(seq, ts, encoders.packet(setting, wanted, frame).as_deref());
        let datagram = if voiced { voice(self.main) } else { empty.clone() };
        let lean = match self.lean.as_ref() {
            Some((setting, links)) if voiced => Some((voice(*setting), links.as_slice())),
            _ => None,
        };
        let probe = (!self.held.is_empty() && seq % HOLD_PROBE_EVERY == 0).then(|| pack_voice(seq, ts, None));
        match (self.netsim.as_mut(), out.one()) {
            (Some(sim), Some(_)) => {
                if due || !stats.peer_sparse.load(Ordering::Relaxed) {
                    sim.offer(datagram);
                }
            }
            _ => out.send(datagram, quiet, due, &empty, lean, &self.held, probe.as_ref(), &stats),
        }
    }

    /// Once a second, fit the rate to what the links are carrying.
    fn tune(&mut self) {
        let stats = Arc::clone(&self.feed.stats);
        if let (Some(sim), Some(conn)) = (self.netsim.as_mut(), self.feed.out.as_ref().and_then(Outbound::one)) {
            sim.pump(conn, &stats);
        }
        if self.rate_tick.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.rate_tick = Instant::now();
        match self.feed.out.as_ref() {
            None => {}
            Some(Outbound::One(conn)) => {
                // Every QUIC packet goes out as one UDP datagram, so this is packets sent.
                let net = conn.stats();
                let (relay, rtt_ms) = selected_path(conn);
                if let Some(setting) = self.rate.observe(net.udp_tx.datagrams, net.lost_packets, rtt_ms, relay) {
                    self.main = setting;
                    stats.bitrate_kbps.store(setting.kbps, Ordering::Relaxed);
                }
                let now_held = if self.rate.held() { vec![conn.stable_id() as u64] } else { Vec::new() };
                if now_held.is_empty() != self.held.is_empty() {
                    log_info!("[CALLS] link {}: round trip {rtt_ms} ms", if now_held.is_empty() { "fed again" } else { "held, a backlog is building" });
                }
                self.held = now_held;
                stats.net_loss.store(self.rate.loss_pct().to_bits(), Ordering::Relaxed);
            }
            Some(Outbound::Many(links, _)) => {
                let conns: Vec<Connection> = links.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|l| l.conn.clone()).collect();
                let samples: Vec<LinkSample> = conns
                    .iter()
                    .map(|c| {
                        let net = c.stats();
                        let (relay, rtt_ms) = selected_path(c);
                        LinkSample { id: c.stable_id() as u64, sent_packets: net.udp_tx.datagrams, lost_packets: net.lost_packets, rtt_ms, relay }
                    })
                    .collect();
                if let Some(tiers) = self.mesh.observe(&samples) {
                    self.main = tiers.main;
                    stats.bitrate_kbps.store(tiers.main.kbps, Ordering::Relaxed);
                    let had = self.lean.is_some();
                    let lean_setting = tiers.lean.as_ref().map(|l| (l.setting, l.links.len()));
                    self.lean = tiers.lean.map(|l| (l.setting, l.links));
                    match (&self.lean, had) {
                        (Some((_, links)), false) => log_info!("[voice] {} weak link(s) on a lean stream", links.len()),
                        (None, true) => log_info!("[voice] every link back on the main stream"),
                        _ => {}
                    }
                    if tiers.held != self.held {
                        log_info!("[voice] {} link(s) held for a backlog", tiers.held.len());
                    }
                    self.held = tiers.held;
                    log_debug!("[voice] main {} kbps fec {}%, lean {lean_setting:?}", tiers.main.kbps, tiers.main.fec_pct);
                }
                stats.net_loss.store(self.mesh.loss_pct().to_bits(), Ordering::Relaxed);
            }
        }
    }
}

fn capture_thread(
    commands: Receiver<Command>,
    out_rate: u32,
    stop: Arc<AtomicBool>,
    ready: Sender<Result<(), String>>,
    mic_wanted: bool,
    abandoned: Arc<AtomicBool>,
) {
    let Ok(Command::Add(id, first)) = commands.recv() else { return };
    let fake = test_input();
    let opened = if fake.is_some() {
        Err(String::new())
    } else if !mic_wanted {
        Err("the microphone did not open in time".to_string())
    } else {
        Input::open()
    };
    // Gave up on while it was opening: a replacement already runs the call.
    if abandoned.load(Ordering::SeqCst) {
        return;
    }
    let input = match opened {
        Ok(input) => input,
        Err(_) if fake.is_some() => Input::none(),
        // A call goes on without a microphone: muted, but still hearing the peer and still
        // sending the muted frames that tell them we are here.
        Err(e) if first.out.is_some() => {
            vector_core::log_warn!("[Calls] no microphone, the call goes on muted: {e}");
            Input::none()
        }
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let mut chain = match Chain::new(input, out_rate) {
        Ok(c) => c,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let has_mic = |chain: &Chain| chain.input.stream.is_some() || fake.is_some();
    first.mic.store(has_mic(&chain), Ordering::Relaxed);
    let mut uplinks = vec![Uplink::new(id, first)];
    let _ = ready.send(Ok(()));

    let mut generation = AudioEngine::input_generation();
    let mut scratch = vec![0f32; 4096];
    let mut near_i16 = [0i16; FRAME];
    let mut far_i16 = [0i16; FRAME];
    let mut clean = [0i16; FRAME];
    let mut encoders = Encoders::default();
    let mut wanted = Vec::new();
    let mut gate = SpeechGate::default();
    let mut clock = Instant::now();
    let mut silent_samples: u64 = 0;
    // Far-end may run ahead of near-end by this much before the excess is dropped.
    let far_slack = FRAME * 5;

    while !stop.load(Ordering::Relaxed) {
        let mut retry = false;
        for command in commands.try_iter() {
            match command {
                Command::Add(id, feed) => {
                    // A newcomer tries again for a microphone refused or missing earlier.
                    retry |= !has_mic(&chain);
                    feed.mic.store(has_mic(&chain), Ordering::Relaxed);
                    uplinks.push(Uplink::new(id, feed));
                }
                Command::Remove(id) => uplinks.retain(|u| u.id != id),
            }
        }
        if chain.input.dead.swap(false, Ordering::Relaxed) {
            // The microphone vanished: the mixer's watchdog names its successor.
            AudioEngine::kick();
        }
        let now = AudioEngine::input_generation();
        let speaker_rate = AudioEngine::get().and_then(|m| m.output_rate()).unwrap_or(chain.out_rate);
        if (fake.is_none() && (retry || now != generation)) || speaker_rate != chain.out_rate {
            generation = now;
            // The old device is let go before the next is asked for.
            chain.input = Input::none();
            let input = if fake.is_some() {
                Input::none()
            } else {
                Input::open().unwrap_or_else(|e| {
                    vector_core::log_warn!("[Calls] the microphone did not reopen: {e}");
                    Input::none()
                })
            };
            match Chain::new(input, speaker_rate) {
                Ok(next) => chain = next,
                Err(e) => vector_core::log_warn!("[Calls] audio did not restart: {e}"),
            }
            for u in &uplinks {
                u.feed.mic.store(has_mic(&chain), Ordering::Relaxed);
            }
            clock = Instant::now();
            silent_samples = 0;
        }

        let n = chain.input.ring.pop(&mut scratch);
        if n > 0 {
            chain.near_rs.process(&scratch[..n], &mut chain.near);
        }
        if chain.input.stream.is_none() {
            // Silence on the clock a microphone would keep, so frames still go out on time.
            let due = (clock.elapsed().as_secs_f64() * ENGINE_RATE as f64) as u64;
            let add = due.saturating_sub(silent_samples) as usize;
            match &fake {
                Some(t) => chain.near.extend((0..add as u64).map(|i| t[((silent_samples + i) % t.len() as u64) as usize])),
                None => chain.near.extend(std::iter::repeat_n(0.0, add)),
            }
            silent_samples += add as u64;
        }
        let m = chain.reference.pop(&mut scratch);
        if m > 0 {
            chain.far_rs.process(&scratch[..m], &mut chain.far);
        }
        if chain.far.len() > chain.near.len() + far_slack {
            let excess = chain.far.len() - chain.near.len() - far_slack;
            chain.far.drain(..excess);
        }

        let no_mic = !has_mic(&chain);
        while chain.near.len() >= FRAME {
            for (dst, src) in near_i16.iter_mut().zip(chain.near.drain(..FRAME)) {
                *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
            }
            if chain.far.len() >= FRAME {
                for (dst, src) in far_i16.iter_mut().zip(chain.far.drain(..FRAME)) {
                    *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
                }
            } else {
                far_i16.fill(0);
            }
            chain.declick.process(&mut near_i16);
            let switches = settings::current();
            chain.aec.configure(switches);
            chain.aec.process(&near_i16, &far_i16, &mut clean);
            chain.cleanup.process(&mut clean, switches);
            let gain = settings::mic_gain();
            if gain < 1.0 {
                for s in clean.iter_mut() {
                    *s = (*s as f32 * gain) as i16;
                }
            }
            let level = level_of(&clean);
            let speaking = gate.open(level);

            wanted.clear();
            for u in &uplinks {
                u.feed.stats.clicks_cut.store(chain.declick.triggers() as u64, Ordering::Relaxed);
                wanted.push(u.main);
                wanted.extend(u.lean.as_ref().map(|(s, _)| *s));
            }
            encoders.next_frame();
            for u in &mut uplinks {
                u.send(&clean, level, speaking, no_mic, switches, &mut encoders, &wanted);
            }
        }
        for u in &mut uplinks {
            u.tune();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    if let Ok(mixer) = AudioEngine::get() {
        mixer.set_reference(None);
    }
}

/// Whether the path in use goes through a relay, and its round trip (0 when unknown).
fn selected_path(conn: &Connection) -> (bool, u32) {
    let paths = conn.paths();
    match paths.iter().find(|p| p.is_selected()).or_else(|| paths.iter().next()) {
        Some(p) => (p.is_relay(), p.rtt().as_millis() as u32),
        None => (true, 0),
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

#[cfg(test)]
mod tests {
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
    fn calls_asking_for_the_same_setting_share_one_encode() {
        let frame: Vec<i16> = (0..FRAME).map(|i| ((i as f32 * 0.2).sin() * 8000.0) as i16).collect();
        let (a, b) = (Setting { kbps: 32, fec_pct: 10 }, Setting { kbps: 16, fec_pct: 20 });
        let mut enc = Encoders::default();
        let first = enc.packet(a, &[a, a], &frame).unwrap();
        assert_eq!(enc.packet(a, &[a, a], &frame).unwrap().as_ptr(), first.as_ptr(), "the same packet, not a second encode");
        assert_eq!(enc.live.len(), 1);

        enc.next_frame();
        enc.packet(a, &[a, b], &frame).unwrap();
        enc.packet(b, &[a, b], &frame).unwrap();
        assert_eq!(enc.live.len(), 2, "a second setting has its own encoder");

        // One call moves to a new rate: its encoder follows it.
        let c = Setting { kbps: 24, fec_pct: 10 };
        enc.next_frame();
        enc.packet(a, &[a, c], &frame).unwrap();
        enc.packet(c, &[a, c], &frame).unwrap();
        assert_eq!(enc.live.len(), 2, "retuned rather than piling up");
        assert!(enc.live.iter().any(|(s, _)| *s == c) && enc.live.iter().all(|(s, _)| *s != b));
    }
}

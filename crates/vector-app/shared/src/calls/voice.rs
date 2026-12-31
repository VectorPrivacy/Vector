//! peer, and each peer's own jitter buffer and decoder, mixed into one playout that is also the
//! canceller's reference.

use super::codec::Decoder;
use super::jitter::{Jitter, Pop, MAX_PLC_RUN};
use super::media::{capture_thread, level_of, now_ms, MediaStats, Outbound, StereoOut, VoiceLink, play_ahead};
use super::ring::SpscRing;
use super::effects::{Reverb, Room};
use super::spatial::{Cue, Ear, Renderer, Scene};
use super::transport::{unpack, FLAG_MUTED, FLAG_SHARE, FLAG_SPARSE_OK};
use super::FRAME;
use crate::audio_engine::{AudioEngine, LiveLink};
use iroh::endpoint::Connection;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vector_core::calls::voice::{Chime, VoiceMedia};

struct Peer {
    jitter: Arc<Mutex<Jitter>>,
    stats: Arc<MediaStats>,
    audible: Arc<AtomicBool>,
    priority: Arc<AtomicBool>,
    gain: Arc<AtomicU32>,
    level: Arc<AtomicU32>,
    rx: tokio::task::JoinHandle<()>,
}

pub struct VoiceEngine {
    stop: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    deafened: Arc<AtomicBool>,
    /// False once the call went ahead without a microphone.
    mic: Arc<AtomicBool>,
    stats: Arc<MediaStats>,
    sends: Arc<Mutex<Vec<VoiceLink>>>,
    scene: Arc<Mutex<Option<Arc<Scene>>>>,
    peers: Arc<Mutex<HashMap<[u8; 32], Peer>>>,
    threads: Mutex<Vec<std::thread::JoinHandle<()>>>,
}

impl VoiceEngine {
    pub fn start() -> Result<Self, String> {
        let mixer = AudioEngine::get()?;
        let out_rate = mixer.device_sample_rate()?;
        let link = Arc::new(LiveLink {
            play: SpscRing::new(out_rate as usize * 2),
            tap: SpscRing::new(out_rate as usize),
            gain: AtomicU32::new(1f32.to_bits()),
            share_play: SpscRing::new(out_rate as usize * 2),
            share_tap: SpscRing::new(out_rate as usize),
            share_gain: AtomicU32::new(1f32.to_bits()),
        });
        mixer.attach_live(Arc::clone(&link))?;
        super::settings::load();
        let stop = Arc::new(AtomicBool::new(false));
        let muted = Arc::new(AtomicBool::new(false));
        let deafened = Arc::new(AtomicBool::new(false));
        let stats = Arc::new(MediaStats::default());
        let sends = Arc::new(Mutex::new(Vec::new()));
        let scene: Arc<Mutex<Option<Arc<Scene>>>> = Arc::default();
        let peers: Arc<Mutex<HashMap<[u8; 32], Peer>>> = Arc::new(Mutex::new(HashMap::new()));

        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let mic = Arc::new(AtomicBool::new(true));
        let capture = {
            let (stop, muted, stats, link) = (Arc::clone(&stop), Arc::clone(&muted), Arc::clone(&stats), Arc::clone(&link));
            let out = Some(Outbound::Many(Arc::clone(&sends), Arc::clone(&scene)));
            let mic = Arc::clone(&mic);
            std::thread::Builder::new()
                .name("voice-capture".into())
                .spawn(move || capture_thread(out, link, out_rate, stop, muted, mic, stats, ready_tx, true, Arc::new(AtomicBool::new(false))))
                .map_err(|e| e.to_string())?
        };
        match ready_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                stop.store(true, Ordering::SeqCst);
                let _ = capture.join();
                mixer.detach_live();
                return Err(e);
            }
            Err(_) => {
                stop.store(true, Ordering::SeqCst);
                mixer.detach_live();
                return Err("the microphone did not start".into());
            }
        }
        let playout = {
            let (stop, deafened, peers, link, scene) = (Arc::clone(&stop), Arc::clone(&deafened), Arc::clone(&peers), Arc::clone(&link), Arc::clone(&scene));
            std::thread::Builder::new()
                .name("voice-playout".into())
                .spawn(move || playout_thread(link, out_rate, peers, stop, deafened, scene))
                .map_err(|e| e.to_string())?
        };
        Ok(Self { stop, muted, deafened, mic, stats, sends, scene, peers, threads: Mutex::new(vec![capture, playout]) })
    }
}

impl VoiceMedia for VoiceEngine {
    fn add_peer(&self, endpoint: [u8; 32], conn: Connection) {
        let jitter = Arc::new(Mutex::new(Jitter::default()));
        let stats = Arc::new(MediaStats::default());
        let rx = {
            let (jitter, stats, conn) = (Arc::clone(&jitter), Arc::clone(&stats), conn.clone());
            // spawn-detached: reads one connection's datagrams into its jitter buffer; holds no account state.
            tokio::spawn(async move {
                while let Ok(datagram) = conn.read_datagram().await {
                    let Some(frame) = unpack(&datagram) else { continue };
                    if frame.flags & FLAG_SHARE != 0 {
                        continue;
                    }
                    stats.received.fetch_add(1, Ordering::Relaxed);
                    if frame.flags & FLAG_SPARSE_OK != 0 {
                        stats.peer_sparse.store(true, Ordering::Relaxed);
                    }
                    jitter.lock().unwrap_or_else(|e| e.into_inner()).push(frame.seq, frame.ts_ms, frame.flags & FLAG_MUTED != 0, frame.payload, now_ms(), &stats);
                }
            })
        };
        // Once per endpoint: a reconnect replaces the connection, never adds a second send.
        {
            let mut sends = self.sends.lock().unwrap_or_else(|e| e.into_inner());
            sends.retain(|l| l.endpoint != endpoint);
            sends.push(VoiceLink { endpoint, conn, stats: Arc::clone(&stats), ear: Ear::default() });
        }
        let peer = Peer { jitter, stats, audible: Arc::new(AtomicBool::new(true)), priority: Arc::new(AtomicBool::new(false)), gain: Arc::new(AtomicU32::new(1f32.to_bits())), level: Arc::new(AtomicU32::new(0)), rx };
        if let Some(old) = self.peers.lock().unwrap_or_else(|e| e.into_inner()).insert(endpoint, peer) {
            old.rx.abort();
        }
    }

    fn remove_peer(&self, endpoint: &[u8; 32]) {
        if let Some(p) = self.peers.lock().unwrap_or_else(|e| e.into_inner()).remove(endpoint) {
            p.rx.abort();
        }
        self.sends.lock().unwrap_or_else(|e| e.into_inner()).retain(|l| l.endpoint != *endpoint);
    }

    fn set_scene(&self, scene: Option<Arc<Scene>>) {
        *self.scene.lock().unwrap_or_else(|e| e.into_inner()) = scene;
    }

    fn set_muted(&self, on: bool) {
        self.muted.store(on, Ordering::Relaxed);
    }

    fn set_deafened(&self, on: bool) {
        self.deafened.store(on, Ordering::Relaxed);
    }

    fn has_mic(&self) -> bool {
        self.mic.load(Ordering::Relaxed)
    }

    /// The devices go now, whoever still holds the engine.
    fn stop(&self) {
        if self.stop.swap(true, Ordering::SeqCst) {
            return;
        }
        for (_, p) in self.peers.lock().unwrap_or_else(|e| e.into_inner()).drain() {
            p.rx.abort();
        }
        let threads: Vec<_> = self.threads.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect();
        for t in threads {
            let _ = t.join();
        }
        if let Ok(mixer) = AudioEngine::get() {
            mixer.detach_live();
        }
    }

    fn chime(&self, cue: Chime) {
        let Ok(engine) = AudioEngine::get() else { return };
        let Ok(rate) = engine.output_rate() else { return };
        if let Err(e) = engine.play_oneshot(chime_samples(cue, rate), rate) {
            vector_core::log_warn!("[voice] chime failed: {e}");
        }
    }

    fn set_volume(&self, endpoint: &[u8; 32], gain: f32) {
        if let Some(p) = self.peers.lock().unwrap_or_else(|e| e.into_inner()).get(endpoint) {
            p.gain.store(gain.to_bits(), Ordering::Relaxed);
        }
    }

    fn set_audible(&self, endpoint: &[u8; 32], on: bool) {
        if let Some(p) = self.peers.lock().unwrap_or_else(|e| e.into_inner()).get(endpoint) {
            p.audible.store(on, Ordering::Relaxed);
        }
    }

    fn set_priority(&self, endpoint: &[u8; 32], on: bool) {
        if let Some(p) = self.peers.lock().unwrap_or_else(|e| e.into_inner()).get(endpoint) {
            p.priority.store(on, Ordering::Relaxed);
        }
    }

    fn levels(&self) -> Vec<(Option<[u8; 32]>, f32)> {
        let mut out = vec![(None, f32::from_bits(self.stats.mic_level.load(Ordering::Relaxed)))];
        out.extend(self.peers.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(ep, p)| (Some(*ep), f32::from_bits(p.level.load(Ordering::Relaxed)))));
        out
    }
}

impl Drop for VoiceEngine {
    fn drop(&mut self) {
        VoiceMedia::stop(self);
    }
}

/// A priority speaker counts as talking above this level (about -39 dBFS).
const PRIORITY_TALKING: f32 = 0.35;
/// Others play at this gain beneath them, reached in a few frames and left over about 200 ms.
const DUCK_GAIN: f32 = 0.3;
const DUCK_ATTACK: f32 = 0.5;
const DUCK_RELEASE: f32 = 0.1;
const DUCK_HOLD: Duration = Duration::from_millis(300);

/// Each peer's decoder state, kept beside the engine's map so a peer gone mid-frame is simply skipped.
struct Voicing {
    dec: Decoder,
    plc_run: u32,
    /// Their filter and delay line, once the call has placed them.
    placed: Option<Box<Renderer>>,
}

fn playout_thread(
    link: Arc<LiveLink>,
    out_rate: u32,
    peers: Arc<Mutex<HashMap<[u8; 32], Peer>>>,
    stop: Arc<AtomicBool>,
    deafened: Arc<AtomicBool>,
    scene: Arc<Mutex<Option<Arc<Scene>>>>,
) {
    let mut out = StereoOut::new(out_rate);
    let mut decoders: HashMap<[u8; 32], Voicing> = HashMap::new();
    let mut pcm = [0i16; FRAME * 2];
    let mut mix = [0i32; FRAME * 2];
    let mut mix_f32 = [0f32; FRAME * 2];
    let mut mono = [0i16; FRAME];
    let mut room = Room::default();
    let mut echo = [0f32; FRAME];
    // This frame's decoded peers, mixed once we know whether a priority speaker is talking.
    let mut heard: Vec<([u8; 32], f32, bool, [i16; FRAME * 2])> = Vec::new();
    let mut duck = 1.0f32;
    let mut priority_heard: Option<std::time::Instant> = None;
    let mut reported = std::time::Instant::now();

    while !stop.load(Ordering::Relaxed) {
        if reported.elapsed() >= Duration::from_secs(2) {
            reported = std::time::Instant::now();
            for (ep, p) in peers.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                let s = &p.stats;
                vector_core::log_debug!(
                    "[voice] {}: behind {} ms, stale {}, lost {}, depth {}",
                    vector_core::simd::hex::bytes_to_hex_32(ep).get(..8).unwrap_or(""),
                    s.behind_ms.load(Ordering::Relaxed),
                    s.stale.load(Ordering::Relaxed),
                    s.lost.load(Ordering::Relaxed),
                    p.jitter.lock().unwrap_or_else(|e| e.into_inner()).buffered(),
                );
            }
        }
        if link.play.len() >= play_ahead(out_rate) * 2 {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        mix.fill(0);
        heard.clear();
        let mut any = false;
        let mut priority_talking = false;
        {
            let map = peers.lock().unwrap_or_else(|e| e.into_inner());
            decoders.retain(|ep, _| map.contains_key(ep));
            for (ep, peer) in map.iter() {
                let Some(v) = (match decoders.get_mut(ep) {
                    Some(v) => Some(v),
                    None => Decoder::new().ok().map(|dec| decoders.entry(*ep).or_insert(Voicing { dec, plc_run: 0, placed: None })),
                }) else {
                    continue;
                };
                let next = peer.jitter.lock().unwrap_or_else(|e| e.into_inner()).pop(v.plc_run, now_ms(), &peer.stats);
                let decoded = match next {
                    Pop::Frame(p) => {
                        v.plc_run = 0;
                        v.dec.decode(&p, &mut pcm).is_ok()
                    }
                    Pop::Fec(successor) => {
                        v.plc_run = 0;
                        v.dec.decode_fec(&successor, &mut pcm).is_ok()
                    }
                    Pop::Muted => {
                        v.plc_run = 0;
                        pcm.fill(0);
                        true
                    }
                    Pop::Conceal => {
                        v.plc_run += 1;
                        let ok = v.dec.conceal(&mut pcm).is_ok();
                        let gain = 1.0 - v.plc_run as f32 / (MAX_PLC_RUN as f32 + 1.0);
                        for s in pcm.iter_mut() {
                            *s = (*s as f32 * gain) as i16;
                        }
                        ok
                    }
                    // Echoes go on through their pauses.
                    Pop::Wait if peer.audible.load(Ordering::Relaxed) && v.placed.as_ref().is_some_and(|r| r.ringing()) => {
                        pcm.fill(0);
                        true
                    }
                    Pop::Wait => continue,
                };
                any = true;
                if !decoded {
                    pcm.fill(0);
                }
                let level = level_of(&pcm);
                peer.level.store(level.to_bits(), Ordering::Relaxed);
                if peer.audible.load(Ordering::Relaxed) {
                    let priority = peer.priority.load(Ordering::Relaxed);
                    priority_talking |= priority && level > PRIORITY_TALKING;
                    heard.push((*ep, f32::from_bits(peer.gain.load(Ordering::Relaxed)), priority, pcm));
                }
            }
        }
        if !any && !room.ringing() {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        // Everyone but the priority speaker dips while they talk, and stays down through the gaps
        // between their words: in fast, out slowly.
        if priority_talking {
            priority_heard = Some(std::time::Instant::now());
        }
        let ducked = priority_heard.is_some_and(|t| t.elapsed() < DUCK_HOLD);
        let target = if ducked { DUCK_GAIN } else { 1.0 };
        duck += (target - duck) * if target < duck { DUCK_ATTACK } else { DUCK_RELEASE };
        let scene = scene.lock().unwrap_or_else(|e| e.into_inner()).clone();
        for (ep, gain, priority, pcm) in heard.iter() {
            let gain = if *priority { *gain } else { *gain * duck };
            let cue = scene.as_ref().map_or(Cue::FLAT, |s| s.cue(ep));
            let Some(v) = decoders.get_mut(ep) else { continue };
            // Unplaced voices keep their stereo and cost nothing extra.
            if cue.flat() && v.placed.as_ref().is_none_or(|r| r.flat()) {
                for (m, s) in mix.iter_mut().zip(pcm.iter()) {
                    *m += (*s as f32 * gain) as i32;
                }
            } else {
                for (m, lr) in mono.iter_mut().zip(pcm.chunks_exact(2)) {
                    *m = ((lr[0] as i32 + lr[1] as i32) / 2) as i16;
                }
                v.placed.get_or_insert_default().mix(&mono, cue, gain, &mut mix, &mut echo);
            }
        }
        let walls = scene.as_ref().map_or_else(|| Reverb { mix: 0.0, ..Reverb::default() }, |s| s.room);
        room.mix(&echo, walls, &mut mix);
        echo.fill(0.0);
        let silent = deafened.load(Ordering::Relaxed);
        for (dst, m) in mix_f32.iter_mut().zip(mix.iter()) {
            *dst = if silent { 0.0 } else { soft_clip(*m as f32 / 32768.0) };
        }
        out.push(&mix_f32, &link.play);
    }
}

/// Two soft notes: up for arrivals and unmuting, down for departures and muting; our own join and
/// leave a fifth wider than someone else's.
fn chime_samples(cue: Chime, rate: u32) -> Vec<f32> {
    let (a, b, len_ms, level) = match cue {
        Chime::Joined => (523.25, 783.99, 120, 0.22),
        Chime::Left => (783.99, 523.25, 120, 0.22),
        Chime::PeerJoined => (659.25, 880.0, 90, 0.16),
        Chime::PeerLeft => (880.0, 659.25, 90, 0.16),
        Chime::Unmuted => (740.0, 987.77, 45, 0.12),
        Chime::Muted => (987.77, 740.0, 45, 0.12),
    };
    let note = (rate as usize * len_ms) / 1000;
    let mut out = Vec::with_capacity(note * 2);
    for (i, freq) in [a, b].into_iter().enumerate() {
        for n in 0..note {
            let t = n as f32 / rate as f32;
            // A quick attack and a smooth release, so nothing clicks.
            let attack = (n as f32 / (rate as f32 * 0.005)).min(1.0);
            let release = (1.0 - n as f32 / note as f32).powf(1.6);
            let partial = (2.0 * std::f32::consts::PI * freq * t).sin() + 0.25 * (4.0 * std::f32::consts::PI * freq * t).sin();
            out.push(partial * attack * release * level * if i == 1 { 1.0 } else { 0.85 });
        }
    }
    out
}

/// Several voices at once can sum past full scale: past 0.8 the mix bends toward ±1 instead of clipping.
fn soft_clip(x: f32) -> f32 {
    const KNEE: f32 = 0.8;
    if x.abs() <= KNEE {
        x
    } else {
        let over = (x.abs() - KNEE) / (1.0 - KNEE);
        x.signum() * (KNEE + (1.0 - KNEE) * over.tanh())
    }
}

#[cfg(test)]
mod tests {
    use super::{chime_samples, soft_clip, Chime};

    #[test]
    fn a_chime_is_short_and_never_clips() {
        for cue in [Chime::Joined, Chime::Left, Chime::PeerJoined, Chime::PeerLeft, Chime::Muted, Chime::Unmuted] {
            let s = chime_samples(cue, 48_000);
            assert!(!s.is_empty() && s.len() <= 48_000 / 4, "{cue:?}: {} samples", s.len());
            assert!(s.iter().all(|x| x.abs() < 0.5), "{cue:?} stays well under full scale");
            assert!(s[0].abs() < 0.01 && s[s.len() - 1].abs() < 0.01, "{cue:?} starts and ends silent");
        }
    }

    #[test]
    fn a_mix_never_leaves_full_scale_and_quiet_voices_pass_untouched() {
        assert_eq!(soft_clip(0.5), 0.5);
        assert_eq!(soft_clip(-0.8), -0.8);
        for x in [0.9f32, 1.5, 3.0, 10.0] {
            let y = soft_clip(x);
            assert!(y > 0.8 && y <= 1.0, "{x} → {y}");
            assert_eq!(soft_clip(-x), -y);
        }
        assert!(soft_clip(1.5) < soft_clip(3.0), "louder stays louder");
    }
}

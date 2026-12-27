//! Opens the app's audio streams, all `f32`: on the device cpal resolves, or on Linux through
//! the sound server itself where ALSA has no working route to it.

use cpal::traits::{DeviceTrait, StreamTrait};

pub struct Output {
    pub rate: u32,
    pub channels: u16,
    pub name: String,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    latency: Latency,
    route: Route,
}

/// How much the sound server queues for a stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Latency {
    /// As little as keeps playing: a call is waiting on it.
    Call,
    /// Roomier: a voice message or music only notices at pause and seek.
    Media,
    /// Set by the caller and left alone.
    Fixed(#[cfg_attr(not(target_os = "linux"), allow(dead_code))] u32),
}

pub struct Input {
    pub rate: u32,
    pub channels: u16,
    route: Route,
}

enum Route {
    Device(cpal::Device),
    #[cfg(target_os = "linux")]
    Server(pulse::Server),
}

pub enum Stream {
    Device(cpal::Stream, std::sync::Arc<std::sync::atomic::AtomicBool>),
    #[cfg(target_os = "linux")]
    Playback(pulseaudio::PlaybackStream, pulse::Watch, pulse::Tuner),
    #[cfg(target_os = "linux")]
    Record(pulseaudio::RecordStream, pulse::Watch),
}

pub fn output() -> Result<Output, String> {
    let device = crate::audio_devices::resolve_output();
    // Opening the card under a running sound server locks every other app out of it, so the
    // server comes first unless a particular card was picked.
    #[cfg(target_os = "linux")]
    if !picked(crate::audio_devices::prefs().output, &device) {
        if let Ok(output) = pulse::output() {
            return Ok(output);
        }
    }
    let opened = device.ok_or_else(|| "No audio output device found".to_string()).and_then(|device| {
        let c = device.default_output_config().map_err(|e| format!("Failed to get output config: {e}"))?;
        let name = device.name().unwrap_or_default();
        Ok(Output { rate: c.sample_rate().0, channels: c.channels(), name, latency: Latency::Media, route: Route::Device(device) })
    });
    #[cfg(target_os = "linux")]
    let opened = opened.or_else(|e| any_output().ok_or(e));
    opened
}

pub fn input() -> Result<Input, String> {
    let device = crate::audio_devices::resolve_input();
    #[cfg(target_os = "linux")]
    if !picked(crate::audio_devices::prefs().input, &device) {
        if let Ok(input) = pulse::input() {
            return Ok(input);
        }
    }
    let opened = device.ok_or_else(|| "No input device found".to_string()).and_then(|device| {
        let c = device.default_input_config().map_err(|e| e.to_string())?;
        Ok(Input { rate: c.sample_rate().0, channels: c.channels(), route: Route::Device(device) })
    });
    #[cfg(target_os = "linux")]
    let opened = opened.or_else(|e| any_input().ok_or(e));
    opened
}

/// Whether the saved choice is one particular card, and that card is the one resolved.
/// ALSA's own aliases for "whatever the system uses" are not a choice of card.
#[cfg(target_os = "linux")]
fn picked(choice: Option<String>, device: &Option<cpal::Device>) -> bool {
    choice.is_some_and(|name| {
        !matches!(name.as_str(), "default" | "pipewire" | "pulse")
            && device.as_ref().and_then(|d| d.name().ok()) == Some(name)
    })
}

/// With no sound server either, the first card ALSA will open beats silence.
#[cfg(target_os = "linux")]
fn any_output() -> Option<Output> {
    use cpal::traits::HostTrait;
    cpal::default_host().output_devices().ok()?.find_map(|device| {
        let c = device.default_output_config().ok()?;
        let name = crate::audio_devices::resolved_output_name();
        Some(Output { rate: c.sample_rate().0, channels: c.channels(), name, latency: Latency::Media, route: Route::Device(device) })
    })
}

#[cfg(target_os = "linux")]
fn any_input() -> Option<Input> {
    use cpal::traits::HostTrait;
    cpal::default_host().input_devices().ok()?.find_map(|device| {
        let c = device.default_input_config().ok()?;
        Some(Input { rate: c.sample_rate().0, channels: c.channels(), route: Route::Device(device) })
    })
}

impl Output {
    /// Queues more in the sound server, for playback nothing waits on: too little underruns
    /// where the device is slow to take it, as in a virtual machine.
    pub fn buffered(mut self, latency: Latency) -> Self {
        self.latency = latency;
        self
    }

    /// Starts playing what `fill` writes, interleaved over `channels`.
    pub fn start(
        self,
        mut fill: impl FnMut(&mut [f32]) + Send + 'static,
        mut error: impl FnMut(String) + Send + 'static,
    ) -> Result<Stream, String> {
        match self.route {
            Route::Device(device) => {
                let config = cpal::StreamConfig {
                    channels: self.channels,
                    sample_rate: cpal::SampleRate(self.rate),
                    buffer_size: cpal::BufferSize::Default,
                };
                let lost = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let failed = lost.clone();
                let stream = device
                    .build_output_stream(
                        &config,
                        move |out: &mut [f32], _: &_| fill(out),
                        move |e| {
                            failed.store(true, std::sync::atomic::Ordering::Release);
                            error(e.to_string());
                        },
                        None,
                    )
                    .map_err(|e| format!("Failed to build output stream: {e}"))?;
                stream.play().map_err(|e| format!("Failed to start output stream: {e}"))?;
                Ok(Stream::Device(stream, lost))
            }
            #[cfg(target_os = "linux")]
            Route::Server(server) => server.play(self.rate, self.channels, self.latency, fill, error).map(|(s, w, t)| Stream::Playback(s, w, t)),
        }
    }
}

impl Input {
    /// Starts handing `take` the microphone's samples, interleaved over `channels`.
    pub fn start(
        self,
        mut take: impl FnMut(&[f32]) + Send + 'static,
        mut error: impl FnMut(String) + Send + 'static,
    ) -> Result<Stream, String> {
        match self.route {
            Route::Device(device) => {
                let config = cpal::StreamConfig {
                    channels: self.channels,
                    sample_rate: cpal::SampleRate(self.rate),
                    buffer_size: cpal::BufferSize::Default,
                };
                let stream = device
                    .build_input_stream(&config, move |data: &[f32], _: &_| take(data), move |e| error(e.to_string()), None)
                    .map_err(|e| format!("Failed to build input stream: {e}"))?;
                stream.play().map_err(|e| format!("Failed to start input stream: {e}"))?;
                Ok(Stream::Device(stream, Default::default()))
            }
            #[cfg(target_os = "linux")]
            Route::Server(server) => server.record(self.rate, self.channels, take, error).map(|(s, w)| Stream::Record(s, w)),
        }
    }
}

impl Stream {
    pub fn play(&self) -> Result<(), String> {
        match self {
            Stream::Device(s, _) => s.play().map_err(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            Stream::Playback(s, _, tuner) => {
                // Uncorking can report a gap that no buffer would have covered.
                tuner.forgive(s);
                futures::executor::block_on(s.uncork()).map_err(|e| e.to_string())
            }
            #[cfg(target_os = "linux")]
            Stream::Record(s, _) => futures::executor::block_on(s.uncork()).map_err(|e| e.to_string()),
        }
    }

    pub fn pause(&self) -> Result<(), String> {
        match self {
            Stream::Device(s, _) => s.pause().map_err(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            Stream::Playback(s, ..) => futures::executor::block_on(s.cork()).map_err(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            Stream::Record(s, _) => futures::executor::block_on(s.cork()).map_err(|e| e.to_string()),
        }
    }

    /// Returns once everything already written has been heard.
    pub fn drain(&self) -> Result<(), String> {
        match self {
            Stream::Device(..) => {
                std::thread::sleep(std::time::Duration::from_millis(150));
                Ok(())
            }
            #[cfg(target_os = "linux")]
            Stream::Playback(s, ..) => futures::executor::block_on(s.drain()).map_err(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            Stream::Record(..) => Ok(()),
        }
    }

    /// The device or sound server went away under this stream: it has to be opened again.
    pub fn lost(&self) -> bool {
        match self {
            Stream::Device(_, lost) => lost.load(std::sync::atomic::Ordering::Acquire),
            #[cfg(target_os = "linux")]
            Stream::Playback(_, w, _) | Stream::Record(_, w) => w.lost(),
        }
    }

    /// Fits the server's buffer to what is playing and to how it has coped; call about once
    /// a second. `true` when the stream ran dry or its buffer changed since the last look.
    pub fn tune(&self, call: bool) -> bool {
        match self {
            #[cfg(target_os = "linux")]
            Stream::Playback(s, _, tuner) => tuner.tune(s, call),
            _ => {
                let _ = call;
                false
            }
        }
    }

    /// A paused ALSA stream still holds its card, shutting a sound server out: close it instead.
    pub fn holds_card(&self) -> bool {
        cfg!(target_os = "linux") && matches!(self, Stream::Device(..))
    }
}

/// How big a server stream's buffer should be.
#[cfg(any(target_os = "linux", test))]
mod buffering {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::{Duration, Instant};

    use super::Latency;

    /// Where each kind starts, how far a gap moves it, and where it stops. A call's cap keeps
    /// the speaker inside the echo canceller's tail.
    const CALL: (u32, u32, u32) = (60, 40, 160);
    const MEDIA: (u32, u32, u32) = (150, 150, 600);
    /// This long without a gap and one step is given back.
    const CALM: Duration = Duration::from_secs(120);

    /// What each kind has grown to, so the next stream starts there.
    pub struct Learned {
        call: AtomicU32,
        media: AtomicU32,
    }

    impl Learned {
        pub const fn new() -> Self {
            Learned { call: AtomicU32::new(CALL.0), media: AtomicU32::new(MEDIA.0) }
        }

        fn of(&self, latency: Latency) -> (&AtomicU32, (u32, u32, u32)) {
            match latency {
                Latency::Call => (&self.call, CALL),
                _ => (&self.media, MEDIA),
            }
        }
    }

    pub static LEARNED: Learned = Learned::new();

    pub struct Buffering {
        latency: Latency,
        ms: u32,
        /// Gaps already answered.
        seen: u32,
        calm_since: Option<Instant>,
    }

    impl Buffering {
        pub fn new(learned: &Learned, latency: Latency) -> Self {
            let ms = match latency {
                Latency::Fixed(ms) => ms,
                kind => learned.of(kind).0.load(Ordering::Relaxed),
            };
            Buffering { latency, ms, seen: 0, calm_since: None }
        }

        pub fn ms(&self) -> u32 {
            self.ms
        }

        /// Gaps up to now are not the buffer's doing.
        pub fn forgive(&mut self, underflows: u32) {
            self.seen = underflows;
            self.calm_since = None;
        }

        /// Whether the stream ran dry since the last look, and the buffer it should have now
        /// if that is not what it has.
        pub fn look(&mut self, learned: &Learned, call: bool, underflows: u32, now: Instant) -> (bool, Option<u32>) {
            let dry = underflows != self.seen;
            self.seen = underflows;
            if let Latency::Fixed(_) = self.latency {
                return (dry, None);
            }
            let kind = if call { Latency::Call } else { Latency::Media };
            let (held, (start, step, most)) = learned.of(kind);
            let mut ms = held.load(Ordering::Relaxed);
            // A gap from before a change of kind says nothing about the new one.
            if kind != self.latency {
                self.latency = kind;
                self.calm_since = None;
            } else if dry {
                ms = (ms + step).min(most);
                self.calm_since = None;
            } else if now.duration_since(*self.calm_since.get_or_insert(now)) >= CALM {
                ms = ms.saturating_sub(step).max(start);
                self.calm_since = None;
            }
            held.store(ms, Ordering::Relaxed);
            let change = (ms != self.ms).then_some(ms);
            self.ms = ms;
            (dry, change)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_buffer_grows_on_gaps_and_shrinks_when_calm() {
            let learned = Learned::new();
            let mut b = Buffering::new(&learned, Latency::Media);
            let t = Instant::now();
            assert_eq!(b.look(&learned, false, 0, t), (false, None));
            assert_eq!(b.look(&learned, false, 3, t), (true, Some(300)));
            for n in 4..8 {
                b.look(&learned, false, n, t);
            }
            assert_eq!(b.ms(), 600);
            assert_eq!(b.look(&learned, false, 7, t), (false, None));
            assert_eq!(b.look(&learned, false, 7, t + CALM), (false, Some(450)));
            // The next stream starts where this one got to.
            assert_eq!(Buffering::new(&learned, Latency::Media).ms(), 450);
        }

        #[test]
        fn a_call_stays_short_and_keeps_its_own_size() {
            let learned = Learned::new();
            let mut b = Buffering::new(&learned, Latency::Media);
            let t = Instant::now();
            assert_eq!(b.look(&learned, true, 1, t), (true, Some(60)));
            for n in 2..9 {
                b.look(&learned, true, n, t);
            }
            assert_eq!(b.ms(), 160);
            assert_eq!(b.look(&learned, false, 8, t), (false, Some(150)));
            assert_eq!(b.look(&learned, true, 8, t), (false, Some(160)));
        }

        #[test]
        fn a_fixed_buffer_is_left_alone() {
            let learned = Learned::new();
            let mut b = Buffering::new(&learned, Latency::Fixed(300));
            assert_eq!(b.look(&learned, true, 5, Instant::now()), (true, None));
            assert_eq!(b.ms(), 300);
        }
    }
}

/// PulseAudio's protocol, which PipeWire serves too: no system library or ALSA plugin needed.
#[cfg(target_os = "linux")]
mod pulse {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    use futures::executor::block_on;
    use pulseaudio::{protocol, AsPlaybackSource, Client};

    use super::buffering::{Buffering, LEARNED};
    use super::{Input, Latency, Output, Route};

    pub struct Server {
        client: Arc<Client>,
    }

    // One connection for the process: each client runs a reactor thread of its own.
    static CLIENT: Mutex<Option<Arc<Client>>> = Mutex::new(None);
    // PulseAudio locks streams sharing a sync id into one group, and refuses to mix them.
    static SYNC_ID: AtomicU32 = AtomicU32::new(1);

    #[derive(Default)]
    struct Flags {
        closing: AtomicBool,
        lost: AtomicBool,
    }

    /// Held by the stream; dropping it marks the close as ours.
    pub struct Watch(Arc<Flags>);

    impl Watch {
        pub fn lost(&self) -> bool {
            self.0.lost.load(Ordering::Acquire)
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            self.0.closing.store(true, Ordering::Release);
        }
    }

    /// Held by the stream's callback, which the client drops when its connection dies.
    struct Guard<E: FnMut(String)> {
        flags: Arc<Flags>,
        error: E,
    }

    impl<E: FnMut(String)> Drop for Guard<E> {
        fn drop(&mut self) {
            if !self.flags.closing.load(Ordering::Acquire) {
                self.flags.lost.store(true, Ordering::Release);
                (self.error)("the sound server disconnected".into());
            }
        }
    }

    const BYTES: usize = std::mem::size_of::<f32>();

    fn connect() -> Result<(Arc<Client>, u32), String> {
        let mut held = CLIENT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(client) = held.as_ref() {
            if let Ok(info) = block_on(client.server_info()) {
                return Ok((Arc::clone(client), info.sample_spec.sample_rate));
            }
        }
        let client = Arc::new(Client::from_env(c"Vector").map_err(|e| e.to_string())?);
        let info = block_on(client.server_info()).map_err(|e| e.to_string())?;
        *held = Some(Arc::clone(&client));
        Ok((client, info.sample_spec.sample_rate))
    }

    pub fn output() -> Result<Output, String> {
        let (client, rate) = connect()?;
        // The watchdog compares this to follow device changes; the server moves the stream itself.
        let name = crate::audio_devices::resolved_output_name();
        Ok(Output { rate, channels: 2, name, latency: super::Latency::Media, route: Route::Server(Server { client }) })
    }

    pub fn input() -> Result<Input, String> {
        let (client, rate) = connect()?;
        Ok(Input { rate, channels: 1, route: Route::Server(Server { client }) })
    }

    fn spec(rate: u32, channels: u16) -> (protocol::SampleSpec, protocol::ChannelMap) {
        let format = protocol::SampleFormat::Float32Le;
        let map = if channels == 1 { protocol::ChannelMap::mono() } else { protocol::ChannelMap::stereo() };
        (protocol::SampleSpec { format, channels: channels as u8, sample_rate: rate }, map)
    }

    /// `ms` of audio in bytes.
    fn span(rate: u32, channels: u16, ms: u32) -> u32 {
        rate * ms / 1000 * channels as u32 * BYTES as u32
    }

    pub struct Tuner(Mutex<Buffering>);

    impl Tuner {
        pub fn forgive(&self, stream: &pulseaudio::PlaybackStream) {
            self.0.lock().unwrap_or_else(|e| e.into_inner()).forgive(stream.underflows());
        }

        pub fn tune(&self, stream: &pulseaudio::PlaybackStream, call: bool) -> bool {
            let mut held = self.0.lock().unwrap_or_else(|e| e.into_inner());
            let (dry, change) = held.look(&LEARNED, call, stream.underflows(), Instant::now());
            if let Some(ms) = change {
                let spec = stream.sample_spec();
                let attr = buffer(spec.sample_rate, spec.channels as u16, ms);
                if let Err(e) = block_on(stream.set_buffer_attr(attr)) {
                    log::warn!("audio buffer: {e}");
                }
                log::info!("audio buffer: {ms} ms{}", if dry { " after running dry" } else { "" });
            }
            dry || change.is_some()
        }
    }

    // The server's default target is seconds long.
    fn buffer(rate: u32, channels: u16, ms: u32) -> protocol::stream::BufferAttr {
        protocol::stream::BufferAttr {
            target_length: span(rate, channels, ms),
            minimum_request_length: span(rate, channels, 10),
            ..Default::default()
        }
    }

    impl Server {
        pub fn play(
            self,
            rate: u32,
            channels: u16,
            latency: Latency,
            mut fill: impl FnMut(&mut [f32]) + Send + 'static,
            error: impl FnMut(String) + Send + 'static,
        ) -> Result<(pulseaudio::PlaybackStream, Watch, Tuner), String> {
            let (sample_spec, channel_map) = spec(rate, channels);
            let buffering = Buffering::new(&LEARNED, latency);
            let params = protocol::PlaybackStreamParams {
                sample_spec,
                channel_map,
                sync_id: SYNC_ID.fetch_add(1, Ordering::Relaxed),
                cvolume: Some(protocol::ChannelVolume::norm(channels as u8)),
                // Naming no sink lets the stream follow the default one as it changes.
                buffer_attr: buffer(rate, channels, buffering.ms()),
                flags: protocol::stream::StreamFlags { adjust_latency: true, ..Default::default() },
                ..Default::default()
            };
            let frame = channels as usize * BYTES;
            let flags = Arc::new(Flags::default());
            let guard = Guard { flags: Arc::clone(&flags), error };
            let watch = Watch(flags);
            let mut samples = Vec::new();
            let source = move |out: &mut [u8]| {
                let _held = &guard;
                let len = out.len() / frame * frame;
                samples.clear();
                samples.resize(len / BYTES, 0f32);
                fill(&mut samples);
                for (to, s) in out.chunks_exact_mut(BYTES).zip(&samples) {
                    to.copy_from_slice(&s.to_le_bytes());
                }
                len
            };
            let stream = block_on(self.client.create_playback_stream(params, source.as_playback_source()))
                .map_err(|e| e.to_string())?;
            Ok((stream, watch, Tuner(Mutex::new(buffering))))
        }

        pub fn record(
            self,
            rate: u32,
            channels: u16,
            mut take: impl FnMut(&[f32]) + Send + 'static,
            error: impl FnMut(String) + Send + 'static,
        ) -> Result<(pulseaudio::RecordStream, Watch), String> {
            let (sample_spec, channel_map) = spec(rate, channels);
            let params = protocol::RecordStreamParams {
                sample_spec,
                channel_map,
                cvolume: Some(protocol::ChannelVolume::norm(channels as u8)),
                buffer_attr: protocol::stream::BufferAttr { fragment_size: span(rate, channels, 10), ..Default::default() },
                flags: protocol::stream::StreamFlags { adjust_latency: true, ..Default::default() },
                ..Default::default()
            };
            let flags = Arc::new(Flags::default());
            let guard = Guard { flags: Arc::clone(&flags), error };
            let watch = Watch(flags);
            let mut samples = Vec::new();
            let sink = move |data: &[u8]| {
                let _held = &guard;
                samples.clear();
                samples.extend(data.chunks_exact(BYTES).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])));
                take(&samples);
            };
            let stream = block_on(self.client.create_record_stream(params, sink)).map_err(|e| e.to_string())?;
            Ok((stream, watch))
        }
    }
}

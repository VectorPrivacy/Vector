//! Opens the app's audio streams, all `f32`: on the device cpal resolves, or on Linux through
//! the sound server itself where ALSA has no working route to it.

use cpal::traits::{DeviceTrait, StreamTrait};

pub struct Output {
    pub rate: u32,
    pub channels: u16,
    pub name: String,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    target_ms: u32,
    route: Route,
}

/// Short enough for a call.
const TARGET_MS: u32 = 60;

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
    Playback(pulseaudio::PlaybackStream, pulse::Watch),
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
        Ok(Output { rate: c.sample_rate().0, channels: c.channels(), name, target_ms: TARGET_MS, route: Route::Device(device) })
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
        Some(Output { rate: c.sample_rate().0, channels: c.channels(), name, target_ms: TARGET_MS, route: Route::Device(device) })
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
    pub fn buffered(mut self, ms: u32) -> Self {
        self.target_ms = ms;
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
            Route::Server(server) => server.play(self.rate, self.channels, self.target_ms, fill, error).map(|(s, w)| Stream::Playback(s, w)),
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
            Stream::Playback(s, _) => futures::executor::block_on(s.uncork()).map_err(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            Stream::Record(s, _) => futures::executor::block_on(s.uncork()).map_err(|e| e.to_string()),
        }
    }

    pub fn pause(&self) -> Result<(), String> {
        match self {
            Stream::Device(s, _) => s.pause().map_err(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            Stream::Playback(s, _) => futures::executor::block_on(s.cork()).map_err(|e| e.to_string()),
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
            Stream::Playback(s, _) => futures::executor::block_on(s.drain()).map_err(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            Stream::Record(..) => Ok(()),
        }
    }

    /// The device or sound server went away under this stream: it has to be opened again.
    pub fn lost(&self) -> bool {
        match self {
            Stream::Device(_, lost) => lost.load(std::sync::atomic::Ordering::Acquire),
            #[cfg(target_os = "linux")]
            Stream::Playback(_, w) | Stream::Record(_, w) => w.lost(),
        }
    }

    /// A paused ALSA stream still holds its card, shutting a sound server out: close it instead.
    pub fn holds_card(&self) -> bool {
        cfg!(target_os = "linux") && matches!(self, Stream::Device(..))
    }
}

/// PulseAudio's protocol, which PipeWire serves too: no system library or ALSA plugin needed.
#[cfg(target_os = "linux")]
mod pulse {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};

    use futures::executor::block_on;
    use pulseaudio::{protocol, AsPlaybackSource, Client};

    use super::{Input, Output, Route};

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
        Ok(Output { rate, channels: 2, name, target_ms: super::TARGET_MS, route: Route::Server(Server { client }) })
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

    impl Server {
        pub fn play(
            self,
            rate: u32,
            channels: u16,
            target_ms: u32,
            mut fill: impl FnMut(&mut [f32]) + Send + 'static,
            error: impl FnMut(String) + Send + 'static,
        ) -> Result<(pulseaudio::PlaybackStream, Watch), String> {
            let (sample_spec, channel_map) = spec(rate, channels);
            let params = protocol::PlaybackStreamParams {
                sample_spec,
                channel_map,
                sync_id: SYNC_ID.fetch_add(1, Ordering::Relaxed),
                cvolume: Some(protocol::ChannelVolume::norm(channels as u8)),
                // Naming no sink lets the stream follow the default one as it changes.
                // The server's default target is seconds long.
                buffer_attr: protocol::stream::BufferAttr {
                    target_length: span(rate, channels, target_ms),
                    minimum_request_length: span(rate, channels, 10),
                    ..Default::default()
                },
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
            Ok((stream, watch))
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

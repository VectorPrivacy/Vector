//! Headless video for voice Channels: a camera or a shared screen fed by ffmpeg instead of a
//! webview. ffmpeg only captures or decodes; frames are scaled and encoded here (H.264 Constrained
//! Baseline, Annex-B, as the app's decoder takes it), so the call's rate controller can change the
//! size, frame rate and bitrate, or ask for a keyframe, without restarting the source.
//!
//! The call engine takes one video link per process, so video goes to one call at a time: the
//! most recent one joined.

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use openh264::encoder::{BitRate, Encoder, EncoderConfig, FrameRate, Profile, RateControlMode, UsageType};
use openh264::formats::YUVBuffer;
use openh264::OpenH264API;
use tokio::sync::mpsc;
use vector_core::calls::link::{ToLink, KIND_CONTROL, KIND_FRAME};
use vector_core::calls::platform::LinkConn;
pub use vector_core::calls::wire::VideoKind;
use vector_core::calls::wire::{VideoCodec, VideoHeader, MAX_VIDEO_FRAME, VIDEO_HEADER_LEN, VIDEO_KEY, VIDEO_SCREEN};

/// The largest picture taken from a source; the rate controller scales down from here.
const SOURCE_MAX_HEIGHT: u32 = 1080;
const SOURCE_FPS: u32 = 30;

/// Where a picture comes from: anything ffmpeg can open.
#[derive(Debug, Clone)]
pub struct VideoSource {
    input: Vec<String>,
    audio: bool,
}

impl VideoSource {
    /// Whatever `spec` names: an X display (`:99`), a URL with a scheme (`srt://…`), or else a file,
    /// played once.
    pub fn parse(spec: &str) -> Self {
        if spec.starts_with(':') && spec[1..].split('.').next().is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())) {
            Self::x11(spec)
        } else if spec.contains("://") {
            Self::url(spec)
        } else {
            Self::file(spec, false)
        }
    }

    /// A video file, played at its own speed. `looped` starts it over at the end.
    pub fn file(path: impl Into<String>, looped: bool) -> Self {
        let mut input = vec!["-re".to_string()];
        if looped {
            input.extend(["-stream_loop".into(), "-1".into()]);
        }
        input.extend(["-i".into(), path.into()]);
        Self { input, audio: true }
    }

    /// A stream or a file on the web: `rtmp://`, `srt://`, `rtsp://`, an HLS playlist, a camera device,
    /// or an `http(s)://` link to a video file. Web links are read at their own speed, like files:
    /// otherwise ffmpeg would download as fast as it can and queue the whole soundtrack at once.
    pub fn url(url: impl Into<String>) -> Self {
        let url = url.into();
        let lower = url.to_ascii_lowercase();
        let web_file = (lower.starts_with("http://") || lower.starts_with("https://"))
            && !lower.split(['?', '#']).next().unwrap_or("").ends_with(".m3u8");
        let mut input = Vec::new();
        if web_file {
            input.push("-re".to_string());
        }
        input.extend(["-i".to_string(), url]);
        Self { input, audio: true }
    }

    /// An X11 display, such as an Xvfb virtual screen (`":99"`).
    pub fn x11(display: impl Into<String>) -> Self {
        Self { input: vec!["-f".into(), "x11grab".into(), "-framerate".into(), SOURCE_FPS.to_string(), "-i".into(), display.into()], audio: false }
    }

    /// ffmpeg's input options as given, ending with its `-i`.
    pub fn ffmpeg<I: IntoIterator<Item = S>, S: Into<String>>(args: I) -> Self {
        Self { input: args.into_iter().map(Into::into).collect(), audio: false }
    }

    /// Also play the source's sound into the call, as the bot's voice. On for files and URLs.
    pub fn with_audio(mut self, on: bool) -> Self {
        self.audio = on;
        self
    }

    fn audio_command(&self) -> Command {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]).args(&self.input).args([
            "-vn", "-ac", "2", "-ar", &crate::ENGINE_RATE.to_string(), "-f", "s16le", "pipe:1",
        ]);
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        cmd
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]).args(&self.input).args([
            "-an",
            "-vf",
            &format!("scale=-2:'min({SOURCE_MAX_HEIGHT},ih)',fps={SOURCE_FPS},format=yuv420p"),
            "-f",
            "yuv4mpegpipe",
            "pipe:1",
        ]);
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        cmd
    }
}

impl From<&str> for VideoSource {
    fn from(spec: &str) -> Self {
        Self::parse(spec)
    }
}

impl From<String> for VideoSource {
    fn from(spec: String) -> Self {
        Self::parse(&spec)
    }
}

/// What the call asks of one picture.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Target {
    kbps: u32,
    width: u32,
    height: u32,
    fps: u32,
}

#[derive(Default)]
struct Steer {
    target: Mutex<Option<Target>>,
    keyframe: AtomicBool,
    skip: AtomicBool,
}

/// The link this process hands the call engine, and what the engine asks of each picture.
struct Link {
    frames: mpsc::Sender<Bytes>,
    steer: [Arc<Steer>; 2],
    paused: Arc<AtomicBool>,
}

static TAKER: Mutex<Option<mpsc::Sender<LinkConn>>> = Mutex::new(None);
static LINK: Mutex<Option<Arc<Link>>> = Mutex::new(None);

pub(crate) fn set_taker(taker: Option<mpsc::Sender<LinkConn>>) {
    *TAKER.lock().unwrap_or_else(|e| e.into_inner()) = taker;
    LINK.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// The current call's link, opened on first use.
async fn link() -> Result<Arc<Link>, String> {
    if let Some(l) = LINK.lock().unwrap_or_else(|e| e.into_inner()).clone().filter(|l| !l.frames.is_closed()) {
        return Ok(l);
    }
    let taker = TAKER.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or("Not in a call with video")?;
    let (to_web, mut from_engine) = mpsc::channel::<Bytes>(64);
    let (frames, from_web) = mpsc::channel::<Bytes>(8);
    taker.send(LinkConn { to_web, from_web }).await.map_err(|_| "The call ended")?;
    let caps = br#"{"t":"caps","encode":["h264"],"decode":[]}"#;
    let mut msg = vec![KIND_CONTROL];
    msg.extend_from_slice(caps);
    frames.send(Bytes::from(msg)).await.map_err(|_| "The call ended")?;
    let link = Arc::new(Link { frames, steer: Default::default(), paused: Arc::new(AtomicBool::new(false)) });
    let (steer, paused) = (link.steer.clone(), link.paused.clone());
    // spawn-detached: reads the engine's steering for this link; no account state.
    tokio::spawn(async move {
        while let Some(msg) = from_engine.recv().await {
            if let Some(c) = parse_to_link(&msg) {
                apply(&steer, &paused, c);
            }
        }
    });
    *LINK.lock().unwrap_or_else(|e| e.into_inner()) = Some(link.clone());
    Ok(link)
}

fn parse_to_link(msg: &[u8]) -> Option<ToLink> {
    msg.split_first().filter(|(k, _)| **k == KIND_CONTROL).and_then(|(_, body)| serde_json::from_slice(body).ok())
}

fn apply(steer: &[Arc<Steer>; 2], paused: &AtomicBool, c: ToLink) {
    match c {
        ToLink::Rate { kind, kbps, width, height, fps } => {
            *steer[kind.index()].target.lock().unwrap_or_else(|e| e.into_inner()) = Some(Target { kbps, width, height, fps });
        }
        ToLink::Keyframe { kind } => steer[kind.index()].keyframe.store(true, Ordering::SeqCst),
        ToLink::Skip { kind } => steer[kind.index()].skip.store(true, Ordering::SeqCst),
        ToLink::Pause { on } => paused.store(on, Ordering::SeqCst),
        ToLink::Peer { .. } | ToLink::Codec { .. } => {}
    }
}

/// A picture being sent; [`stop`](Self::stop) it, or drop it, to end it.
pub struct VideoShare {
    channel_hex: String,
    kind: VideoKind,
    child: Option<Arc<Mutex<Child>>>,
    audio: Option<Child>,
    done: Arc<AtomicBool>,
    frames: Arc<AtomicU32>,
}

impl VideoShare {
    pub fn kind(&self) -> VideoKind {
        self.kind
    }

    /// Frames sent so far.
    pub fn frames_sent(&self) -> u32 {
        self.frames.load(Ordering::SeqCst)
    }

    /// Whether the source has ended (a file finished, a stream dropped).
    pub fn ended(&self) -> bool {
        self.done.load(Ordering::SeqCst)
    }

    pub fn stop(self) {}
}

impl Drop for VideoShare {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(c) = &self.child {
            let _ = c.lock().unwrap_or_else(|e| e.into_inner()).kill();
        }
        if let Some(a) = self.audio.as_mut() {
            let _ = a.kill();
        }
        let _ = vector_core::calls::voice::set_video_in(&self.channel_hex, self.kind, false);
    }
}

/// Start sending `source` as this call's camera or shared screen. Needs the Video permission.
pub async fn share(channel_hex: &str, source: &VideoSource, kind: VideoKind) -> Result<VideoShare, String> {
    let link = link().await?;
    let mut child = source.command().spawn().map_err(|e| format!("couldn't start ffmpeg: {e}"))?;
    let stdout = child.stdout.take().ok_or("ffmpeg gave no output")?;
    let stderr = child.stderr.take();
    let child = Arc::new(Mutex::new(child));
    let done = Arc::new(AtomicBool::new(false));
    let frames = Arc::new(AtomicU32::new(0));
    let mut reader = BufReader::new(stdout);
    let (width, height) = match read_header(&mut reader) {
        Ok(size) => size,
        Err(e) => {
            let _ = child.lock().unwrap_or_else(|e| e.into_inner()).kill();
            let why = stderr.map(|mut s| {
                let mut out = String::new();
                let _ = s.read_to_string(&mut out);
                out
            });
            return Err(format!("{e}{}", why.filter(|w| !w.trim().is_empty()).map(|w| format!(": {}", w.trim())).unwrap_or_default()));
        }
    };
    let pump = Pump { link: link.clone(), kind, src: (width, height), done: done.clone(), frames: frames.clone() };
    std::thread::Builder::new()
        .name("vector-video".into())
        .spawn(move || pump.run(reader))
        .map_err(|e| e.to_string())?;
    if let Err(e) = turn_on(channel_hex, kind).await {
        done.store(true, Ordering::SeqCst);
        let _ = child.lock().unwrap_or_else(|e| e.into_inner()).kill();
        return Err(e);
    }
    let audio = if source.audio { play_audio(channel_hex, source, done.clone()) } else { None };
    Ok(VideoShare { channel_hex: channel_hex.to_string(), kind, child: Some(child), audio, done, frames })
}

/// The source's sound, read in real time and queued as the call's voice.
fn play_audio(channel_hex: &str, source: &VideoSource, done: Arc<AtomicBool>) -> Option<Child> {
    let engine = crate::engine_in(channel_hex)?;
    let mut child = source.audio_command().spawn().ok()?;
    let mut out = child.stdout.take()?;
    let spawned = std::thread::Builder::new().name("vector-video-audio".into()).spawn(move || {
        let mut bytes = vec![0u8; crate::FRAME * 2 * 2];
        let mut pcm = vec![0i16; crate::FRAME * 2];
        while !done.load(Ordering::SeqCst) && out.read_exact(&mut bytes).is_ok() {
            for (s, b) in pcm.iter_mut().zip(bytes.chunks_exact(2)) {
                *s = i16::from_le_bytes([b[0], b[1]]);
            }
            if !engine.say_stereo(&pcm) {
                break;
            }
        }
    });
    if spawned.is_err() {
        let _ = child.kill();
        return None;
    }
    Some(child)
}

/// The call takes the link a moment after it is handed over.
async fn turn_on(channel_hex: &str, kind: VideoKind) -> Result<(), String> {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        match vector_core::calls::voice::set_video_in(channel_hex, kind, true) {
            Ok(()) => return Ok(()),
            Err(e) if e.contains("isn't ready") && Instant::now() < until => tokio::time::sleep(Duration::from_millis(100)).await,
            Err(e) => return Err(e),
        }
    }
}

/// Pictures a program draws itself (an avatar, a renderer, a game), pushed as they are made.
/// Drop it to end the share's source.
pub struct VideoFrames {
    width: u32,
    height: u32,
    tx: std::sync::mpsc::SyncSender<Vec<u8>>,
}

impl VideoFrames {
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// One picture as I420 (Y, then U and V at half size). False once the share has stopped.
    /// A push while the encoder is still busy with the last one is dropped.
    pub fn push_i420(&self, i420: &[u8]) -> bool {
        if i420.len() != (self.width * self.height * 3 / 2) as usize {
            return true;
        }
        !matches!(self.tx.try_send(i420.to_vec()), Err(std::sync::mpsc::TrySendError::Disconnected(_)))
    }

    /// One picture as RGBA, 4 bytes a pixel, row by row.
    pub fn push_rgba(&self, rgba: &[u8]) -> bool {
        let (w, h) = (self.width as usize, self.height as usize);
        if rgba.len() != w * h * 4 {
            return true;
        }
        let mut out = vec![0u8; w * h * 3 / 2];
        rgba_to_i420(rgba, w, h, &mut out);
        !matches!(self.tx.try_send(out), Err(std::sync::mpsc::TrySendError::Disconnected(_)))
    }
}

/// BT.601 limited range, chroma averaged over each 2x2 block.
fn rgba_to_i420(rgba: &[u8], w: usize, h: usize, out: &mut [u8]) {
    let (y_plane, rest) = out.split_at_mut(w * h);
    let (u_plane, v_plane) = rest.split_at_mut(w / 2 * h / 2);
    for y in 0..h {
        for x in 0..w {
            let p = &rgba[(y * w + x) * 4..];
            let (r, g, b) = (p[0] as i32, p[1] as i32, p[2] as i32);
            y_plane[y * w + x] = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16).clamp(0, 255) as u8;
        }
    }
    for y in 0..h / 2 {
        for x in 0..w / 2 {
            let (mut r, mut g, mut b) = (0i32, 0i32, 0i32);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = &rgba[((2 * y + dy) * w + 2 * x + dx) * 4..];
                r += p[0] as i32;
                g += p[1] as i32;
                b += p[2] as i32;
            }
            let (r, g, b) = (r / 4, g / 4, b / 4);
            u_plane[y * (w / 2) + x] = (((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
            v_plane[y * (w / 2) + x] = (((112 * r - 94 * g - 18 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
        }
    }
}

/// Start a camera or shared screen this program draws: push pictures of `width` x `height` (even
/// numbers) to the returned [`VideoFrames`] at whatever rate it renders, up to 30 a second.
pub async fn share_frames(channel_hex: &str, width: u32, height: u32, kind: VideoKind) -> Result<(VideoShare, VideoFrames), String> {
    if width < 2 || height < 2 || width % 2 != 0 || height % 2 != 0 {
        return Err("width and height must be even and at least 2".into());
    }
    let link = link().await?;
    let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(1);
    let done = Arc::new(AtomicBool::new(false));
    let frames = Arc::new(AtomicU32::new(0));
    let pump = Pump { link, kind, src: (width, height), done: done.clone(), frames: frames.clone() };
    std::thread::Builder::new()
        .name("vector-video".into())
        .spawn(move || {
            pump.run_with(move |frame| match rx.recv() {
                Ok(pic) => {
                    frame.copy_from_slice(&pic);
                    true
                }
                Err(_) => false,
            })
        })
        .map_err(|e| e.to_string())?;
    if let Err(e) = turn_on(channel_hex, kind).await {
        done.store(true, Ordering::SeqCst);
        return Err(e);
    }
    let share = VideoShare { channel_hex: channel_hex.to_string(), kind, child: None, audio: None, done, frames };
    Ok((share, VideoFrames { width, height, tx }))
}

/// The `YUV4MPEG2 W.. H..` line ffmpeg writes first.
fn read_header(r: &mut impl BufRead) -> Result<(u32, u32), String> {
    let mut line = String::new();
    r.read_line(&mut line).map_err(|e| e.to_string())?;
    if !line.starts_with("YUV4MPEG2") {
        return Err("ffmpeg couldn't open the source".into());
    }
    let field = |p: char| line.split_whitespace().find_map(|t| t.strip_prefix(p).and_then(|v| v.parse::<u32>().ok()));
    match (field('W'), field('H')) {
        (Some(w), Some(h)) if w > 0 && h > 0 => Ok((w, h)),
        _ => Err("ffmpeg gave no picture size".into()),
    }
}

struct Pump {
    link: Arc<Link>,
    kind: VideoKind,
    src: (u32, u32),
    done: Arc<AtomicBool>,
    frames: Arc<AtomicU32>,
}

impl Pump {
    fn run(self, mut reader: impl BufRead) {
        let mut line = String::new();
        self.run_with(move |frame| {
            line.clear();
            reader.read_line(&mut line).is_ok_and(|n| n > 0) && reader.read_exact(frame).is_ok()
        });
    }

    /// `next` fills the buffer with the next I420 picture, or returns false when the source ends.
    fn run_with(self, mut next: impl FnMut(&mut [u8]) -> bool) {
        let (sw, sh) = (self.src.0 as usize, self.src.1 as usize);
        let mut frame = vec![0u8; sw * sh * 3 / 2];
        let steer = self.link.steer[self.kind.index()].clone();
        let start = Instant::now();
        let mut enc: Option<(Encoder, Target, (u32, u32))> = None;
        let mut next_due = Duration::ZERO;
        let mut seq = 0u32;
        let mut out = Vec::new();
        while !self.done.load(Ordering::SeqCst) {
            if !next(&mut frame) {
                break;
            }
            let at = start.elapsed();
            let target = steer.target.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or(Target { kbps: 1000, width: 0, height: 720, fps: 15 });
            let interval = Duration::from_secs_f64(1.0 / target.fps.clamp(1, SOURCE_FPS) as f64);
            // A grid, not "now + interval": source frames arrive with jitter around the same rate.
            if self.link.paused.load(Ordering::SeqCst) || at + interval / 4 < next_due || steer.skip.swap(false, Ordering::SeqCst) {
                continue;
            }
            next_due = next_due.max(at.saturating_sub(interval)) + interval;
            let size = fit(self.src, target);
            if enc.as_ref().map_or(true, |(_, t, s)| *t != target || *s != size) {
                match encoder(self.kind, target) {
                    Ok(e) => enc = Some((e, target, size)),
                    Err(e) => {
                        vector_core::log_warn!("[video] no H.264 encoder: {e}");
                        break;
                    }
                }
            }
            let (e, _, _) = enc.as_mut().unwrap();
            let scaled = scale_i420(&frame, self.src, size);
            let yuv = YUVBuffer::from_vec(scaled, size.0 as usize, size.1 as usize);
            if steer.keyframe.swap(false, Ordering::SeqCst) {
                e.force_intra_frame();
            }
            let Ok(bits) = e.encode(&yuv) else { continue };
            out.clear();
            bits.write_vec(&mut out);
            if out.is_empty() || 1 + VIDEO_HEADER_LEN + out.len() > MAX_VIDEO_FRAME {
                continue;
            }
            let key = matches!(bits.frame_type(), openh264::encoder::FrameType::IDR | openh264::encoder::FrameType::I);
            let mut msg = vec![0u8; 1 + VIDEO_HEADER_LEN];
            msg[0] = KIND_FRAME;
            let flags = if key { VIDEO_KEY } else { 0 } | if self.kind == VideoKind::Screen { VIDEO_SCREEN } else { 0 };
            VideoHeader { seq, ts_us: at.as_micros() as u64, flags, codec: VideoCodec::H264 }.write(&mut msg[1..]);
            msg.extend_from_slice(&out);
            seq = seq.wrapping_add(1);
            if self.link.frames.blocking_send(Bytes::from(msg)).is_err() {
                break;
            }
            self.frames.fetch_add(1, Ordering::SeqCst);
        }
        self.done.store(true, Ordering::SeqCst);
    }
}

fn encoder(kind: VideoKind, t: Target) -> Result<Encoder, String> {
    let usage = if kind == VideoKind::Screen { UsageType::ScreenContentRealTime } else { UsageType::CameraVideoRealTime };
    let config = EncoderConfig::new()
        .bitrate(BitRate::from_bps(t.kbps.max(50) * 1000))
        .max_frame_rate(FrameRate::from_hz(t.fps.clamp(1, SOURCE_FPS) as f32))
        .usage_type(usage)
        .rate_control_mode(RateControlMode::Bitrate)
        .profile(Profile::Baseline)
        .skip_frames(false);
    Encoder::with_api_config(OpenH264API::from_source(), config).map_err(|e| e.to_string())
}

/// The size to send: within what the call asks (0 = no limit), the source's shape kept, even.
fn fit(src: (u32, u32), t: Target) -> (u32, u32) {
    let (sw, sh) = (src.0 as f64, src.1 as f64);
    let mut s: f64 = 1.0;
    if t.height > 0 {
        s = s.min(t.height as f64 / sh);
    }
    if t.width > 0 {
        s = s.min(t.width as f64 / sw);
    }
    let even = |v: f64| ((v.round() as u32) & !1).max(2);
    (even(sw * s), even(sh * s))
}

/// Bilinear resize of a packed I420 picture.
fn scale_i420(src: &[u8], from: (u32, u32), to: (u32, u32)) -> Vec<u8> {
    let (fw, fh, tw, th) = (from.0 as usize, from.1 as usize, to.0 as usize, to.1 as usize);
    if (fw, fh) == (tw, th) {
        return src.to_vec();
    }
    let mut out = vec![0u8; tw * th * 3 / 2];
    let (y_src, rest) = src.split_at(fw * fh);
    let (u_src, v_src) = rest.split_at(fw / 2 * fh / 2);
    let (y_out, rest) = out.split_at_mut(tw * th);
    let (u_out, v_out) = rest.split_at_mut(tw / 2 * th / 2);
    plane(y_src, fw, fh, y_out, tw, th);
    plane(u_src, fw / 2, fh / 2, u_out, tw / 2, th / 2);
    plane(v_src, fw / 2, fh / 2, v_out, tw / 2, th / 2);
    out
}

fn plane(src: &[u8], sw: usize, sh: usize, dst: &mut [u8], dw: usize, dh: usize) {
    if sw == 0 || sh == 0 || dw == 0 || dh == 0 {
        return;
    }
    let xr = ((sw as u64) << 16) / dw as u64;
    let yr = ((sh as u64) << 16) / dh as u64;
    for y in 0..dh {
        let fy = ((y as u64 * yr) + (yr >> 1)).saturating_sub(1 << 15);
        let y0 = ((fy >> 16) as usize).min(sh - 1);
        let y1 = (y0 + 1).min(sh - 1);
        let wy = (fy & 0xffff) as u32;
        for x in 0..dw {
            let fx = ((x as u64 * xr) + (xr >> 1)).saturating_sub(1 << 15);
            let x0 = ((fx >> 16) as usize).min(sw - 1);
            let x1 = (x0 + 1).min(sw - 1);
            let wx = (fx & 0xffff) as u32;
            let a = src[y0 * sw + x0] as u32 * (65536 - wx) + src[y0 * sw + x1] as u32 * wx;
            let b = src[y1 * sw + x0] as u32 * (65536 - wx) + src[y1 * sw + x1] as u32 * wx;
            let v = ((a >> 8) as u64 * (65536 - wy as u64) + (b >> 8) as u64 * wy as u64) >> 24;
            dst[y * dw + x] = v.min(255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_keeps_shape_and_limits() {
        assert_eq!(fit((1920, 1080), Target { kbps: 300, width: 0, height: 720, fps: 5 }), (1280, 720));
        assert_eq!(fit((1920, 1080), Target { kbps: 150, width: 320, height: 180, fps: 15 }), (320, 180));
        assert_eq!(fit((1280, 720), Target { kbps: 2500, width: 0, height: 0, fps: 30 }), (1280, 720));
        assert_eq!(fit((1280, 720), Target { kbps: 4000, width: 0, height: 1080, fps: 30 }), (1280, 720));
    }

    #[test]
    fn scaling_keeps_a_flat_picture_flat() {
        let src = vec![128u8; 64 * 48 * 3 / 2];
        let out = scale_i420(&src, (64, 48), (32, 24));
        assert_eq!(out.len(), 32 * 24 * 3 / 2);
        assert!(out.iter().all(|&v| (127..=128).contains(&v)));
    }

    #[test]
    fn encodes_annexb_with_a_keyframe_first() {
        let mut e = encoder(VideoKind::Screen, Target { kbps: 500, width: 0, height: 0, fps: 15 }).unwrap();
        let yuv = YUVBuffer::from_vec(vec![90u8; 320 * 240 * 3 / 2], 320, 240);
        let bits = e.encode(&yuv).unwrap();
        let out = bits.to_vec();
        assert!(out.starts_with(&[0, 0, 0, 1]) || out.starts_with(&[0, 0, 1]));
        assert!(matches!(bits.frame_type(), openh264::encoder::FrameType::IDR));
    }

    #[test]
    fn rgba_converts_to_i420() {
        let rgba: Vec<u8> = [255u8, 255, 255, 255].repeat(4).into_iter().chain([0u8, 0, 0, 255].repeat(4)).collect();
        let mut out = vec![0u8; 4 * 2 * 3 / 2];
        rgba_to_i420(&rgba, 4, 2, &mut out);
        assert_eq!(&out[..4], &[235; 4]);
        assert_eq!(&out[4..8], &[16; 4]);
        assert!(out[8..].iter().all(|&c| (127..=129).contains(&c)));
    }

    #[test]
    fn a_spec_names_its_kind_of_source() {
        assert_eq!(VideoSource::parse(":99").input[..2], ["-f", "x11grab"]);
        assert!(!VideoSource::parse(":99").audio);
        assert_eq!(VideoSource::parse("srt://0.0.0.0:9000").input, ["-i", "srt://0.0.0.0:9000"]);
        assert_eq!(VideoSource::parse("clip.mp4").input, ["-re", "-i", "clip.mp4"]);
        assert_eq!(VideoSource::parse("https://cdn.example/v.mp4?x=1").input, ["-re", "-i", "https://cdn.example/v.mp4?x=1"]);
        assert_eq!(VideoSource::parse("https://cdn.example/live.m3u8").input, ["-i", "https://cdn.example/live.m3u8"]);
        assert!(VideoSource::parse("clip.mp4").audio);
    }

    #[test]
    fn reads_the_stream_header() {
        let mut r = std::io::Cursor::new(b"YUV4MPEG2 W1280 H720 F30:1 Ip A1:1 C420jpeg\n".to_vec());
        assert_eq!(read_header(&mut r).unwrap(), (1280, 720));
    }

    #[test]
    fn steering_follows_the_engine() {
        let steer: [Arc<Steer>; 2] = Default::default();
        let paused = AtomicBool::new(false);
        let msg = vector_core::calls::link::control(&ToLink::Rate { kind: VideoKind::Screen, kbps: 600, width: 0, height: 1080, fps: 8 });
        let c = parse_to_link(&msg).expect("a control");
        apply(&steer, &paused, c);
        assert_eq!(steer[VideoKind::Screen.index()].target.lock().unwrap().unwrap().fps, 8);
        let c = parse_to_link(&vector_core::calls::link::control(&ToLink::Keyframe { kind: VideoKind::Screen })).expect("a control");
        apply(&steer, &paused, c);
        assert!(steer[VideoKind::Screen.index()].keyframe.load(Ordering::SeqCst));
    }
}

#[cfg(test)]
mod pipeline {
    use super::*;

    /// A real ffmpeg source through the pump: what comes out must be H.264 a decoder accepts.
    #[test]
    #[ignore = "needs ffmpeg"]
    fn ffmpeg_source_comes_out_decodable() {
        let src = VideoSource::ffmpeg(["-re", "-f", "lavfi", "-i", "testsrc2=size=640x360:rate=30", "-t", "3"]);
        let mut child = src.command().spawn().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let size = read_header(&mut reader).unwrap();
        let (frames, mut rx) = mpsc::channel(512);
        let link = Arc::new(Link { frames, steer: Default::default(), paused: Arc::new(AtomicBool::new(false)) });
        *link.steer[VideoKind::Screen.index()].target.lock().unwrap() = Some(Target { kbps: 800, width: 0, height: 0, fps: 30 });
        let sent = Arc::new(AtomicU32::new(0));
        Pump { link, kind: VideoKind::Screen, src: size, done: Arc::new(AtomicBool::new(false)), frames: sent.clone() }.run(reader);
        let mut stream = Vec::new();
        let mut keys = 0;
        while let Ok(msg) = rx.try_recv() {
            let h = VideoHeader::parse(&msg[1..]).unwrap();
            assert_eq!(msg[0], KIND_FRAME);
            assert_eq!(h.codec, VideoCodec::H264);
            assert!(h.flags & VIDEO_SCREEN != 0);
            keys += h.is_key() as u32;
            stream.extend_from_slice(&msg[1 + VIDEO_HEADER_LEN..]);
        }
        assert!(sent.load(Ordering::SeqCst) >= 70, "sent {}", sent.load(Ordering::SeqCst));
        assert!(keys >= 1);
        let path = std::env::temp_dir().join("vector-media-pipeline.h264");
        std::fs::write(&path, &stream).unwrap();
        let out = Command::new("ffprobe")
            .args(["-v", "error", "-count_frames", "-select_streams", "v:0", "-show_entries", "stream=codec_name,profile,width,height,nb_read_frames", "-of", "csv=p=0"])
            .arg(&path)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.starts_with("h264,Constrained Baseline,640,360,"), "{text}");
    }
}

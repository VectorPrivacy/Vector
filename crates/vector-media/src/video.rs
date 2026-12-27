//! Headless video for voice Channels: a camera or a shared screen fed by ffmpeg instead of a
//! webview. ffmpeg only captures or decodes; frames are encoded here by the same H.264 sender the
//! Vector app uses (`vector_core::calls::h264`), so the call's rate controller can change the
//! size, frame rate and bitrate, or ask for a keyframe, without restarting the source.
//!
//! Each call this process is in has its own video link, so a bot in several calls can share into
//! each. OpenH264 is compiled from source: see `vector_core::calls::h264` on its patent licence.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use tokio::sync::mpsc;
use vector_core::calls::h264::{Gate, Rate, Sender};
use vector_core::calls::i420;
use vector_core::calls::link::{ToLink, KIND_CONTROL};
use vector_core::calls::platform::LinkConn;
use vector_core::calls::rate::{CAMERA_LADDER, CAMERA_START, SCREEN_LADDER, SCREEN_START};
pub use vector_core::calls::wire::VideoKind;
use vector_core::calls::wire::VideoCodec;

/// The most a source is decoded at: a camera's top rung is 1280x720 (either way up) at 30
/// frames a second; a screen's is its own size, held to 1080 lines, at 30. The call steps down
/// from here in process.
const CAMERA_LONG: u32 = 1280;
const CAMERA_SHORT: u32 = 720;
const SCREEN_MAX_HEIGHT: u32 = 1080;
const SOURCE_FPS: u32 = 30;

/// The protocols a network source may use: never `file`, `pipe`, `fd`, `concat` or `data`, so a
/// URL (or a playlist it fetches) can't make ffmpeg read this machine's files.
const NETWORK_PROTOCOLS: &str = "http,https,tls,tcp,udp,crypto,rtmp,rtmps,srt,rtp,srtp,rtsp,rtsps";

/// Where a picture comes from: anything ffmpeg can open.
#[derive(Debug, Clone)]
pub struct VideoSource {
    input: Vec<String>,
    audio: bool,
    whitelist: Option<&'static str>,
    network: bool,
}

impl VideoSource {
    /// Whatever `spec` names: an X display (`:99`), a URL with a scheme (`srt://…`), or else a
    /// local file, played once. Text from someone else (a chat command) should go through
    /// [`url`](Self::url) instead, which can't name a local file.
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
        Self { input, audio: true, whitelist: Some("file"), network: false }
    }

    /// A stream or a file on the web: `rtmp://`, `srt://`, `rtsp://`, an HLS playlist, or an
    /// `http(s)://` link to a video file. Web links are read at their own speed, like files:
    /// otherwise ffmpeg would download as fast as it can and queue the whole soundtrack at once.
    /// Only network protocols are allowed, so `file://` and the like are refused. ffmpeg dials
    /// it itself, outside Tor or I2P, so under those the share is refused unless the bot allowed
    /// realtime outside the network (`transport::realtime::allow_always`).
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
        Self { input, audio: true, whitelist: Some(NETWORK_PROTOCOLS), network: true }
    }

    /// An X11 display, such as an Xvfb virtual screen (`":99"`).
    pub fn x11(display: impl Into<String>) -> Self {
        Self { input: vec!["-f".into(), "x11grab".into(), "-framerate".into(), SOURCE_FPS.to_string(), "-i".into(), display.into()], audio: false, whitelist: None, network: false }
    }

    /// ffmpeg's input options as given, ending with its `-i`. Nothing is checked or limited:
    /// never build these from someone else's text.
    pub fn ffmpeg<I: IntoIterator<Item = S>, S: Into<String>>(args: I) -> Self {
        Self { input: args.into_iter().map(Into::into).collect(), audio: false, whitelist: None, network: false }
    }

    /// Also play the source's sound into the call, as the bot's voice. On for files and URLs.
    pub fn with_audio(mut self, on: bool) -> Self {
        self.audio = on;
        self
    }

    /// One ffmpeg for both: pictures on stdout, sound (when asked) on stdin, which ffmpeg never
    /// reads with `-nostdin` and so can write to.
    fn command(&self, kind: VideoKind, audio: Option<std::io::PipeWriter>) -> Command {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
        if let Some(w) = self.whitelist {
            cmd.args(["-protocol_whitelist", w]);
        }
        cmd.args(&self.input);
        cmd.args(["-map", "0:v:0", "-an", "-vf", &video_filter(kind), "-f", "yuv4mpegpipe", "pipe:1"]);
        match audio {
            Some(w) => {
                cmd.args(["-map", "0:a:0?", "-vn", "-ac", "2", "-ar", &crate::ENGINE_RATE.to_string(), "-f", "s16le", "pipe:0"]);
                cmd.stdin(Stdio::from(w));
            }
            None => {
                cmd.stdin(Stdio::null());
            }
        }
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        cmd
    }
}

/// Scale down to the most this kind of picture is ever sent at, even sizes, at [`SOURCE_FPS`].
fn video_filter(kind: VideoKind) -> String {
    let (w, h) = match kind {
        VideoKind::Camera => (
            format!("if(gte(iw,ih),min(iw,{CAMERA_LONG}),min(iw,{CAMERA_SHORT}))"),
            format!("if(gte(iw,ih),min(ih,{CAMERA_SHORT}),min(ih,{CAMERA_LONG}))"),
        ),
        VideoKind::Screen => ("iw".to_string(), format!("min(ih,{SCREEN_MAX_HEIGHT})")),
    };
    format!("scale=w='{w}':h='{h}':force_original_aspect_ratio=decrease:force_divisible_by=2,fps={SOURCE_FPS},format=yuv420p")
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

/// What the call engine last asked of this link's pictures.
#[derive(Default)]
struct Steer {
    rate: [Mutex<Option<Rate>>; 2],
    keyframe: [AtomicBool; 2],
    skip: [AtomicBool; 2],
    paused: AtomicBool,
    held: AtomicBool,
    /// 0 none yet, 1 H.264, 2 VP8.
    codec: AtomicU8,
}

impl Steer {
    fn apply(&self, c: ToLink) {
        match c {
            ToLink::Rate { kind, kbps, width, height, fps } => {
                *self.rate[kind.index()].lock().unwrap_or_else(|e| e.into_inner()) = Some(Rate { kbps, width, height, fps });
            }
            ToLink::Keyframe { kind } => self.keyframe[kind.index()].store(true, Ordering::SeqCst),
            ToLink::Skip { kind } => self.skip[kind.index()].store(true, Ordering::SeqCst),
            ToLink::Pause { on } => self.paused.store(on, Ordering::SeqCst),
            ToLink::Hold { on } => self.held.store(on, Ordering::SeqCst),
            ToLink::Codec { codec } => self.codec.store(if codec == VideoCodec::H264 { 1 } else { 2 }, Ordering::SeqCst),
            ToLink::Peer { .. } => {}
        }
    }

    fn gate(&self) -> Gate {
        let codec = match self.codec.load(Ordering::SeqCst) {
            1 => Some(VideoCodec::H264),
            2 => Some(VideoCodec::Vp8),
            _ => None,
        };
        Gate { codec, paused: self.paused.load(Ordering::SeqCst), held: self.held.load(Ordering::SeqCst) }
    }
}

/// One call's video link: what this process sends it, and what its engine asks.
struct Link {
    frames: mpsc::Sender<Bytes>,
    steer: Arc<Steer>,
    /// The share on each picture: a new one ends the one before.
    active: Mutex<[Option<Arc<AtomicBool>>; 2]>,
}

static LINKS: Mutex<Option<HashMap<String, Arc<Link>>>> = Mutex::new(None);
static OPENING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn open_link(channel_hex: &str) -> Option<Arc<Link>> {
    let mut links = LINKS.lock().unwrap_or_else(|e| e.into_inner());
    let links = links.get_or_insert_with(HashMap::new);
    links.retain(|_, l| !l.frames.is_closed());
    links.get(channel_hex).cloned()
}

/// The video link of our call in `channel_hex`, opened on first use.
async fn link(channel_hex: &str) -> Result<Arc<Link>, String> {
    let _one_at_a_time = OPENING.lock().await;
    if let Some(l) = open_link(channel_hex) {
        return Ok(l);
    }
    let taker = vector_core::calls::voice::video_taker_in(channel_hex).ok_or("Not in a call in that channel")?;
    let (to_web, mut from_engine) = mpsc::channel::<Bytes>(64);
    let (frames, from_web) = mpsc::channel::<Bytes>(8);
    taker.send(LinkConn { to_web, from_web }).await.map_err(|_| "The call ended")?;
    let caps = br#"{"t":"caps","encode":["h264"],"decode":[]}"#;
    let mut msg = vec![KIND_CONTROL];
    msg.extend_from_slice(caps);
    frames.send(Bytes::from(msg)).await.map_err(|_| "The call ended")?;
    let link = Arc::new(Link { frames, steer: Arc::default(), active: Mutex::default() });
    let steer = link.steer.clone();
    // spawn-detached: reads the engine's steering for this link; no account state.
    tokio::spawn(async move {
        while let Some(msg) = from_engine.recv().await {
            if let Some(c) = parse_to_link(&msg) {
                steer.apply(c);
            }
        }
    });
    LINKS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(channel_hex.to_string(), link.clone());
    Ok(link)
}

fn parse_to_link(msg: &[u8]) -> Option<ToLink> {
    msg.split_first().filter(|(k, _)| **k == KIND_CONTROL).and_then(|(_, body)| serde_json::from_slice(body).ok())
}

/// ffmpeg, killed and reaped when the last holder lets go; the tail of what it said.
struct Ffmpeg {
    child: Mutex<Child>,
    said: Arc<Mutex<String>>,
}

impl Ffmpeg {
    fn kill(&self) {
        let _ = self.child.lock().unwrap_or_else(|e| e.into_inner()).kill();
    }

    fn said(&self) -> String {
        self.said.lock().unwrap_or_else(|e| e.into_inner()).trim().to_string()
    }
}

impl Drop for Ffmpeg {
    fn drop(&mut self) {
        let child = self.child.get_mut().unwrap_or_else(|e| e.into_inner());
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Read ffmpeg's stderr to its end, so it never blocks on a full pipe; keep the last few lines.
fn drain_stderr(child: &mut Child) -> Arc<Mutex<String>> {
    let said = Arc::new(Mutex::new(String::new()));
    if let Some(err) = child.stderr.take() {
        let keep = said.clone();
        let _ = std::thread::Builder::new().name("vector-video-ffmpeg".into()).spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                let mut s = keep.lock().unwrap_or_else(|e| e.into_inner());
                if s.len() > 2048 {
                    let cut = s.len() - 1024;
                    let cut = (cut..s.len()).find(|&i| s.is_char_boundary(i)).unwrap_or(s.len());
                    s.drain(..cut);
                }
                s.push_str(&line);
                s.push('\n');
            }
        });
    }
    said
}

/// A started source: ffmpeg, its pictures with their size, and its sound if it has any.
struct Opened {
    ffmpeg: Arc<Ffmpeg>,
    video: BufReader<ChildStdout>,
    size: (usize, usize),
    audio: Option<std::io::PipeReader>,
}

/// Start ffmpeg and read its stream header: blocking, as a network source takes time to answer.
fn open(source: &VideoSource, kind: VideoKind, want_audio: bool) -> Result<Opened, String> {
    let (audio, pipe) = if want_audio {
        let (r, w) = std::io::pipe().map_err(|e| e.to_string())?;
        (Some(r), Some(w))
    } else {
        (None, None)
    };
    let mut child = {
        let mut cmd = source.command(kind, pipe);
        cmd.spawn().map_err(|e| format!("couldn't start ffmpeg: {e}"))?
        // Dropping the command drops our copy of the sound pipe's writing end.
    };
    let stdout = child.stdout.take().ok_or("ffmpeg gave no output")?;
    let said = drain_stderr(&mut child);
    let ffmpeg = Arc::new(Ffmpeg { child: Mutex::new(child), said });
    let mut video = BufReader::new(stdout);
    match read_header(&mut video) {
        Ok(size) => Ok(Opened { ffmpeg, video, size, audio }),
        Err(e) => {
            // Its last words follow the closed pipe by a moment.
            ffmpeg.kill();
            drop(audio);
            let said = Arc::clone(&ffmpeg.said);
            drop(ffmpeg);
            std::thread::sleep(Duration::from_millis(50));
            let said = said.lock().unwrap_or_else(|e| e.into_inner()).trim().to_string();
            if want_audio && said.contains("does not contain any stream") {
                return open(source, kind, false);
            }
            Err(if said.is_empty() { e } else { format!("{e}: {said}") })
        }
    }
}

/// A picture being sent; [`stop`](Self::stop) it, or drop it, to end it.
pub struct VideoShare {
    channel_hex: String,
    kind: VideoKind,
    link: Arc<Link>,
    ffmpeg: Option<Arc<Ffmpeg>>,
    done: Arc<AtomicBool>,
    frames: Arc<AtomicU32>,
    audio: bool,
}

impl VideoShare {
    pub fn kind(&self) -> VideoKind {
        self.kind
    }

    /// Frames sent so far.
    pub fn frames_sent(&self) -> u32 {
        self.frames.load(Ordering::SeqCst)
    }

    /// Whether the source has ended (a file finished, a stream dropped), or the call or a newer
    /// share of the same picture took over.
    pub fn ended(&self) -> bool {
        self.done.load(Ordering::SeqCst)
    }

    /// Whether the source's sound plays into the call: false when it has none or wasn't asked for.
    pub fn has_audio(&self) -> bool {
        self.audio
    }

    /// What ffmpeg last reported, such as why a stream dropped.
    pub fn ffmpeg_said(&self) -> Option<String> {
        self.ffmpeg.as_ref().map(|f| f.said()).filter(|s| !s.is_empty())
    }

    pub fn stop(self) {}
}

impl Drop for VideoShare {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(f) = &self.ffmpeg {
            f.kill();
        }
        let ours = {
            let mut active = self.link.active.lock().unwrap_or_else(|e| e.into_inner());
            let slot = &mut active[self.kind.index()];
            let ours = slot.as_ref().is_some_and(|d| Arc::ptr_eq(d, &self.done));
            if ours {
                *slot = None;
            }
            ours
        };
        if ours {
            let _ = vector_core::calls::voice::set_video_in(&self.channel_hex, self.kind, false);
        }
    }
}

/// Mark `done` as the share on `kind`, ending the one it replaces.
fn take_over(link: &Link, kind: VideoKind, done: &Arc<AtomicBool>) {
    let old = link.active.lock().unwrap_or_else(|e| e.into_inner())[kind.index()].replace(done.clone());
    if let Some(old) = old {
        old.store(true, Ordering::SeqCst);
    }
}

/// Start sending `source` as this call's camera or shared screen. Needs the Video permission.
pub async fn share(channel_hex: &str, source: &VideoSource, kind: VideoKind) -> Result<VideoShare, String> {
    if source.network {
        vector_core::transport::realtime::check().map_err(|e| format!("ffmpeg would fetch this source directly, outside the network Vector uses ({e})"))?;
    }
    let link = link(channel_hex).await?;
    let engine = match source.audio {
        true => Some(crate::engine_in(channel_hex).ok_or("This call has no voice to play the source's sound into; share it with_audio(false)")?),
        false => None,
    };
    let (src, want_audio) = (source.clone(), engine.is_some());
    let opened = tokio::task::spawn_blocking(move || open(&src, kind, want_audio))
        .await
        .map_err(|e| e.to_string())??;
    let Opened { ffmpeg, video, size, audio } = opened;
    let done = Arc::new(AtomicBool::new(false));
    let frames = Arc::new(AtomicU32::new(0));
    take_over(&link, kind, &done);
    let has_audio = match (audio, engine) {
        (Some(pcm), Some(engine)) => play_audio(pcm, engine).is_ok(),
        _ => false,
    };
    let mut pump = Pump::new(link.clone(), kind, done.clone(), frames.clone());
    let held = ffmpeg.clone();
    std::thread::Builder::new()
        .name("vector-video".into())
        .spawn(move || {
            pump.from_ffmpeg(video, size);
            // Reaped here: the share may have let go first.
            drop(held);
        })
        .map_err(|e| e.to_string())?;
    let share = VideoShare { channel_hex: channel_hex.to_string(), kind, link, ffmpeg: Some(ffmpeg), done, frames, audio: has_audio };
    turn_on(channel_hex, kind).await?;
    Ok(share)
}

/// The source's sound, read as ffmpeg writes it and queued as the call's voice. The pipe is read
/// to its end even after the call stops taking sound, so ffmpeg never stalls on it.
fn play_audio(mut pcm: std::io::PipeReader, engine: Arc<crate::Engine>) -> std::io::Result<()> {
    std::thread::Builder::new().name("vector-video-audio".into()).spawn(move || {
        let mut bytes = vec![0u8; crate::FRAME * 2 * 2];
        let mut samples = vec![0i16; crate::FRAME * 2];
        let mut live = true;
        while pcm.read_exact(&mut bytes).is_ok() {
            if live {
                for (s, b) in samples.iter_mut().zip(bytes.chunks_exact(2)) {
                    *s = i16::from_le_bytes([b[0], b[1]]);
                }
                live = engine.say_stereo(&samples);
            }
        }
    })?;
    Ok(())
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

/// Why a picture pushed to [`VideoFrames`] was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushError {
    /// Not the size the share was started with: `expected` bytes, `got`.
    WrongSize { expected: usize, got: usize },
    /// The share has stopped.
    Stopped,
}

impl std::fmt::Display for PushError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongSize { expected, got } => write!(f, "a picture of {got} bytes where the share takes {expected}"),
            Self::Stopped => f.write_str("the share has stopped"),
        }
    }
}

impl std::error::Error for PushError {}

/// The newest pushed picture, handed to the encoder; buffers go back and forth, never reallocated.
#[derive(Default)]
struct Slot {
    latest: Option<Vec<u8>>,
    spare: Vec<u8>,
    closed: bool,
}

#[derive(Default)]
struct Exchange {
    slot: Mutex<Slot>,
    ready: Condvar,
}

/// Pictures a program draws itself (an avatar, a renderer, a game), pushed as they are made.
/// Drop it to end the share's source.
pub struct VideoFrames {
    width: u32,
    height: u32,
    x: Arc<Exchange>,
    done: Arc<AtomicBool>,
}

impl VideoFrames {
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn push_with(&self, fill: impl FnOnce(&mut Vec<u8>)) -> Result<(), PushError> {
        if self.done.load(Ordering::SeqCst) {
            return Err(PushError::Stopped);
        }
        let mut s = self.x.slot.lock().unwrap_or_else(|e| e.into_inner());
        // An earlier picture the encoder hasn't taken yet is replaced by this one.
        let mut buf = s.latest.take().unwrap_or_else(|| std::mem::take(&mut s.spare));
        fill(&mut buf);
        s.latest = Some(buf);
        drop(s);
        self.x.ready.notify_one();
        Ok(())
    }

    /// One picture as I420 (Y, then U and V at half size). One pushed while the encoder is
    /// still busy replaces the one it hasn't taken yet.
    pub fn push_i420(&self, i420: &[u8]) -> Result<(), PushError> {
        let expected = i420::len(self.width as usize, self.height as usize);
        if i420.len() != expected {
            return Err(PushError::WrongSize { expected, got: i420.len() });
        }
        self.push_with(|buf| {
            buf.clear();
            buf.extend_from_slice(i420);
        })
    }

    /// One picture as RGBA, 4 bytes a pixel, row by row.
    pub fn push_rgba(&self, rgba: &[u8]) -> Result<(), PushError> {
        let (w, h) = (self.width as usize, self.height as usize);
        if rgba.len() != w * h * 4 {
            return Err(PushError::WrongSize { expected: w * h * 4, got: rgba.len() });
        }
        self.push_with(|buf| {
            buf.resize(i420::len(w, h), 0);
            i420::from_rgb(rgba, w, h, w * 4, 4, false, buf);
        })
    }
}

impl Drop for VideoFrames {
    fn drop(&mut self) {
        self.x.slot.lock().unwrap_or_else(|e| e.into_inner()).closed = true;
        self.x.ready.notify_one();
    }
}

/// Start a camera or shared screen this program draws: push pictures of `width` x `height` (even
/// numbers) to the returned [`VideoFrames`] at whatever rate it renders; the call's frame rate
/// decides how many are sent.
pub async fn share_frames(channel_hex: &str, width: u32, height: u32, kind: VideoKind) -> Result<(VideoShare, VideoFrames), String> {
    if width < 2 || height < 2 || width % 2 != 0 || height % 2 != 0 {
        return Err("width and height must be even and at least 2".into());
    }
    let link = link(channel_hex).await?;
    let x = Arc::new(Exchange::default());
    let done = Arc::new(AtomicBool::new(false));
    let frames = Arc::new(AtomicU32::new(0));
    take_over(&link, kind, &done);
    let mut pump = Pump::new(link.clone(), kind, done.clone(), frames.clone());
    let (xs, size) = (x.clone(), (width as usize, height as usize));
    std::thread::Builder::new().name("vector-video".into()).spawn(move || pump.from_pushes(&xs, size)).map_err(|e| e.to_string())?;
    let share = VideoShare { channel_hex: channel_hex.to_string(), kind, link, ffmpeg: None, done: done.clone(), frames, audio: false };
    turn_on(channel_hex, kind).await?;
    Ok((share, VideoFrames { width, height, x, done }))
}

/// The `YUV4MPEG2 W.. H..` line ffmpeg writes first.
fn read_header(r: &mut impl BufRead) -> Result<(usize, usize), String> {
    let mut line = String::new();
    r.read_line(&mut line).map_err(|e| e.to_string())?;
    if !line.starts_with("YUV4MPEG2") {
        return Err("ffmpeg couldn't open the source".into());
    }
    let field = |p: char| line.split_whitespace().find_map(|t| t.strip_prefix(p).and_then(|v| v.parse::<usize>().ok()));
    match (field('W'), field('H')) {
        (Some(w), Some(h)) if w >= 2 && h >= 2 && w % 2 == 0 && h % 2 == 0 && w <= 8192 && h <= 8192 => Ok((w, h)),
        _ => Err("ffmpeg gave no usable picture size".into()),
    }
}

/// One share's sending thread: pictures in, the shared H.264 sender, frames onto the link.
struct Pump {
    link: Arc<Link>,
    sender: Sender,
    done: Arc<AtomicBool>,
    frames: Arc<AtomicU32>,
    applied: Option<Rate>,
    start: Instant,
}

impl Pump {
    fn new(link: Arc<Link>, kind: VideoKind, done: Arc<AtomicBool>, frames: Arc<AtomicU32>) -> Self {
        let mut sender = Sender::new(kind);
        let r = match kind {
            VideoKind::Camera => CAMERA_LADDER[CAMERA_START],
            VideoKind::Screen => SCREEN_LADDER[SCREEN_START],
        };
        sender.start(r.fps, r.kbps);
        Self { link, sender, done, frames, applied: None, start: Instant::now() }
    }

    fn from_ffmpeg(&mut self, mut reader: BufReader<ChildStdout>, (w, h): (usize, usize)) {
        let mut pic = vec![0u8; i420::len(w, h)];
        let mut line = String::new();
        while !self.done.load(Ordering::SeqCst) {
            line.clear();
            if !reader.read_line(&mut line).is_ok_and(|n| n > 0) || reader.read_exact(&mut pic).is_err() {
                break;
            }
            if !self.send(&pic, w, h) {
                break;
            }
        }
        self.done.store(true, Ordering::SeqCst);
    }

    fn from_pushes(&mut self, x: &Exchange, (w, h): (usize, usize)) {
        let mut pic = Vec::new();
        while !self.done.load(Ordering::SeqCst) {
            let mut s = x.slot.lock().unwrap_or_else(|e| e.into_inner());
            while s.latest.is_none() && !s.closed && !self.done.load(Ordering::SeqCst) {
                s = x.ready.wait_timeout(s, Duration::from_millis(250)).unwrap_or_else(|e| e.into_inner()).0;
            }
            let Some(next) = s.latest.take() else { break };
            s.spare = std::mem::replace(&mut pic, next);
            drop(s);
            if !self.send(&pic, w, h) {
                break;
            }
        }
        self.done.store(true, Ordering::SeqCst);
    }

    /// False once the link is gone.
    fn send(&mut self, pic: &[u8], w: usize, h: usize) -> bool {
        let steer = &self.link.steer;
        let i = self.sender.kind().index();
        let asked = *steer.rate[i].lock().unwrap_or_else(|e| e.into_inner());
        if asked.is_some() && asked != self.applied {
            self.applied = asked;
            self.sender.set_rate(asked.unwrap());
        }
        if steer.keyframe[i].swap(false, Ordering::SeqCst) {
            self.sender.want_key();
        }
        if steer.skip[i].swap(false, Ordering::SeqCst) {
            self.sender.skip_next();
        }
        let ts = self.start.elapsed().as_micros() as u64;
        let Some(msg) = self.sender.frame(pic, w, h, ts, steer.gate()) else { return true };
        if self.link.frames.blocking_send(Bytes::from(msg)).is_err() {
            return false;
        }
        self.frames.fetch_add(1, Ordering::SeqCst);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector_core::calls::link::KIND_FRAME;
    use vector_core::calls::wire::{VideoHeader, VIDEO_HEADER_LEN, VIDEO_SCREEN};

    fn test_link(cap: usize) -> (Arc<Link>, mpsc::Receiver<Bytes>) {
        let (frames, rx) = mpsc::channel(cap);
        (Arc::new(Link { frames, steer: Arc::default(), active: Mutex::default() }), rx)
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
    fn urls_may_not_read_local_files() {
        for spec in ["https://x.example/a.m3u8", "file:///etc/passwd", "concat:/a|/b"] {
            let args: Vec<String> = VideoSource::url(spec).command(VideoKind::Camera, None).get_args().map(|a| a.to_string_lossy().into_owned()).collect();
            let at = args.iter().position(|a| a == "-protocol_whitelist").expect("a whitelist");
            assert!(at < args.iter().position(|a| a == "-i").unwrap());
            let list: Vec<&str> = args[at + 1].split(',').collect();
            for banned in ["file", "pipe", "fd", "concat", "data", "subfile"] {
                assert!(!list.contains(&banned), "{banned} in {list:?}");
            }
        }
        assert!(VideoSource::file("a.mp4", false).command(VideoKind::Camera, None).get_args().any(|a| a == "file"));
    }

    #[test]
    fn reads_the_stream_header() {
        let mut r = std::io::Cursor::new(b"YUV4MPEG2 W1280 H720 F30:1 Ip A1:1 C420jpeg\n".to_vec());
        assert_eq!(read_header(&mut r).unwrap(), (1280, 720));
        let mut odd = std::io::Cursor::new(b"YUV4MPEG2 W1281 H720 F30:1\n".to_vec());
        assert!(read_header(&mut odd).is_err());
    }

    #[test]
    fn steering_follows_the_engine() {
        let steer = Steer::default();
        let msg = vector_core::calls::link::control(&ToLink::Rate { kind: VideoKind::Screen, kbps: 600, width: 0, height: 1080, fps: 8 });
        steer.apply(parse_to_link(&msg).expect("a control"));
        assert_eq!(steer.rate[VideoKind::Screen.index()].lock().unwrap().unwrap().fps, 8);
        steer.apply(parse_to_link(&vector_core::calls::link::control(&ToLink::Keyframe { kind: VideoKind::Screen })).expect("a control"));
        assert!(steer.keyframe[VideoKind::Screen.index()].load(Ordering::SeqCst));
        assert_eq!(steer.gate().codec, None);
        steer.apply(ToLink::Codec { codec: VideoCodec::Vp8 });
        assert_eq!(steer.gate().codec, Some(VideoCodec::Vp8));
    }

    #[test]
    fn nothing_is_sent_until_the_call_names_h264() {
        let (link, mut rx) = test_link(64);
        let mut pump = Pump::new(link.clone(), VideoKind::Camera, Arc::default(), Arc::default());
        let pic = vec![90u8; i420::len(320, 240)];
        assert!(pump.send(&pic, 320, 240));
        link.steer.apply(ToLink::Codec { codec: VideoCodec::Vp8 });
        std::thread::sleep(Duration::from_millis(40));
        assert!(pump.send(&pic, 320, 240));
        assert!(rx.try_recv().is_err());
        link.steer.apply(ToLink::Codec { codec: VideoCodec::H264 });
        std::thread::sleep(Duration::from_millis(40));
        assert!(pump.send(&pic, 320, 240));
        let msg = rx.try_recv().expect("a frame");
        assert!(VideoHeader::parse(&msg[1..]).unwrap().is_key());
    }

    #[test]
    fn pushes_reach_the_encoder_and_wrong_sizes_are_refused() {
        let (link, mut rx) = test_link(64);
        link.steer.apply(ToLink::Codec { codec: VideoCodec::H264 });
        let done = Arc::new(AtomicBool::new(false));
        let sent = Arc::new(AtomicU32::new(0));
        let x = Arc::new(Exchange::default());
        let frames = VideoFrames { width: 64, height: 48, x: x.clone(), done: done.clone() };
        let mut pump = Pump::new(link, VideoKind::Screen, done.clone(), sent.clone());
        let t = std::thread::spawn(move || pump.from_pushes(&x, (64, 48)));
        assert_eq!(frames.push_i420(&[0; 10]), Err(PushError::WrongSize { expected: i420::len(64, 48), got: 10 }));
        assert!(frames.push_rgba(&[0; 64 * 48 * 3]).is_err());
        frames.push_rgba(&vec![200; 64 * 48 * 4]).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while sent.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(frames);
        t.join().unwrap();
        let msg = rx.try_recv().expect("a frame");
        assert_eq!(msg[0], KIND_FRAME);
        assert!(VideoHeader::parse(&msg[1..]).unwrap().flags & VIDEO_SCREEN != 0);
        assert!(done.load(Ordering::SeqCst));
    }

    #[test]
    fn a_new_share_ends_the_one_before() {
        let (link, _rx) = test_link(1);
        let (a, b) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        take_over(&link, VideoKind::Camera, &a);
        take_over(&link, VideoKind::Screen, &b);
        assert!(!a.load(Ordering::SeqCst));
        let c = Arc::new(AtomicBool::new(false));
        take_over(&link, VideoKind::Camera, &c);
        assert!(a.load(Ordering::SeqCst) && !b.load(Ordering::SeqCst) && !c.load(Ordering::SeqCst));
    }

    /// A real ffmpeg source through the pump: what comes out must be H.264 a decoder accepts, at
    /// the size ffmpeg was held to, with one keyframe however the rate moves.
    #[test]
    #[ignore = "needs ffmpeg"]
    fn ffmpeg_source_comes_out_decodable() {
        let src = VideoSource::ffmpeg(["-re", "-f", "lavfi", "-i", "testsrc2=size=1920x1080:rate=30", "-t", "3"]);
        let opened = open(&src, VideoKind::Camera, false).unwrap();
        assert_eq!(opened.size, (1280, 720), "a camera source is decoded at its top rung");
        let (link, mut rx) = test_link(512);
        link.steer.apply(ToLink::Codec { codec: VideoCodec::H264 });
        link.steer.apply(ToLink::Rate { kind: VideoKind::Camera, kbps: 800, width: 640, height: 360, fps: 30 });
        let sent = Arc::new(AtomicU32::new(0));
        let mut pump = Pump::new(link, VideoKind::Camera, Arc::default(), sent.clone());
        let Opened { video, size, ffmpeg, .. } = opened;
        pump.from_ffmpeg(video, size);
        drop(ffmpeg);
        let mut stream = Vec::new();
        let mut keys = 0;
        while let Ok(msg) = rx.try_recv() {
            let h = VideoHeader::parse(&msg[1..]).unwrap();
            keys += h.is_key() as u32;
            stream.extend_from_slice(&msg[1 + VIDEO_HEADER_LEN..]);
        }
        assert!(sent.load(Ordering::SeqCst) >= 60, "sent {}", sent.load(Ordering::SeqCst));
        assert_eq!(keys, 1, "one keyframe: rate steps don't force more");
        let path = std::env::temp_dir().join("vector-media-pipeline.h264");
        std::fs::write(&path, &stream).unwrap();
        let out = Command::new("ffprobe")
            .args(["-v", "error", "-count_frames", "-select_streams", "v:0", "-show_entries", "stream=codec_name,profile,width,height", "-of", "csv=p=0"])
            .arg(&path)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.starts_with("h264,Constrained Baseline,640,360"), "{text}");
    }

    #[test]
    #[ignore = "needs ffmpeg"]
    fn one_ffmpeg_gives_pictures_and_sound() {
        let path = std::env::temp_dir().join("vector-media-av.mp4");
        let made = Command::new("ffmpeg")
            .args(["-y", "-v", "error", "-f", "lavfi", "-i", "testsrc2=size=640x360:rate=30", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000", "-t", "2", "-c:v", "libx264", "-c:a", "aac"])
            .arg(&path)
            .status()
            .unwrap();
        assert!(made.success());
        let src = VideoSource::file(path.to_string_lossy(), false);
        let mut o = open(&src, VideoKind::Screen, true).unwrap();
        assert_eq!(o.size, (640, 360));
        let mut pcm = o.audio.take().expect("a sound pipe");
        let reader = std::thread::spawn(move || {
            let mut all = Vec::new();
            pcm.read_to_end(&mut all).unwrap();
            all.len()
        });
        let mut pic = vec![0u8; i420::len(640, 360)];
        let mut line = String::new();
        let mut n = 0;
        while o.video.read_line(&mut line).is_ok_and(|k| k > 0) && o.video.read_exact(&mut pic).is_ok() {
            line.clear();
            n += 1;
        }
        let bytes = reader.join().unwrap();
        assert!(n >= 55, "{n} pictures");
        assert!(bytes >= 48_000 * 4 * 19 / 10, "{bytes} bytes of sound");
        let silent = VideoSource::ffmpeg(["-re", "-f", "lavfi", "-i", "testsrc2=size=320x240:rate=30", "-t", "1"]);
        let o = open(&silent, VideoKind::Camera, true).expect("a source without sound still opens");
        assert!(o.audio.is_none());
    }
}

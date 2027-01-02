//! What the timeline draws attachments from: thumbhash blurs, pictures decoded once at the size
//! they draw, and each download's progress. Decoding runs off the UI thread; a picture larger
//! than its box is resampled to the box's device pixels, so the GPU never holds a full photo.

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, EntityId, ImageFrame, RenderImage, WeakEntity};
use image::{
    DynamicImage, Frame, ImageDecoder, ImageReader, imageops::FilterType,
};

/// A bubble's picture box: `min(450/w, 350/h, 1)`.
pub const MAX_W: f32 = 450.;
pub const MAX_H: f32 = 350.;

pub fn fit(w: u32, h: u32) -> (f32, f32) {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let s = (MAX_W / w).min(MAX_H / h).min(1.);
    (w * s, h * s)
}

#[derive(Clone)]
pub enum Slot {
    Loading,
    Ready {
        image: Arc<RenderImage>,
        w: u32,
        h: u32,
    },
    Failed,
}

/// A transfer in flight, as its events last reported it.
#[derive(Clone, Default)]
pub struct Transfer {
    /// Percent, once a length is known.
    pub pct: Option<f32>,
    pub bps: Option<f64>,
    /// What it is doing while no bytes move ("decrypting", "saving").
    pub stage: Option<String>,
    /// When the stage began, and the stage's own progress, when it reports one.
    pub stage_at: Option<web_time::Instant>,
    pub stage_pct: Option<f32>,
    /// When an upload's last byte left: the publish that follows has a full ring and no rate.
    pub sent_at: Option<web_time::Instant>,
    /// Where an upload's ring or bar is drawn on its way to `pct`.
    pub glide: Option<Glide>,
    /// How fast an upload is going, and how long it has left.
    pub rate: crate::uprate::UploadRate,
}

/// Upload reports arrive in bursts, so the fill travels to each one over about the gap they have
/// been coming at. It is never ahead of what was reported.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    from: f32,
    to: f32,
    at: web_time::Instant,
    gap: f32,
    secs: f32,
}

impl Glide {
    const SHORTEST: f32 = 0.1;
    const LONGEST: f32 = 2.;
    /// The last stretch: a finished upload isn't kept waiting on its bar.
    const FINISH: f32 = 0.15;

    pub fn still(pct: f32, now: web_time::Instant) -> Self {
        Self { from: pct, to: pct, at: now, gap: 0., secs: 0. }
    }

    /// A new report. A lower one (the upload began again) is taken at once.
    pub fn aim(&mut self, pct: f32, now: web_time::Instant) {
        if pct == self.to {
            return;
        }
        if pct < self.to {
            *self = Self::still(pct, now);
            return;
        }
        let since = now.saturating_duration_since(self.at).as_secs_f32().min(Self::LONGEST);
        self.gap = if self.gap > 0. { (self.gap + since) / 2. } else { since };
        self.from = self.at(now);
        self.to = pct;
        self.at = now;
        // A little over the gap, so it is still moving when the next report lands.
        self.secs = (self.gap * 1.2).clamp(Self::SHORTEST, Self::LONGEST);
        if pct >= 100. {
            self.secs = self.secs.min(Self::FINISH);
        }
    }

    pub fn at(&self, now: web_time::Instant) -> f32 {
        if !self.moving(now) {
            return self.to;
        }
        self.from + (self.to - self.from) * (now.saturating_duration_since(self.at).as_secs_f32() / self.secs)
    }

    pub fn moving(&self, now: web_time::Instant) -> bool {
        !crate::motion::reduced() && now.saturating_duration_since(self.at).as_secs_f32() < self.secs
    }
}

/// Asked for this recently: spared, it may be on its way to the screen.
const GRACE: std::time::Duration = std::time::Duration::from_millis(1500);
/// Each half-life off screen doubles what an entry's bytes weigh against the budget.
const HALF_LIFE: f64 = 10.;
/// The size kept for the sweep's whole idle time; four times larger keeps half as long.
const IDLE_AT: usize = 1 << 20;
/// A decode whose row went this long undrawn while other rows drew (scrolled past) is skipped.
const STALE: std::time::Duration = std::time::Duration::from_secs(1);
/// How long a stage or a publish holds the screen before it earns words: the common, quick
/// transfer goes by without a flash of text.
const GLANCE: std::time::Duration = std::time::Duration::from_secs(1);

/// `STAGE_WORDS`.
fn stage_word(stage: &str) -> String {
    use crate::t;
    match stage {
        "encrypting" => t::file_stage_encrypting().into(),
        "starting" => t::file_stage_starting().into(),
        "decrypting" => t::file_stage_decrypting().into(),
        "verifying" => t::file_stage_verifying().into(),
        "saving" => t::file_stage_saving().into(),
        other => other.to_string(),
    }
}

impl Transfer {
    /// An upload's report: `pct` stays what was said, the glide is what gets drawn.
    pub fn upload_pct(&mut self, pct: f32) {
        let now = web_time::Instant::now();
        self.glide.get_or_insert_with(|| Glide::still(pct, now)).aim(pct, now);
        self.pct = Some(pct);
    }

    /// The fill a ring or bar draws.
    pub fn drawn(&self) -> Glide {
        self.glide.unwrap_or_else(|| Glide::still(self.pct.unwrap_or(0.), web_time::Instant::now()))
    }

    /// The last byte has left: nothing is left to cancel.
    pub fn publishing(&self) -> bool {
        self.pct.is_some_and(|p| p >= 100.)
    }

    /// `UploadOverlay`'s line: "Sending" for a publish that drags on, else the stage once it
    /// has held a moment (`transferStageText`), else nothing while the ring speaks for itself.
    pub fn upload_note(&self) -> String {
        if self.sent_at.is_some_and(|t| t.elapsed() >= GLANCE) {
            return crate::t::file_stage_sending().into();
        }
        let Some(stage) = self.stage.as_deref().filter(|_| self.stage_at.is_some_and(|t| t.elapsed() >= GLANCE)) else {
            return String::new();
        };
        let word = stage_word(stage);
        match self.stage_pct.filter(|&p| p < 100.) {
            Some(p) => crate::t::file_stage_stage_percent(p as u32, &*word).into(),
            None => word,
        }
    }

    /// `transferStageText`, else the rate.
    pub fn note(&self) -> String {
        if let Some(s) = &self.stage {
            return stage_word(s);
        }
        match self.bps.filter(|&b| b > 0.) {
            Some(b) => format!("{}/s", format_bytes_rate(b)),
            None => String::new(),
        }
    }
}

pub enum Source {
    Held([u8; 32]),
    File(PathBuf),
}

/// A picture a message links to.
#[derive(Clone)]
pub enum Linked {
    /// Fetching; the percent once its length is known.
    Loading(Option<f32>),
    Ready {
        image: Arc<RenderImage>,
        w: u32,
        h: u32,
    },
    /// Not a picture, or not reachable: the link stays a link.
    Failed,
}

/// A custom emoji's longest side, in device pixels: its largest display at 3x.
const EMOJI_MAX: u32 = 160;
/// The longest side of one drawn at text size: 40 points at 2x.
const EMOJI_SMALL: u32 = 80;
/// What marks a text-size emoji's cache key.
const SMALL: &str = "\u{0}small";
/// What marks the cache key of one decoded to its box's exact size in device pixels.
const PX: &str = "\u{0}px";

/// The device pixels a linked picture whose own size can't be read first is decoded to fit.
pub(crate) const LINKED_MAX: (u32, u32) = (1600, 800);

/// The box a picture is shown in, in points: a linked one is decoded to exactly the pixels its
/// boxes show of it, never enlarged. The viewer reads its own full-size copy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    w: f32,
    h: f32,
    /// It covers the box, what passes it cut off.
    fill: bool,
}

impl Shown {
    /// Whole inside `w` by `h`.
    pub fn whole(w: f32, h: f32) -> Self {
        Shown { w, h, fill: false }
    }

    /// Covering `w` by `h`.
    pub fn filling(w: f32, h: f32) -> Self {
        Shown { w, h, fill: true }
    }

    /// `w` wide, showing at most `h` of its height: a very tall one is held to a few times that.
    pub fn across(w: f32, h: f32) -> Self {
        Shown::whole(w, h * 3.)
    }

    /// The same box in device pixels.
    fn in_pixels(self) -> Self {
        Shown { w: self.w * scale(), h: self.h * scale(), ..self }
    }

    /// The size a box in device pixels shows a `w` by `h` picture at.
    fn size(self, (w, h): (u32, u32)) -> (u32, u32) {
        let (w, h) = (w.max(1) as f32, h.max(1) as f32);
        let (sw, sh) = (self.w / w, self.h / h);
        let s = if self.fill { sw.max(sh) } else { sw.min(sh) }.min(4096. / w.max(h)).min(1.);
        (((w * s).round() as u32).max(1), ((h * s).round() as u32).max(1))
    }
}

/// The most of a `natural` sized picture any of `boxes` (in device pixels) shows.
fn most_shown(boxes: &[Shown], natural: (u32, u32)) -> Option<(u32, u32)> {
    boxes.iter().map(|b| b.size(natural)).max()
}

/// How long the window keeps its size before what it holds larger than it shows is decoded again
/// at the size shown, and before what it holds smaller is.
const SHRINKS_AFTER: std::time::Duration = std::time::Duration::from_secs(1);
const GROWS_AFTER: std::time::Duration = std::time::Duration::from_millis(150);

type Decoding = futures::channel::oneshot::Receiver<Option<Picture>>;

struct Want {
    key: String,
    hash: Option<[u8; 32]>,
    path: Option<PathBuf>,
    ext: String,
    max: (u32, u32),
    still: bool,
    plays: u32,
}

impl Want {
    fn same(&self, other: &Self) -> bool {
        (self.max, self.still, self.plays) == (other.max, other.still, other.plays)
    }
}

/// A link card's video playing inside the window, below its drawing.
#[derive(Clone, Debug)]
pub struct Inline {
    /// `yt:<video id>`: the floating player's item.
    pub att: String,
    pub msg: String,
    pub chat: String,
    pub title: String,
    /// The floating player shows it, not its card.
    pub floating: bool,
    /// Paused for being out of sight.
    pub hidden: bool,
}

/// A streamable attachment's stream.
pub enum Streaming {
    Opening,
    Ready(std::sync::Arc<crate::backend::stream::Stream<crate::backend::stream::Web>>),
    /// Its host or index let it down: it downloads instead.
    Failed,
}

/// Streams that keep what they fetched while nothing plays them; older ones keep their head alone.
const OPEN_CLIPS: usize = 4;

impl Streaming {
    pub fn ready(&self) -> Option<&std::sync::Arc<crate::backend::stream::Stream<crate::backend::stream::Web>>> {
        match self {
            Streaming::Ready(s) => Some(s),
            _ => None,
        }
    }
}

#[derive(Default)]
pub struct Media {
    /// Audio attachments and the engine sources behind them.
    pub audio: crate::audio::Audio,
    /// Animations too long to hold, playing from their bytes, by picture key.
    streams: HashMap<String, Stream>,
    /// Each stream's picture as the screen shows it, swapped without a redraw.
    stream_live: HashMap<String, gpui::LiveImage>,
    /// Frames a stream stepped past, for the window to let go of.
    pub stream_retired: Vec<Arc<RenderImage>>,
    pub videos: crate::video::Videos,
    pub models: crate::model3d::stage::Models,
    thumbs: HashMap<String, Option<Arc<RenderImage>>>,
    images: HashMap<String, Slot>,
    /// Spoiler pictures tapped open, by attachment id.
    pub revealed: HashSet<String>,
    /// First frames read for spoiler videos sent without a blur, by attachment id.
    pub first_frames: HashMap<String, vector_core::types::ImageMetadata>,
    /// Downloads running, by attachment id.
    pub transfers: HashMap<String, Transfer>,
    /// Downloads asked for from this client and not answered yet.
    pub started: HashSet<String>,
    /// Attachments a Copy or Save is fetching, and whether each one's progress is open.
    pub fetching: HashMap<String, bool>,
    /// Why a download failed, by attachment id.
    pub failed: HashMap<String, String>,
    /// Attachments fetched on sight, until the file is here.
    pub auto_tries: HashMap<String, AutoTry>,
    /// Downloads stopped part-way with their bytes kept on disk, by attachment id: (bytes, total).
    pub paused: HashMap<String, (u64, Option<u64>)>,
    wants: Vec<Want>,
    /// Being read before anything shows them, by picture key: [`Media::read_ahead`].
    ahead: HashMap<String, (Want, Decoding)>,
    /// Counts `forget_pictures`: a decode begun before the last one lands nothing.
    plays: u32,
    /// Downloads the renderer asks the app to start: (chat id, msg id, attachment id).
    pub auto_queue: Vec<(String, String, String)>,
    /// Attachments that came without a size and asked their server for it, once a session.
    pub sized: HashSet<String>,
    /// Size asks the renderer leaves for the app: (msg id, attachment id).
    pub size_queue: Vec<(String, String)>,
    /// Streamable attachments played from their host, by attachment id.
    pub clips: HashMap<String, Streaming>,
    /// Clips the renderer leaves for the app to open: (chat, msg id, attachment id, play once open).
    pub clip_queue: Vec<(String, String, String, bool)>,
    /// Open streams, oldest first.
    clip_order: std::collections::VecDeque<String>,
    /// The views each picture still loading was drawn without, by `used` key; None where it was
    /// asked for in a window's root or outside a draw.
    askers: HashMap<(u8, String), Vec<Option<EntityId>>>,
    /// Changes to the transfers of each message or attachment, by its id's hash: part of the key
    /// its row is kept under.
    touched: HashMap<u64, u64>,
    linked: HashMap<String, Linked>,
    linked_wants: Vec<String>,
    /// Linked pictures whose stream was let go off screen: still showing its last frame, it
    /// starts again from its bytes on the next sight.
    linked_restart: HashSet<String>,
    /// The boxes in device pixels each linked picture was shown in since the window last changed size.
    boxes: HashMap<String, Vec<Shown>>,
    /// The window's width and scale in use, and since when.
    view: ((u32, u32), Option<web_time::Instant>),
    /// The size each picture under a `used` key is being decoded again at, or was.
    resized: HashMap<(u8, String), ((u32, u32), bool)>,
    /// The link card's own box, for pictures decoded ahead of it.
    card_box: Option<Shown>,
    /// The messages each linked picture shows in, and the pictures done loading (or failed)
    /// since the app last looked: their rows change height, so the timeline measures them again.
    linked_by: HashMap<String, HashSet<String>>,
    pub linked_settled: Vec<String>,
    /// Messages whose link card was asked for, and those asks waiting to go: (chat, message).
    pub meta_asked: HashSet<String>,
    pub meta_queue: Vec<(String, String)>,
    /// Preview cards the detector should read: (message, title, description), once per message and language.
    pub preview_asked: HashSet<String>,
    pub preview_queue: Vec<(String, String, String)>,
    /// What fetches on sight: on, up to a size.
    pub auto_download: AutoDownload,
    /// Nostr cards, by the references messages carry.
    pub embeds: crate::embeds::Cache,
    /// Invite and Nostr cards seen resolving, so only a fresh resolve pops.
    pub settle: crate::kit::Settle,
    /// Emoji packs shared in messages.
    pub packs: crate::packs::Cache,
    /// "Display Web Previews" turned off: no link or Nostr cards.
    pub web_previews_off: bool,
    /// "Display Image Types": a picture's file type in its corner.
    pub image_types: bool,
    /// Custom emoji and pack icons on disk, by URL, and those asked for since the last pump.
    pub custom: HashMap<String, Custom>,
    /// Key, pack icon, and whether its first frame is already held.
    custom_wants: Vec<(String, bool, bool)>,
    /// Emoji showing their first frame while the animation decodes, and those whose decode was
    /// dropped: the next sight asks again.
    animating: HashSet<String>,
    unfinished: HashSet<String>,
    /// Loads queued and not asked for since are no longer on screen.
    custom_cut: Option<web_time::Instant>,
    /// The URLs behind every [`Custom::Missing`].
    missing: HashSet<String>,
    /// Mini App packages' cards by attachment id: None while read, or unreadable.
    pub xdc: HashMap<String, Option<crate::miniapp::Info>>,
    pub xdc_queue: Vec<(String, Source)>,
    /// Mini App instances whose stored document name to read.
    pub xdc_card_queue: Vec<String>,
    /// Mini Apps shared as links, by message and link, and the cache probes waiting to go.
    pub xdc_urls: HashMap<String, crate::attachments::XdcUrl>,
    pub xdc_url_queue: Vec<(String, String)>,
    /// Embedded videos' local copies by URL, the fetches waiting to start, and those to play
    /// once ready.
    pub embed_videos: HashMap<String, crate::embeds::VideoState>,
    pub embed_video_queue: Vec<crate::embeds::Media>,
    pub embed_autoplay: HashSet<String>,
    /// Streamable clips by id: None while resolving, Some(None) when there is no video.
    pub streamable: HashMap<String, Option<Option<crate::embeds::Media>>>,
    pub streamable_queue: Vec<String>,
    /// Link-card videos by provider key: None while resolving, Some(None) when the page has no video.
    pub linkvideos: HashMap<String, Option<Option<std::rc::Rc<crate::backend::linkvideo::Found>>>>,
    pub linkvideo_queue: Vec<crate::backend::linkvideo::Provider>,
    /// The message each embedded clip was last played from, which the floating player returns to.
    pub embed_clip_msgs: HashMap<String, String>,
    /// SoundCloud tracks played this session: the message each was played from, and what
    /// the widget told of it once (None while its art and waveform are on the way).
    pub sc_msgs: HashMap<String, String>,
    pub sc_info: HashMap<String, Option<crate::soundcloud::Info>>,
    /// The link card video playing inside the window: [`crate::miniapp::inline_open`].
    pub inline: Option<Inline>,
    /// First-frame openings for videos with no poster that won't download on their own: None
    /// while fetching or when there is none.
    pub embed_previews: HashMap<String, Option<crate::audio::AudioInputSpec>>,
    pub embed_preview_queue: Vec<crate::embeds::Media>,
    /// Realtime sessions, by topic (or `att:<id>` for an app without one).
    pub xdc_live: HashMap<String, XdcLive>,
    /// When each decoded picture was last drawn, so one off screen for long is let go.
    used: HashMap<(u8, String), web_time::Instant>,
    /// A decode landed since the last sweep.
    pressed: bool,
    /// Attachments whose bytes couldn't be read or decoded, by how often they were asked again.
    retried: HashMap<String, u8>,
    /// When a row last drew an attachment's or a link's picture.
    asked: Option<web_time::Instant>,
}

/// A Mini App session as its card reports it.
#[derive(Clone, Default)]
pub struct XdcLive {
    /// The app's `document`, newest wins; `card_read` once it's been read.
    pub document: Option<String>,
    pub card_read: bool,
    pub active: bool,
    pub peers: Vec<String>,
    /// The latest count reported, which a neighbour update sends without names.
    pub count: usize,
}

/// A custom emoji as a message draws it.
#[derive(Clone)]
pub enum Custom {
    Ready(Arc<RenderImage>),
    Pending,
    /// Not loadable, and why: the shortcode stays as text.
    Missing(String),
}

/// Where an attachment's fetch on sight stands.
#[derive(Clone, Copy, Default)]
pub struct AutoTry {
    /// Asked for by a row and not yet taken by the app.
    queued: bool,
    again: bool,
    /// Cancelled or turned down: only a tap fetches it now.
    stopped: bool,
}

#[derive(Clone, Copy)]
pub struct AutoDownload {
    pub on: bool,
    pub limit: u64,
}

impl Default for AutoDownload {
    fn default() -> Self {
        Self {
            on: true,
            limit: 52_428_800,
        }
    }
}

impl Media {
    /// Queues a fetch on sight: once, and once more if that try ended with no result.
    pub fn want_auto(&mut self, chat: &str, msg: &str, att: &str) -> bool {
        if self.started.contains(att) || self.transfers.contains_key(att) {
            return false;
        }
        match self.auto_tries.get_mut(att) {
            None => {
                self.auto_tries.insert(att.to_string(), AutoTry { queued: true, ..Default::default() });
            }
            Some(t) if !t.queued && !t.again && !t.stopped => {
                t.queued = true;
                t.again = true;
                vector_core::log_net_fail!("attachment {att} of {msg}: the automatic download gave no result, trying once more");
            }
            Some(_) => return false,
        }
        self.auto_queue.push((chat.to_string(), msg.to_string(), att.to_string()));
        true
    }

    /// The app took a queued fetch.
    pub fn auto_taken(&mut self, att: &str) {
        if let Some(t) = self.auto_tries.get_mut(att) {
            t.queued = false;
        }
    }

    pub fn auto_stopped(&mut self, att: &str) {
        if let Some(t) = self.auto_tries.get_mut(att) {
            t.stopped = true;
        }
    }

    /// The file is here: should it be let go of later, it fetches on sight again.
    pub fn auto_arrived(&mut self, att: &str) {
        self.auto_tries.remove(att);
    }

    /// A stream ready to play; past [`OPEN_CLIPS`], the oldest not playing rest.
    pub fn clip_ready(&mut self, id: String, s: std::sync::Arc<crate::backend::stream::Stream<crate::backend::stream::Web>>) {
        self.clip_order.retain(|k| *k != id);
        self.clip_order.push_back(id.clone());
        self.clips.insert(id, Streaming::Ready(s));
        let busy = |k: &str| self.videos.playing() == Some(k) || self.audio.playing() == Some(k);
        let spare = self.clip_order.len().saturating_sub(OPEN_CLIPS);
        for k in self.clip_order.iter().take(spare).filter(|k| !busy(k)) {
            if let Some(Streaming::Ready(s)) = self.clips.get(k) {
                s.rest();
            }
        }
    }

    /// "Resume download · N%" for a download stopped part-way.
    pub fn resume_note(&self, id: &str, size: u64) -> Option<String> {
        self.resume_progress(id, size).map(|p| crate::t::file_resume_note(p).into())
    }

    /// How much of a paused download is held: a percentage, or bytes when the size is unknown.
    pub fn resume_progress(&self, id: &str, size: u64) -> Option<String> {
        let &(done, total) = self.paused.get(id)?;
        let total = total.or((size > 0).then_some(size)).filter(|&t| t > 0);
        Some(match total {
            Some(t) => format!("{}%", (done.saturating_mul(100) / t).min(99)),
            None => format_bytes(done),
        })
    }

    /// A thumbhash's blur at its own ~32 px, for the GPU to stretch: draw it with
    /// `ObjectFit::Fill`. Its tile is edge padded, so the sampler never reads a neighbour.
    pub fn thumb(&mut self, hash: &str) -> Option<Arc<RenderImage>> {
        if hash.is_empty() {
            return None;
        }
        self.used.insert((0, hash.to_string()), web_time::Instant::now());
        self.thumbs
            .entry(hash.to_string())
            .or_insert_with(|| decode_thumbhash(hash).map(Arc::new))
            .clone()
    }

    /// An attachment's picture; the first ask queues its decode at `max` device pixels.
    pub fn image(&mut self, key: &str, source: Source, ext: &str, max: (u32, u32)) -> Slot {
        self.image_as(key, source, ext, max, false)
    }

    /// Pictures cached under `prefix` marked long unused, so the next sweep frees them.
    pub fn let_go(&mut self, prefix: &str) {
        let Some(then) = web_time::Instant::now().checked_sub(std::time::Duration::from_secs(24 * 3600)) else { return };
        for (key, at) in self.used.iter_mut() {
            if key.0 == 1 && key.1.starts_with(prefix) {
                *at = then;
            }
        }
    }

    /// Steps every stream on screen to its due frame; a stream not drawn for [`STREAM_UNSEEN`]
    /// while the window moves is let go. When the next frame is due.
    /// The live picture behind `key`, when it streams.
    pub fn live_of(&self, key: &str) -> Option<gpui::LiveImage> {
        self.stream_live.get(key).cloned()
    }

    /// Streams the presented frame shows count as seen, though nothing redrew them.
    pub fn mark_streams_seen(&mut self, window: &gpui::Window) {
        let now = web_time::Instant::now();
        for (key, s) in self.streams.iter_mut() {
            if self.stream_live.get(key).is_some_and(|l| window.live_shown(l)) {
                s.seen = now;
            }
        }
    }

    pub fn any_streams(&self) -> bool {
        !self.streams.is_empty()
    }

    pub fn tick_streams(&mut self, moving: bool) -> Option<std::time::Duration> {
        let now = web_time::Instant::now();
        let retired = &mut self.stream_retired;
        let mut next: Option<std::time::Duration> = None;
        let lives = &mut self.stream_live;
        let (linked, restart) = (&self.linked, &mut self.linked_restart);
        self.streams.retain(|key, s| {
            if moving && now.saturating_duration_since(s.seen) > STREAM_UNSEEN {
                retired.push(s.current.clone());
                lives.remove(key);
                if linked.contains_key(key) {
                    restart.insert(key.clone());
                }
                return false;
            }
            let before = s.current.clone();
            if let Some(d) = s.tick(now, moving, retired) {
                next = Some(next.map_or(d, |n| n.min(d)));
            }
            if !Arc::ptr_eq(&before, &s.current)
                && let Some(live) = lives.get(key)
            {
                *live.borrow_mut() = s.current.clone();
            }
            true
        });
        next
    }

    /// As `image`, an animation kept to its first frame.
    pub fn still(&mut self, key: &str, source: Source, ext: &str, max: (u32, u32)) -> Slot {
        self.image_as(key, source, ext, max, true)
    }

    fn image_as(&mut self, key: &str, source: Source, ext: &str, max: (u32, u32), still: bool) -> Slot {
        let now = web_time::Instant::now();
        self.asked = Some(now);
        self.used.insert((1, key.to_string()), now);
        let ready = self.shown(key, still);
        if let Some(s) = &ready {
            let again = match s {
                Slot::Ready { image, w, h } => self.resizes((1, key.to_string()), held_size(image), within_max((*w, *h), max)),
                _ => false,
            };
            if !again {
                if matches!(s, Slot::Loading) || self.resized.get(&(1, key.to_string())).is_some_and(|r| r.1) {
                    self.awaited(1, key);
                }
                return s.clone();
            }
        }
        let want = self.wanted(key, source, ext, max, still);
        if ready.is_none()
            && let Some((w, rx)) = self.ahead.get_mut(key)
            && w.same(&want)
            && let Ok(Some(decoded)) = rx.try_recv()
        {
            self.ahead.remove(key);
            land(self, want.key.clone(), want.plays, decoded);
            if let Some(s) = self.shown(key, still) {
                return s;
            }
        }
        self.awaited(1, key);
        if ready.is_none() {
            self.images.insert(key.to_string(), Slot::Loading);
        }
        self.wants.push(want);
        ready.unwrap_or(Slot::Loading)
    }

    /// What there is to show of a picture, a stream counting as seen.
    fn shown(&mut self, key: &str, still: bool) -> Option<Slot> {
        if !still && let Some(s) = self.streams.get_mut(key) {
            s.seen = web_time::Instant::now();
            return Some(Slot::Ready { image: s.current.clone(), w: s.w, h: s.h });
        }
        self.images.get(key).cloned()
    }

    fn wanted(&self, key: &str, source: Source, ext: &str, max: (u32, u32), still: bool) -> Want {
        let (hash, path) = match source {
            Source::Held(h) => (Some(h), None),
            Source::File(p) => (None, Some(p)),
        };
        Want {
            key: key.to_string(),
            hash,
            path,
            ext: ext.to_ascii_lowercase(),
            max,
            still: still || !crate::motion::gifs(),
            plays: self.plays,
        }
    }

    /// Reads and decodes a picture nothing shows yet, for the ask that [`Self::image`] is about
    /// to get. Kept until [`Self::drop_ahead`].
    pub fn read_ahead(&mut self, key: &str, source: Source, ext: &str, max: (u32, u32), live: bool) {
        if self.images.contains_key(key) || self.streams.contains_key(key) || self.ahead.contains_key(key) {
            return;
        }
        let want = self.wanted(key, source, ext, max, false);
        let rx = read_now(&want, live);
        self.ahead.insert(key.to_string(), (want, rx));
    }

    pub fn drop_ahead(&mut self) {
        self.ahead.clear();
    }
}

impl Media {
    /// A linked picture shown in message `msg`; its row is measured again once it loads.
    pub fn linked_in(&mut self, url: &str, msg: &str, shown: Shown) -> Linked {
        let l = self.linked(url, shown);
        if matches!(l, Linked::Loading(_)) {
            self.linked_by.entry(url.to_string()).or_default().insert(msg.to_string());
        }
        l
    }

    /// The window's width in device pixels and its scale, on every render: a change has pictures
    /// asked for at their new size.
    pub fn set_view(&mut self, width: u32, scale: f32) {
        let view = (width, scale.to_bits());
        if self.view.0 != view {
            self.view = (view, Some(web_time::Instant::now()));
            self.boxes.clear();
        }
    }

    /// Whether the picture under `key`, held at `held`, is to be decoded again at `target`: once
    /// the window has kept its size a moment, and once for each size.
    fn resizes(&mut self, key: (u8, String), held: (u32, u32), target: (u32, u32)) -> bool {
        let near = |a: u32, b: u32| a.abs_diff(b) <= 1;
        if near(held.0, target.0) && near(held.1, target.1) {
            return false;
        }
        if self.resized.get(&key).is_some_and(|(to, busy)| *busy || *to == target) {
            return false;
        }
        let after = if target > held { GROWS_AFTER } else { SHRINKS_AFTER };
        if let Some(left) = self.view.1.and_then(|at| after.checked_sub(at.elapsed())).filter(|l| !l.is_zero()) {
            gpui::keyed_for(left);
            return false;
        }
        self.resized.insert(key, (target, true));
        true
    }

    /// A decode for `key` ended: whether it was one at another size.
    fn resize_ended(&mut self, key: &(u8, String)) -> bool {
        self.resized.get_mut(key).is_some_and(|(_, busy)| std::mem::replace(busy, false))
    }

    /// A decode for `key` was let go unread: whether it was one at another size, asked for again
    /// on the next sight.
    fn resize_dropped(&mut self, key: &(u8, String)) -> bool {
        self.resized.remove(key).is_some_and(|(_, busy)| busy)
    }

    /// Where the newest link card drew its picture, and its icon's box, in device pixels.
    pub fn card_boxes(&self) -> Vec<Shown> {
        vec![self.card_box.unwrap_or(Shown::across(crate::linkcard::MAX_W, crate::linkcard::PICTURE_H)).in_pixels(), FAVICON.in_pixels()]
    }

    /// The link pictures ready to draw, by URL.
    pub fn linked_ready(&self) -> HashSet<String> {
        self.linked.iter().filter(|(_, l)| matches!(l, Linked::Ready { .. })).map(|(u, _)| u.clone()).collect()
    }

    /// Pictures decoded ahead of the rows that show them.
    pub fn take_linked(&mut self, pics: Vec<(String, Option<Picture>)>) {
        let now = web_time::Instant::now();
        for (url, pic) in pics {
            self.used.insert((2, url.clone()), now);
            self.land_linked(url, pic);
        }
    }

    /// A linked picture decoded: held whole, or streamed when its frames outgrow the budget.
    fn land_linked(&mut self, url: String, decoded: Option<Picture>) {
        self.linked_restart.remove(&url);
        let slot = match decoded {
            Some(Picture::Held(image, w, h)) => Linked::Ready { image: Arc::new(image), w, h },
            Some(Picture::Stream(s)) => {
                let slot = Linked::Ready { image: s.current.clone(), w: s.w, h: s.h };
                self.stream_live.insert(url.clone(), Rc::new(std::cell::RefCell::new(s.current.clone())));
                if let Some(old) = self.streams.insert(url.clone(), s) {
                    self.stream_retired.push(old.current.clone());
                }
                slot
            }
            None => Linked::Failed,
        };
        self.linked.insert(url, slot);
    }

    /// The messages waiting on pictures that have settled since the last ask.
    pub fn take_settled_rows(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        for url in std::mem::take(&mut self.linked_settled) {
            out.extend(self.linked_by.remove(&url).into_iter().flatten());
        }
        out
    }

    /// A link card's picture, whose box the ones decoded ahead go by.
    pub fn linked_card(&mut self, url: &str, msg: &str, shown: Shown) -> Linked {
        self.card_box = Some(shown);
        self.linked_in(url, msg, shown)
    }

    /// A linked picture shown in `shown`; the first ask fetches it.
    pub fn linked(&mut self, url: &str, shown: Shown) -> Linked {
        let now = web_time::Instant::now();
        self.asked = Some(now);
        self.used.insert((2, url.to_string()), now);
        if let Some(s) = self.streams.get_mut(url) {
            s.seen = now;
        }
        let shown = shown.in_pixels();
        let boxes = self.boxes.entry(url.to_string()).or_default();
        if !boxes.contains(&shown) {
            boxes.push(shown);
        }
        if let Some(l) = self.linked.get(url) {
            let l = l.clone();
            let mut restarts = self.linked_restart.remove(url);
            if let Linked::Ready { image, w, h } = &l
                && let Some(target) = self.boxes.get(url).and_then(|b| most_shown(b, (*w, *h)))
            {
                restarts |= self.resizes((2, url.to_string()), held_size(image), target);
            }
            if restarts {
                self.linked_wants.push(url.to_string());
            }
            let restarting = |m: &Self| !m.askers.is_empty() && m.askers.contains_key(&(2, url.to_string()));
            if restarts || matches!(l, Linked::Loading(_)) || restarting(self) {
                self.awaited(2, url);
            }
            return l;
        }
        self.awaited(2, url);
        self.linked.insert(url.to_string(), Linked::Loading(None));
        self.linked_wants.push(url.to_string());
        Linked::Loading(None)
    }

    /// Each decoded cache: entries, decoded bytes, frames, and the largest entry's bytes.
    pub fn dev_caches(&self) -> serde_json::Value {
        fn tally<'a>(images: impl Iterator<Item = &'a Arc<RenderImage>>) -> serde_json::Value {
            let (mut n, mut bytes, mut frames, mut largest) = (0usize, 0usize, 0usize, 0usize);
            for image in images {
                let b = image_bytes(image);
                n += 1;
                bytes += b;
                frames += image.frame_count();
                largest = largest.max(b);
            }
            serde_json::json!({ "entries": n, "mb": bytes as f64 / 1048576., "frames": frames, "largest_mb": largest as f64 / 1048576. })
        }
        serde_json::json!({
            "thumbs": tally(self.thumbs.values().flatten()),
            "images": tally(self.images.values().filter_map(|s| match s { Slot::Ready { image, .. } => Some(image), _ => None })),
            "linked": tally(self.linked.values().filter_map(|l| match l { Linked::Ready { image, .. } => Some(image), _ => None })),
            "custom": tally(self.custom.values().filter_map(|c| match c { Custom::Ready(image) => Some(image), _ => None })),
            "video_clips": self.videos.dev_clips(),
            // The frame on screen; each stream holds up to AHEAD more in its ring.
            "streams": tally(self.streams.values().map(|s| &s.current)),
        })
    }

    /// Decoded pictures and resting clips off screen past their idle time, taken out of the
    /// caches for their atlas textures to be dropped; one drawn again later is decoded again.
    /// The larger an entry, the shorter its idle time. Past `tradeoffs::decoded_budget` the costliest go
    /// too, cost being bytes doubled every [`HALF_LIFE`] off screen: a big picture scrolled past
    /// goes before a small one, and a recent one before an old one only when far larger.
    /// Nothing `shown` (in the frame on screen) or asked for within [`GRACE`] goes.
    pub fn sweep(&mut self, idle: std::time::Duration, shown: impl Fn(&RenderImage) -> bool) -> Vec<Arc<RenderImage>> {
        enum Held {
            Pic((u8, String)),
            Clip(String),
        }
        self.pressed = false;
        let now = web_time::Instant::now();
        let mut held = self.decoded_bytes() + self.videos.held();
        let mut stale: Vec<(Held, f64, usize)> = Vec::new();
        for (key, at) in &self.used {
            let age = now.saturating_duration_since(*at);
            if age > GRACE {
                let bytes = self.peek(key).map_or(0, |i| image_bytes(i));
                stale.push((Held::Pic(key.clone()), age.as_secs_f64(), bytes));
            }
        }
        for (att, at, bytes) in self.videos.at_rest() {
            let age = now.saturating_duration_since(at);
            if age > GRACE {
                stale.push((Held::Clip(att), age.as_secs_f64(), bytes));
            }
        }
        let cost = |(_, age, bytes): &(Held, f64, usize)| *bytes as f64 * (age / HALF_LIFE).exp2();
        stale.sort_unstable_by(|a, b| cost(b).total_cmp(&cost(a)));
        let mut out = Vec::new();
        self.stream_retired.retain(|i| {
            let on = shown(i);
            if !on {
                out.push(i.clone());
            }
            on
        });
        for (held_by, age, bytes) in stale {
            if age <= idle_for(bytes, idle).as_secs_f64() && held <= crate::tradeoffs::decoded_budget() {
                continue;
            }
            match held_by {
                Held::Pic(key) => {
                    if self.peek(&key).is_some_and(|i| shown(i)) {
                        continue;
                    }
                    let Some(image) = self.take(&key) else { continue };
                    self.used.remove(&key);
                    if let Some(image) = image {
                        held = held.saturating_sub(bytes);
                        out.push(image);
                    }
                }
                Held::Clip(att) => {
                    if self.videos.clip(&att).and_then(|c| c.picture()).is_some_and(|i| shown(&i)) {
                        continue;
                    }
                    self.videos.shed(&att);
                    held = held.saturating_sub(bytes);
                }
            }
        }
        out
    }

    /// Every held picture and playing stream let go, to decode again as the autoplay settings
    /// now say: a still held while autoplay was off must not outlive switching it on. The
    /// pictures are returned for the window to drop.
    pub fn forget_pictures(&mut self) -> Vec<Arc<RenderImage>> {
        self.plays = self.plays.wrapping_add(1);
        let mut out = Vec::new();
        self.images.retain(|_, s| match s {
            Slot::Ready { image, .. } => {
                out.push(image.clone());
                false
            }
            _ => true,
        });
        self.linked.retain(|_, l| match l {
            Linked::Ready { image, .. } => {
                out.push(image.clone());
                false
            }
            _ => true,
        });
        self.custom.retain(|_, c| match c {
            Custom::Ready(image) => {
                out.push(image.clone());
                false
            }
            _ => true,
        });
        out.extend(self.streams.drain().map(|(_, s)| s.current));
        self.animating.clear();
        self.unfinished.clear();
        out.append(&mut self.stream_retired);
        self.stream_live.clear();
        self.linked_restart.clear();
        self.resized.clear();
        self.used.retain(|k, _| k.0 == 0);
        out
    }

    /// What failed to load is asked for again at its next sight.
    pub fn forget_failures(&mut self) {
        self.custom.retain(|_, c| !matches!(c, Custom::Missing(_)));
        self.missing.clear();
        self.images.retain(|_, s| !matches!(s, Slot::Failed));
        self.linked.retain(|_, l| !matches!(l, Linked::Failed));
        self.retried.clear();
    }

    /// A decode landed and the held bytes may be past the budget: the next frame sweeps.
    pub fn pressed(&mut self) -> bool {
        let landed = std::mem::take(&mut self.pressed) | self.videos.take_landed();
        landed && self.decoded_bytes() + self.videos.held() > crate::tradeoffs::decoded_budget()
    }

    /// The transfer of this message or attachment changed: its row is another drawing.
    pub fn touch(&mut self, id: &str) {
        let n = self.touched.entry(id_hash(id)).or_default();
        *n = n.wrapping_add(1);
    }

    /// [`Self::touch`]es of a message and what it carries, as one number: 0 for none.
    pub fn touches(&self, m: &vector_core::Message) -> u64 {
        if self.touched.is_empty() {
            return 0;
        }
        std::iter::once(&m.id).chain(m.attachments.iter().map(|a| &a.id)).fold(0, |sum, id| {
            let id = id_hash(id);
            // Spread over the key's high bits, clear of its hover flags.
            sum ^ self.touched.get(&id).map_or(0, |n| (n.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ id) << 2)
        })
    }

    /// What is being drawn shows without this picture: its row draws afresh until it lands, and
    /// its view is told then.
    fn awaited(&mut self, kind: u8, key: &str) {
        gpui::keyed_volatile();
        let view = gpui::drawing_view();
        let views = self.askers.entry((kind, key.to_string())).or_default();
        if !views.contains(&view) {
            views.push(view);
        }
    }

    /// Whether rows have drawn since without `key`: scrolled past, its decode waits for the next
    /// sight. Time alone can't tell, a pane at rest drawing nothing.
    fn stale(&self, key: &(u8, String)) -> bool {
        self.used.get(key).is_none_or(|at| self.asked.is_some_and(|last| last.saturating_duration_since(*at) > STALE))
    }

    /// The cached picture under a `used` key, left in place.
    fn peek(&self, key: &(u8, String)) -> Option<&Arc<RenderImage>> {
        match key.0 {
            0 => self.thumbs.get(&key.1)?.as_ref(),
            1 => match self.images.get(&key.1)? {
                Slot::Ready { image, .. } => Some(image),
                _ => None,
            },
            2 => match self.linked.get(&key.1)? {
                Linked::Ready { image, .. } => Some(image),
                _ => None,
            },
            _ => match self.custom.get(&key.1)? {
                Custom::Ready(image) => Some(image),
                _ => None,
            },
        }
    }

    pub(crate) fn decoded_bytes(&self) -> usize {
        let thumbs = self.thumbs.values().flatten();
        let images = self.images.values().filter_map(|s| match s {
            Slot::Ready { image, .. } => Some(image),
            _ => None,
        });
        let linked = self.linked.values().filter_map(|l| match l {
            Linked::Ready { image, .. } => Some(image),
            _ => None,
        });
        let custom = self.custom.values().filter_map(|c| match c {
            Custom::Ready(image) => Some(image),
            _ => None,
        });
        thumbs.chain(images).chain(linked).chain(custom).map(|i| image_bytes(i)).sum()
    }

    /// The cached picture under a `used` key, removed; `None` while it is still loading.
    fn take(&mut self, key: &(u8, String)) -> Option<Option<Arc<RenderImage>>> {
        self.resized.remove(key);
        Some(match key.0 {
            0 => self.thumbs.remove(&key.1).flatten(),
            1 => match self.images.get(&key.1)? {
                Slot::Ready { .. } => match self.images.remove(&key.1) {
                    Some(Slot::Ready { image, .. }) => Some(image),
                    _ => None,
                },
                _ => return None,
            },
            2 => match self.linked.get(&key.1)? {
                Linked::Ready { .. } => match self.linked.remove(&key.1) {
                    Some(Linked::Ready { image, .. }) => Some(image),
                    _ => None,
                },
                _ => return None,
            },
            _ => match self.custom.get(&key.1)? {
                Custom::Ready(_) => match self.custom.remove(&key.1) {
                    Some(Custom::Ready(image)) => Some(image),
                    _ => None,
                },
                _ => return None,
            },
        })
    }

    /// A custom emoji (`icon`: a pack's logo); the first ask fetches it.
    pub fn custom(&mut self, url: &str, icon: bool) -> Custom {
        self.used.insert((3, url.to_string()), web_time::Instant::now());
        if let Some(c) = self.custom.get(url) {
            let c = c.clone();
            if self.unfinished.remove(url) {
                self.animating.insert(url.to_string());
                self.custom_wants.push((url.to_string(), icon, true));
            }
            if matches!(c, Custom::Pending) || self.animating.contains(url) {
                self.awaited(3, url);
            }
            return c;
        }
        self.unfinished.remove(url);
        self.awaited(3, url);
        self.custom.insert(url.to_string(), Custom::Pending);
        self.custom_wants.push((url.to_string(), icon, false));
        Custom::Pending
    }

    /// Asks no pump has started.
    #[cfg(test)]
    pub(crate) fn loads_waiting(&self) -> usize {
        self.custom_wants.len()
    }

    /// The loads still queued for what is no longer asked for are dropped when their turn comes.
    pub fn cut_custom(&mut self) {
        self.custom_cut = Some(web_time::Instant::now());
    }

    fn custom_stale(&self, key: &str) -> bool {
        self.custom_cut.is_some_and(|cut| self.used.get(&(3, key.to_string())).is_none_or(|at| *at < cut))
    }

    /// A queued load that won't run: the next sight asks again.
    fn drop_custom(&mut self, key: &str, posted: bool) {
        if posted {
            if self.animating.remove(key) {
                self.unfinished.insert(key.to_string());
            }
        } else if matches!(self.custom.get(key), Some(Custom::Pending)) {
            self.custom.remove(key);
        }
    }

    /// `state` for `key`; `more` when it is a first frame with the animation still to come.
    fn land_custom(&mut self, key: &str, plays: u32, state: Custom, more: bool) {
        self.animating.remove(key);
        self.pressed = true;
        if plays != self.plays {
            self.custom.remove(key);
            return;
        }
        if let Custom::Missing(_) = state {
            // A first frame that drew stays where the animation then fails.
            if matches!(self.custom.get(key), Some(Custom::Ready(_))) {
                return;
            }
            self.missing.insert(custom_url(key).to_string());
        }
        if more {
            self.animating.insert(key.to_string());
        }
        if let Some(Custom::Ready(old)) = self.custom.insert(key.to_string(), state) {
            self.stream_retired.push(old);
        }
    }

    /// A custom emoji drawn at text size (a line, a reaction, a picker cell): decoded to
    /// [`EMOJI_SMALL`], a sixteenth of the pixels, unless the full size is already held.
    pub fn custom_small(&mut self, url: &str) -> Custom {
        if matches!(self.custom.get(url), Some(Custom::Ready(_))) {
            return self.custom(url, false);
        }
        self.custom(&format!("{url}{SMALL}"), false) // i18n-exempt: cache key
    }

    /// A custom emoji drawn in a box of `pt` points, decoded to the box's whole device pixels so
    /// each frame pixel lands on one window pixel: sharper than a larger decode scaled down per
    /// frame, a fraction of its bytes, and a compositor layer can show it as it is. One decode
    /// per size shown. Before the window first draws, [`Media::custom_small`].
    pub fn custom_text(&mut self, url: &str, pt: f32) -> Custom {
        match device_box(pt, SCALE.get()) {
            Some(n) => self.custom(&format!("{url}{PX}{n}"), false), // i18n-exempt: cache key
            None => self.custom_small(url),
        }
    }

    /// A pack's logo covering a square of `pt` points.
    pub fn custom_icon(&mut self, url: &str, pt: f32) -> Custom {
        match device_box(pt, SCALE.get()) {
            Some(n) => self.custom(&format!("{url}{PX}{n}"), true), // i18n-exempt: cache key
            None => self.custom(url, true),
        }
    }

    /// A custom emoji drawn large, in a box of `pt` points: the full-size decode when held, else
    /// one at the box's own pixels.
    pub fn custom_big(&mut self, url: &str, pt: f32) -> Custom {
        if matches!(self.custom.get(url), Some(Custom::Ready(_))) {
            return self.custom(url, false);
        }
        self.custom_text(url, pt)
    }

    /// Whether a custom emoji failed to load, at any size.
    pub fn custom_missing(&self, url: &str) -> bool {
        self.missing.contains(url)
    }

    /// A picture fetched again: whatever its key failed to load before is forgotten.
    pub fn refetched(&mut self, key: &str) {
        if matches!(self.images.get(key), Some(Slot::Failed)) {
            self.images.remove(key);
        }
        self.retried.remove(key);
    }

    pub fn linked_progress(&mut self, url: &str, pct: f32) {
        if let Some(Linked::Loading(p)) = self.linked.get_mut(url) {
            *p = Some(pct);
        }
    }
}

/// How often a picture that failed to load is asked for again in a session.
const RETRIES: u8 = 2;

/// Pictures read and decoded at once: a fast scroll queues the rest, and those it has passed
/// by the time their turn comes are dropped unread.
const DECODE_SLOTS: usize = 4;

fn decode_slots() -> Arc<tokio::sync::Semaphore> {
    thread_local!(static SLOTS: Arc<tokio::sync::Semaphore> = Arc::new(tokio::sync::Semaphore::new(DECODE_SLOTS)));
    SLOTS.with(|s| s.clone())
}

/// An emoji of more frames than this shows its first while the rest decode.
const POSTER_OVER: usize = 8;

/// Custom emoji decoded at once, leaving a core for drawing.
fn emoji_slots() -> Arc<tokio::sync::Semaphore> {
    thread_local!(static SLOTS: Arc<tokio::sync::Semaphore> = Arc::new(tokio::sync::Semaphore::new(
        std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(1).clamp(2, 8),
    )));
    SLOTS.with(|s| s.clone())
}

/// The URL in a custom emoji's cache key.
fn custom_url(key: &str) -> &str {
    key.strip_suffix(SMALL).or_else(|| sized_key(key).map(|(src, _)| src)).unwrap_or(key)
}

fn decode_custom(b: &Arc<Vec<u8>>, ext: &str, max: u32, exact: bool, icon: bool, still: bool) -> Option<(RenderImage, u32, u32)> {
    let max = if exact && icon { covering(b, max) } else { max };
    if exact { decode_exact_as(b, ext, max, still) } else { decode_as(b, ext, (max, max), still) }
}

/// Start the decodes the last render asked for; the app repaints as each lands.
fn land(m: &mut Media, key: String, plays: u32, decoded: Option<Picture>) {
    // A picture that couldn't be decoded at its new size stays as it is.
    if m.resize_ended(&(1, key.clone())) && decoded.is_none() {
        return;
    }
    // Decoded as the autoplay settings were: the next sight asks again.
    if plays != m.plays {
        if matches!(m.images.get(&key), Some(Slot::Loading)) {
            m.images.remove(&key);
        }
        return;
    }
    match decoded {
        Some(Picture::Held(image, iw, ih)) => {
            m.images.insert(key, Slot::Ready { image: Arc::new(image), w: iw, h: ih });
            m.pressed = true;
        }
        Some(Picture::Stream(stream)) => {
            m.images.remove(&key);
            m.stream_live.insert(key.clone(), Rc::new(std::cell::RefCell::new(stream.current.clone())));
            if let Some(old) = m.streams.insert(key, stream) {
                m.stream_retired.push(old.current.clone());
            }
            m.pressed = true;
        }
        // A held copy let go meanwhile: the next sight asks again, a couple of times.
        None if m.retried.get(&key).copied().unwrap_or(0) < RETRIES => {
            *m.retried.entry(key.clone()).or_default() += 1;
            m.images.remove(&key);
        }
        None => {
            m.images.insert(key, Slot::Failed);
        }
    }
}

/// `w` read and decoded off this thread.
fn read_now(w: &Want, live: bool) -> Decoding {
    let (ext, max, still) = (w.ext.clone(), w.max, w.still);
    if live {
        let (hash, path) = (w.hash, w.path.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default());
        return crate::backend::run(async move {
            let b = crate::backend::attachments::bytes(hash, path).await?;
            vector_core::rt::spawn_blocking(move || decode_or_stream(Arc::new(b), &ext, max, still, max)).await.ok()?
        });
    }
    let (tx, rx) = futures::channel::oneshot::channel();
    let path = w.path.clone();
    // spawn-detached: reads and decodes a fixture file; owns no account state.
    crate::thread::spawn(move || {
        let _ = tx.send(path.and_then(|p| crate::pic::read(p).ok()).and_then(|b| decode_or_stream(Arc::new(b), &ext, max, still, max)));
    });
    rx
}

fn id_hash(id: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

/// A picture landed or was let go: redraws the rows that showed without it, or all of `app`
/// where something else asked.
fn told<V: 'static>(media: &std::cell::RefCell<Media>, key: &(u8, String), app: &WeakEntity<V>, cx: &mut App) {
    let views = media.borrow_mut().askers.remove(key).unwrap_or_default();
    if views.is_empty() || views.contains(&None) {
        app.update(cx, |_, cx| cx.notify()).ok();
    }
    for view in views.into_iter().flatten() {
        cx.notify_motion(view);
    }
}

pub fn pump<V: 'static>(
    media: &std::rc::Rc<std::cell::RefCell<Media>>,
    app: WeakEntity<V>,
    live: bool,
    cx: &mut App,
) {
    let mut wants = std::mem::take(&mut media.borrow_mut().wants);
    // A held frame shows the pictures it asked for: read and decoded at once, waited on together.
    if cx.frame_hold_deadline().is_some() {
        for w in wants.drain(..) {
            let ahead = media.borrow_mut().ahead.remove(&w.key).filter(|(a, _)| a.same(&w));
            let mut rx = ahead.map_or_else(|| read_now(&w, live), |(_, rx)| rx);
            let (media, app) = (media.clone(), app.clone());
            cx.wait_in_hold(move |cx, deadline| {
                if let Some(decoded) = crate::kit::recv_until(&mut rx, deadline) {
                    land(&mut media.borrow_mut(), w.key.clone(), w.plays, decoded);
                    told(&media, &(1, w.key), &app, cx);
                    return true;
                }
                cx.spawn(async move |cx| {
                    let decoded = rx.await.ok().flatten();
                    land(&mut media.borrow_mut(), w.key.clone(), w.plays, decoded);
                    cx.update(|cx| told(&media, &(1, w.key), &app, cx));
                })
                .detach();
                false
            });
        }
    }
    for w in wants {
        let media = media.clone();
        let app = app.clone();
        cx.spawn(async move |cx| {
            let _slot = decode_slots().acquire_owned().await;
            // Scrolled past while it queued: nothing read, the next sight asks again.
            if media.borrow().stale(&(1, w.key.clone())) {
                if !media.borrow_mut().resize_dropped(&(1, w.key.clone())) {
                    media.borrow_mut().images.remove(&w.key);
                }
                cx.update(|cx| told(&media, &(1, w.key), &app, cx));
                return;
            }
            let bytes = if live {
                let path = w
                    .path
                    .as_ref()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                crate::backend::run(crate::backend::attachments::bytes(w.hash, path))
                    .await
                    .ok()
                    .flatten()
            } else {
                let path = w.path.clone();
                cx.background_executor()
                    .spawn(async move { path.and_then(|p| crate::pic::read(p).ok()) })
                    .await
            };
            // Scrolled past while its bytes were read: the next sight asks again.
            if media.borrow().stale(&(1, w.key.clone())) {
                if !media.borrow_mut().resize_dropped(&(1, w.key.clone())) {
                    media.borrow_mut().images.remove(&w.key);
                }
                cx.update(|cx| told(&media, &(1, w.key), &app, cx));
                return;
            }
            let (ext, max, still) = (w.ext.clone(), w.max, w.still);
            let decoded = match bytes {
                Some(b) => {
                    cx.background_executor()
                        .spawn(async move { decode_or_stream(Arc::new(b), &ext, max, still, max) })
                        .await
                }
                None => None,
            };
            land(&mut media.borrow_mut(), w.key.clone(), w.plays, decoded);
            cx.update(|cx| told(&media, &(1, w.key), &app, cx));
        })
        .detach();
    }
    let custom = std::mem::take(&mut media.borrow_mut().custom_wants);
    for (url, icon, posted) in custom {
        let media = media.clone();
        let app = app.clone();
        let (src, max, exact) = match (url.strip_suffix(SMALL), sized_key(&url)) {
            (Some(src), _) => (src.to_string(), EMOJI_SMALL, false),
            (None, Some((src, n))) => (src.to_string(), n, true),
            (None, None) => (url.clone(), EMOJI_MAX, false),
        };
        let rx =
            live.then(|| crate::backend::run(crate::backend::images::emoji(src.clone(), icon)));
        let plays = media.borrow().plays;
        let queued = web_time::Instant::now();
        cx.spawn(async move |cx| {
            let res = match rx {
                Some(rx) => rx.await.unwrap_or_else(|_| Err(crate::t::emoji_why_cancelled().into())),
                None if std::path::Path::new(&src).is_file() => Ok(src.clone()),
                None => Err(crate::t::emoji_why_not_found().into()),
            };
            let turn = emoji_slots().acquire_owned().await;
            // Typed or scrolled past while it queued: nothing read.
            if media.borrow().custom_stale(&url) {
                media.borrow_mut().drop_custom(&url, posted);
                cx.update(|cx| told(&media, &(3, url), &app, cx));
                return;
            }
            let read = match res {
                Ok(path) => cx
                    .background_executor()
                    .spawn(async move {
                        let b = Arc::new(crate::pic::load(&path).await.map_err(|e| e.to_string())?);
                        let ext = std::path::Path::new(&path).extension().and_then(|e| e.to_str()).unwrap_or("png").to_ascii_lowercase();
                        let still = !crate::motion::emoji();
                        let long = !posted && !still && streamable(&b).is_some_and(|(_, _, n)| n > POSTER_OVER);
                        let first = (!posted).then(|| decode_custom(&b, &ext, max, exact, icon, still || long));
                        Ok::<_, String>((b, ext, first, long))
                    })
                    .await,
                Err(e) => Err(e),
            };
            let state = |d: Option<(RenderImage, u32, u32)>| match d {
                Some((image, ..)) => Custom::Ready(Arc::new(image)),
                None => Custom::Missing(crate::t::emoji_why_invalid().to_string()),
            };
            let finish = |state: Custom, more: bool, cx: &mut gpui::AsyncApp| {
                media.borrow_mut().land_custom(&url, plays, state, more);
                cx.update(|cx| told(&media, &(3, url.clone()), &app, cx));
            };
            let (b, ext) = match read {
                Ok((b, ext, first, long)) => {
                    if let Some(first) = first {
                        let more = long && first.is_some() && plays == media.borrow().plays;
                        finish(state(first), more, cx);
                        if !more {
                            return;
                        }
                    }
                    (b, ext)
                }
                Err(e) => return finish(Custom::Missing(e), false, cx),
            };
            // The animations wait behind every first frame asked for meanwhile.
            let turn = if posted {
                turn
            } else {
                drop(turn);
                emoji_slots().acquire_owned().await
            };
            if media.borrow().custom_stale(&url) {
                media.borrow_mut().drop_custom(&url, true);
                // The row shows the first frame and won't ask again unless it draws.
                cx.update(|cx| told(&media, &(3, url), &app, cx));
                return;
            }
            let decoded = cx
                .background_executor()
                .spawn(async move { decode_custom(&b, &ext, max, exact, icon, false) })
                .await;
            drop(turn);
            finish(state(decoded), false, cx);
        })
        .detach();
    }
    let linked = std::mem::take(&mut media.borrow_mut().linked_wants);
    for url in linked {
        let media = media.clone();
        let app = app.clone();
        // A fixture's pictures are files beside it.
        let local = (!live && !url.starts_with("https://")).then(|| std::path::PathBuf::from(&url));
        let rx = local
            .is_none()
            .then(|| crate::backend::run(crate::backend::inline::image(url.clone())));
        let plays = media.borrow().plays;
        cx.spawn(async move |cx| {
            let bytes = match (rx, local) {
                (Some(rx), _) => rx.await.ok().flatten(),
                (None, Some(path)) => {
                    cx.background_executor()
                        .spawn(async move { crate::pic::read(path).ok() })
                        .await
                }
                _ => None,
            };
            let _slot = decode_slots().acquire_owned().await;
            let boxes = media.borrow().boxes.get(&url).cloned().unwrap_or_default();
            if bytes.is_some() && media.borrow().stale(&(2, url.clone())) {
                if !media.borrow_mut().resize_dropped(&(2, url.clone())) {
                    media.borrow_mut().linked.remove(&url);
                }
                cx.update(|cx| told(&media, &(2, url), &app, cx));
                return;
            }
            let decoded = match bytes {
                Some(b) => {
                    let ext = crate::backend::inline::sniff(&b).unwrap_or("png");
                    let clip = ext == "mp4";
                    let shown = boxes.clone();
                    let pic = cx
                        .background_executor()
                        .spawn(async move { decode_linked(b, ext, &shown) })
                        .await;
                    // A clip that won't play gives way to the GIF it came from.
                    if pic.is_none() && clip {
                        let gif = crate::backend::run(crate::backend::inline::original(url.clone())).await.ok().flatten();
                        match gif {
                            Some(g) => cx.background_executor().spawn(async move { decode_linked(g, "gif", &boxes) }).await,
                            None => None,
                        }
                    } else {
                        pic
                    }
                }
                None => None,
            };
            {
                let mut m = media.borrow_mut();
                // Decoded ahead meanwhile: that copy may already be on the GPU. A stream let go
                // off screen kept its last frame there for its new stream to replace.
                let ready = matches!(m.linked.get(&url), Some(Linked::Ready { .. }));
                let resized = m.resize_ended(&(2, url.clone()));
                let restarts = match &decoded {
                    Some(Picture::Stream(_)) => resized || !m.streams.contains_key(&url),
                    Some(Picture::Held(..)) => resized,
                    None => false,
                };
                if plays != m.plays {
                    if matches!(m.linked.get(&url), Some(Linked::Loading(_))) {
                        m.linked.remove(&url);
                    }
                } else if !ready || restarts {
                    m.land_linked(url.clone(), decoded);
                }
                m.linked_settled.push(url.clone());
                m.pressed = true;
            }
            cx.update(|cx| told(&media, &(2, url), &app, cx));
        })
        .detach();
    }
}

/// The link card pictures and icons of the newest `messages` (newest first) that this device already
/// holds and `ready` lacks, decoded: a page lands with them drawn instead of reflowing a frame on.
pub async fn held_linked(messages: &[vector_core::types::Message], ready: &HashSet<String>, boxes: Vec<Shown>) -> Vec<(String, Option<Picture>)> {
    const NEWEST: usize = 30;
    const MOST: usize = 8;
    let mut urls: Vec<(String, Shown)> = Vec::new();
    'scan: for m in messages.iter().take(NEWEST) {
        let Some(meta) = m.preview_metadata.as_ref() else { continue };
        for (url, shown) in [&meta.og_image, &meta.favicon].into_iter().zip(&boxes) {
            let Some(url) = url else { continue };
            if !ready.contains(url) && !urls.iter().any(|(u, _)| u == url) {
                urls.push((url.clone(), *shown));
            }
            if urls.len() == MOST {
                break 'scan;
            }
        }
    }
    let jobs = urls.into_iter().map(|(url, shown)| async move {
        let bytes = crate::backend::inline::held_image(&url).await?;
        let ext = crate::backend::inline::sniff(&bytes).unwrap_or("png");
        let pic = vector_core::rt::spawn_blocking(move || decode_linked(bytes, ext, &[shown])).await.ok()??;
        Some((url, Some(pic)))
    });
    futures::future::join_all(jobs).await.into_iter().flatten().collect()
}

/// A link card's icon: 15 points tall.
pub const FAVICON: Shown = Shown { w: 120., h: 15., fill: false };

/// A linked picture at the most any of `boxes` (in device pixels) shows of it: an animation too long to hold whole
/// streams, every frame at its own delay, rather than held with frames dropped to fit.
fn decode_linked(bytes: Vec<u8>, ext: &str, boxes: &[Shown]) -> Option<Picture> {
    let bytes = Arc::new(bytes);
    let max = own_size(&bytes).and_then(|size| most_shown(boxes, size)).unwrap_or(LINKED_MAX);
    decode_or_stream(bytes, ext, max, !crate::motion::gifs(), max)
}

/// A picture's upright size, from its header.
fn own_size(bytes: &Arc<Vec<u8>>) -> Option<(u32, u32)> {
    if let Some((w, h, _)) = streamable(bytes) {
        return Some((w, h));
    }
    if crate::heif::sniff(bytes) {
        return crate::heif::Heif::parse(bytes).and_then(|h| h.shown(h.primary));
    }
    let mut dec = ImageReader::new(Cursor::new(bytes.as_slice())).with_guessed_format().ok()?.into_decoder().ok()?;
    let (w, h) = dec.dimensions();
    use image::metadata::Orientation::*;
    let turned = matches!(dec.orientation(), Ok(Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH));
    Some(if turned { (h, w) } else { (w, h) })
}

fn held_size(image: &RenderImage) -> (u32, u32) {
    let size = image.size(0);
    (size.width.0 as u32, size.height.0 as u32)
}

/// A streamed picture's live frame, placed in its box as `fit` places a still one.
pub fn live_picture(live: gpui::LiveImage, corner: gpui::Pixels, fit: gpui::ObjectFit) -> gpui::Canvas<()> {
    gpui::canvas(|_, _, _| {}, move |b, _, window, _| {
        let size = live.borrow().size(0);
        let _ = window.paint_live_image_in(b, fit.get_bounds(b, size), gpui::Corners::all(corner), live);
    })
}

pub fn to_bgra(mut buf: image::RgbaImage) -> image::RgbaImage {
    swap_red_blue(&mut buf);
    buf
}

/// RGBA <-> BGRA in place. Whole pixels as masked `u32`s, which the compiler vectorises: ~3x the
/// per-byte swap.
pub fn swap_red_blue(bytes: &mut [u8]) {
    // SAFETY: any bit pattern is a valid u32.
    let (head, words, tail) = unsafe { bytes.align_to_mut::<u32>() };
    if !head.is_empty() {
        // Pixels straddle the words; image buffers never start here.
        for px in bytes.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        return;
    }
    for w in words {
        let v = u32::from_le(*w);
        *w = ((v & 0xFF00_FF00) | ((v >> 16) & 0xFF) | ((v & 0xFF) << 16)).to_le();
    }
    for px in tail.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

/// Pixels up to which a still is held packed: unpacking a photo to upload it again would take a
/// millisecond or more of the frame that shows it.
const PACKED_STILL: u32 = 128 << 10;

/// A decoded still as the caches hold it: small ones packed without loss, the rest as palette
/// indices or without the alpha byte when opaque.
fn held_still(bgra: image::RgbaImage) -> RenderImage {
    let small = bgra.width().saturating_mul(bgra.height()) <= PACKED_STILL;
    let frame = ImageFrame::compact(Frame::new(bgra));
    RenderImage::from_frames(vec![if small { gpui::pack_still(frame) } else { frame }].into())
}

/// A thumbhash's blur at the size it encodes (at most 32 px a side).
pub fn decode_thumbhash(hash: &str) -> Option<RenderImage> {
    let bytes = fast_thumbhash::base91_decode(hash).ok()?;
    // 64 px: smooth under the GPU's stretch, where 32 px shows bilinear creases.
    let (w, h, bgra) = crate::thumbhash::decode_bgra(&bytes, 64)?;
    let buf = image::RgbaImage::from_raw(w as u32, h as u32, bgra)?;
    Some(RenderImage::new(vec![Frame::new(buf)]))
}

/// An animation's frames (GIF, animated WebP or APNG, sniffed from the bytes, not the name),
/// each scaled to `to` when that is smaller. `None` for anything that doesn't animate.
/// The most pixels an animation's canvas may hold: a header claims its size, and a few bytes
/// can claim 65535 × 65535. Larger ones fall back to the still decode and its allocation limit.
const MAX_CANVAS: u64 = 1 << 25;

fn canvas_fits(w: u32, h: u32) -> bool {
    u64::from(w) * u64::from(h) <= MAX_CANVAS
}

fn gif_frames(bytes: &[u8], to: impl Fn(u32, u32) -> (u32, u32), finish: impl FnMut(image::RgbaImage) -> image::RgbaImage) -> Option<(Vec<ImageFrame>, u32, u32)> {
    if bytes.starts_with(b"GIF8") {
        let gif = GifCanvas::new(bytes)?;
        let (w, h) = (gif.canvas.width(), gif.canvas.height());
        return frames_of(gif, w, h, &to, finish);
    }
    if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        // An animation's VP8X chunk names the canvas, which libwebp allocates on opening.
        if bytes.len() >= 30 && &bytes[12..16] == b"VP8X" {
            let side = |b: &[u8]| 1 + (u32::from(b[0]) | u32::from(b[1]) << 8 | u32::from(b[2]) << 16);
            if !canvas_fits(side(&bytes[24..27]), side(&bytes[27..30])) {
                return None;
            }
        }
        // libwebp composites the frames: the image crate's compositor keeps parts of earlier
        // frames a later one should have cleared, which show as trails.
        let dec = crate::shared::animated_webp::Decoder::new(bytes).ok()?;
        if dec.frame_count() <= 1 {
            return None;
        }
        let (w, h) = dec.dimensions();
        let frames = dec.map(|f| {
            f.map(|(rgba, ms)| Frame::from_parts(rgba, 0, 0, image::Delay::from_numer_denom_ms(ms, 1)))
                .map_err(|e| image::ImageError::IoError(std::io::Error::other(e)))
        });
        return frames_of(Decoded::new(image::Frames::new(Box::new(frames))), w, h, &to, finish);
    }
    // An APNG declares itself with `acTL` before its first `IDAT`.
    if bytes.starts_with(b"\x89PNG") {
        let (w, h, _) = ApngCanvas::shape(bytes)?;
        return frames_of(ApngCanvas::new(bytes)?, w, h, &to, finish);
    }
    None
}

/// An APNG composited on its canvas by the spec, a frame at a time: each region blended (source
/// or over) at its offset, then disposed (kept, cleared, or put back as it was). The image
/// crate's own compositing gets "dispose to previous" wrong, leaving earlier frames behind.
struct ApngCanvas<'a> {
    reader: png::Reader<Cursor<&'a [u8]>>,
    canvas: image::RgbaImage,
    /// The frame just reached, drawn over the canvas before its disposal.
    shown: image::RgbaImage,
    buf: Vec<u8>,
    /// The default image is a frame only when its own fcTL comes before it.
    default_shown: bool,
    first: bool,
    left: usize,
}

impl<'a> ApngCanvas<'a> {
    fn new(bytes: &'a [u8]) -> Option<Self> {
        let mut dec = png::Decoder::new(Cursor::new(bytes));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let reader = dec.read_info().ok()?;
        let (w, h) = (reader.info().width, reader.info().height);
        if !canvas_fits(w, h) {
            return None;
        }
        let left = reader.info().animation_control?.num_frames as usize;
        let default_shown = reader.info().frame_control.is_some();
        let buf = vec![0u8; reader.output_buffer_size()?];
        Some(Self { reader, canvas: image::RgbaImage::new(w, h), shown: image::RgbaImage::new(w, h), buf, default_shown, first: true, left })
    }

    /// The canvas size and how many frames the file says it has.
    fn shape(bytes: &[u8]) -> Option<(u32, u32, usize)> {
        let head = &bytes[..bytes.len().min(64 * 1024)];
        let idat = head.windows(4).position(|w| w == b"IDAT").unwrap_or(head.len());
        if !head[..idat].windows(4).any(|w| w == b"acTL") {
            return None;
        }
        let a = ApngCanvas::new(bytes)?;
        Some((a.canvas.width(), a.canvas.height(), a.left))
    }
}

impl FrameSource for ApngCanvas<'_> {
    fn advance(&mut self) -> Option<u32> {
        use png::{BlendOp, DisposeOp};
        if self.left == 0 {
            return None;
        }
        loop {
            let out = self.reader.next_frame(&mut self.buf).ok()?;
            if self.first && !self.default_shown {
                self.first = false;
                continue;
            }
            let fc = self.reader.info().frame_control?;
            let (color, _) = self.reader.output_color_type();
            let rgba = to_rgba(&self.buf[..out.buffer_size()], color, out.width, out.height)?;
            let (fx, fy) = (fc.x_offset, fc.y_offset);
            let (w, h) = self.canvas.dimensions();
            if fx.saturating_add(out.width) > w || fy.saturating_add(out.height) > h {
                return None;
            }
            let dispose = if self.first && fc.dispose_op == DisposeOp::Previous { DisposeOp::Background } else { fc.dispose_op };
            self.first = false;
            let saved = (dispose == DisposeOp::Previous).then(|| image::imageops::crop_imm(&self.canvas, fx, fy, out.width, out.height).to_image());
            for (x, y, src) in rgba.enumerate_pixels() {
                let dst = self.canvas.get_pixel_mut(fx + x, fy + y);
                *dst = match fc.blend_op {
                    BlendOp::Source => *src,
                    BlendOp::Over => over(*src, *dst),
                };
            }
            self.shown.copy_from_slice(&self.canvas);
            match dispose {
                DisposeOp::None => {}
                DisposeOp::Background => {
                    for y in fy..fy + out.height {
                        for x in fx..fx + out.width {
                            self.canvas.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
                        }
                    }
                }
                DisposeOp::Previous => {
                    if let Some(saved) = saved {
                        image::imageops::replace(&mut self.canvas, &saved, fx as i64, fy as i64);
                    }
                }
            }
            self.left -= 1;
            let den = if fc.delay_den == 0 { 100 } else { u32::from(fc.delay_den) };
            return Some(u32::from(fc.delay_num) * 1000 / den);
        }
    }

    fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        match to {
            // `shown` is drawn afresh from the canvas each frame, so it may be scaled in place.
            Some((w, h)) => gpui::resize_premultiplied_from(&mut self.shown, w, h),
            None => self.shown.clone(),
        }
    }
}

/// A decoded PNG frame (8 bits a channel, palettes expanded) as RGBA.
pub(crate) fn to_rgba(data: &[u8], color: png::ColorType, w: u32, h: u32) -> Option<image::RgbaImage> {
    let px: Vec<u8> = match color {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => data.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    image::RgbaImage::from_raw(w, h, px)
}

/// `src` over `dst`, straight alpha.
fn over(src: image::Rgba<u8>, dst: image::Rgba<u8>) -> image::Rgba<u8> {
    let sa = src[3] as u32;
    if sa == 255 {
        return src;
    }
    if sa == 0 {
        return dst;
    }
    let da = dst[3] as u32 * (255 - sa) / 255;
    let a = sa + da;
    let mix = |s: u8, d: u8| ((s as u32 * sa + d as u32 * da) / a.max(1)) as u8;
    image::Rgba([mix(src[0], dst[0]), mix(src[1], dst[1]), mix(src[2], dst[2]), a as u8])
}



/// What a picture decodes to: every frame held, or an animation too long to hold at the size it
/// draws, played from its bytes a few frames ahead.
pub enum Picture {
    Held(RenderImage, u32, u32),
    Stream(Stream),
}

/// `decode_as`, streaming a GIF, animated WebP, APNG or HEIF sequence whose frames at `max` outgrow
/// `tradeoffs::animation_budget`, at `stream_max`: never shrunk below the drawn size, never a frame dropped.
pub fn decode_or_stream(bytes: Arc<Vec<u8>>, ext: &str, max: (u32, u32), still: bool, stream_max: (u32, u32)) -> Option<Picture> {
    if ext != "svg"
        && !still
        && let Some((w, h, count)) = streamable(&bytes)
    {
        let to = within_max((w, h), max);
        let pixels = to.0 as usize * to.1 as usize * count;
        if pixels * 4 > crate::tradeoffs::animation_budget() {
            // Held as palette indices, a byte a pixel, it may still fit: decoded once rather
            // than on every loop. Kept only if no frame had to go for it.
            if pixels <= crate::tradeoffs::animation_budget()
                && let Some((i, w, h)) = decode_as(&bytes, ext, max, false)
                && i.frame_count() > count.div_ceil(2)
                && i.held_bytes() <= crate::tradeoffs::animation_budget()
            {
                return Some(Picture::Held(i, w, h));
            }
            if let Some(s) = Stream::start(bytes.clone(), (w, h), within_max((w, h), stream_max)) {
                return Some(Picture::Stream(s));
            }
        }
    }
    decode_as(&bytes, ext, max, still).map(|(i, w, h)| Picture::Held(i, w, h))
}

/// `max` for a small preview of an animation: shrunk further, down to `floor` on its shorter
/// side, until every frame fits `tradeoffs::animation_budget`, so none is dropped to make room.
pub fn preview_max(bytes: &Arc<Vec<u8>>, max: (u32, u32), floor: u32) -> (u32, u32) {
    let Some((w, h, count)) = streamable(bytes) else { return max };
    let (tw, th) = within_max((w, h), max);
    let held = tw as f64 * th as f64 * 4. * count as f64;
    if held <= crate::tradeoffs::animation_budget() as f64 {
        return max;
    }
    let shrink = (crate::tradeoffs::animation_budget() as f64 / held).sqrt();
    let short = tw.min(th) as f64;
    let s = shrink.max(f64::from(floor) / short).min(1.);
    (((tw as f64 * s).floor() as u32).max(1), ((th as f64 * s).floor() as u32).max(1))
}

/// `(w, h)` shrunk to fit `max`, never enlarged.
fn within_max((w, h): (u32, u32), max: (u32, u32)) -> (u32, u32) {
    let s = (max.0 as f32 / w.max(1) as f32).min(max.1 as f32 / h.max(1) as f32).min(1.);
    (((w as f32 * s).round() as u32).max(1), ((h as f32 * s).round() as u32).max(1))
}

/// Whether `image`, decoded from `bytes`, already holds every frame at full size: a full decode
/// would add nothing.
pub fn holds_whole(image: &RenderImage, bytes: &Arc<Vec<u8>>) -> bool {
    let Some((w, h, count)) = streamable(bytes) else { return false };
    let size = image.size(0);
    (size.width.0, size.height.0) == (w as i32, h as i32) && image.frame_count() > count.div_ceil(2)
}

/// A GIF or animated WebP's canvas and about how many frames it has.
fn streamable(bytes: &Arc<Vec<u8>>) -> Option<(u32, u32, usize)> {
    if bytes.starts_with(b"GIF8") {
        let gif = GifCanvas::new(bytes)?;
        // Each frame's Graphic Control Extension: a count close enough to size the budget by.
        let count = bytes.windows(3).filter(|w| *w == [0x21, 0xF9, 0x04]).count();
        return (count > 1).then(|| (gif.canvas.width(), gif.canvas.height(), count));
    }
    if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let dec = crate::shared::animated_webp::Decoder::new(bytes).ok()?;
        let (w, h) = dec.dimensions();
        let count = dec.frame_count() as usize;
        return (count > 1 && canvas_fits(w, h)).then_some((w, h, count));
    }
    if bytes.starts_with(b"\x89PNG") {
        return ApngCanvas::shape(bytes).filter(|&(_, _, n)| n > 1);
    }
    if crate::avis::sniff(bytes) {
        let (_, w, h, count) = crate::avis::Sequence::open(Shared(bytes.clone()))?;
        return Some((w, h, count));
    }
    #[cfg(feature = "video")]
    if (crate::heif::sniff(bytes) && crate::heif::has_track(bytes)) || crate::backend::inline::clip(bytes) {
        let (_, w, h, count) = crate::video::Sequence::open(Shared(bytes.clone()))?;
        return Some((w, h, count));
    }
    None
}

/// Bytes a decoder reads without a copy of its own.
struct Shared(Arc<Vec<u8>>);

impl AsRef<[u8]> for Shared {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

fn frame_source(bytes: &Arc<Vec<u8>>) -> Option<Box<dyn FrameSource + '_>> {
    if bytes.starts_with(b"GIF8") {
        return Some(Box::new(GifCanvas::new(bytes)?));
    }
    if bytes.starts_with(b"\x89PNG") {
        return Some(Box::new(ApngCanvas::new(bytes)?));
    }
    if crate::avis::sniff(bytes) {
        return Some(Box::new(crate::avis::Sequence::open(Shared(bytes.clone()))?.0));
    }
    #[cfg(feature = "video")]
    if crate::heif::sniff(bytes) || crate::backend::inline::clip(bytes) {
        return Some(Box::new(crate::video::Sequence::open(Shared(bytes.clone()))?.0));
    }
    let dec = crate::shared::animated_webp::Decoder::new(bytes).ok()?;
    let frames = dec.map(|f| {
        f.map(|(rgba, ms)| Frame::from_parts(rgba, 0, 0, image::Delay::from_numer_denom_ms(ms, 1)))
            .map_err(|e| image::ImageError::IoError(std::io::Error::other(e)))
    });
    Some(Box::new(Decoded::new(image::Frames::new(Box::new(frames)))))
}

/// Browsers play a delay of 10 ms or less as 100 ms.
pub(crate) fn browser_delay(v: u32) -> u32 {
    if v <= 10 { 100 } else { v }
}

/// Frames decoded ahead of the one shown: enough to ride out a slow frame, little to hold.
const AHEAD: usize = 2;
/// Not drawn for this long while the window moves: off screen, so it is let go, ring, decoder
/// and texture, and starts again from its bytes when it comes back.
const STREAM_UNSEEN: std::time::Duration = std::time::Duration::from_millis(1000);
/// Fallen this far behind its clock: it carries on from now rather than racing to catch up.
const STREAM_LATE: std::time::Duration = std::time::Duration::from_millis(250);

/// An animation played from its bytes: a decoder thread keeps [`AHEAD`] frames at the drawn
/// size ready, and each due frame replaces the one shown.
pub struct Stream {
    frames: std::sync::mpsc::Receiver<(Arc<RenderImage>, u32)>,
    pub current: Arc<RenderImage>,
    pub w: u32,
    pub h: u32,
    delay: u32,
    due: Option<web_time::Instant>,
    pub seen: web_time::Instant,
}

impl Stream {
    /// Started on `bytes`, its first frame decoded before it returns.
    pub fn start(bytes: Arc<Vec<u8>>, natural: (u32, u32), to: (u32, u32)) -> Option<Self> {
        let (tx, rx) = std::sync::mpsc::sync_channel(AHEAD);
        // spawn-detached: decodes frames from bytes in hand; ends when the stream is dropped.
        crate::thread::Builder::new()
            .name("anim-stream".into())
            .spawn(move || stream_frames(&bytes, natural, to, &tx))
            .ok()?;
        let (current, delay) = rx.recv().ok()?;
        Some(Self { frames: rx, current, w: natural.0, h: natural.1, delay, due: None, seen: web_time::Instant::now() })
    }

    /// Steps to the frame now due, while it may move; how long until the next is due.
    pub fn tick(&mut self, now: web_time::Instant, moving: bool, retired: &mut Vec<Arc<RenderImage>>) -> Option<std::time::Duration> {
        if !moving {
            self.due = None;
            return None;
        }
        let due = *self.due.get_or_insert(now + std::time::Duration::from_millis(self.delay.into()));
        if now < due {
            return Some(due - now);
        }
        match self.frames.try_recv() {
            Ok((frame, delay)) => {
                retired.push(std::mem::replace(&mut self.current, frame));
                self.delay = delay;
                let from = if now - due > STREAM_LATE { now } else { due };
                let next = from + std::time::Duration::from_millis(delay.into());
                self.due = Some(next);
                Some(next.saturating_duration_since(now))
            }
            // The decoder is a frame behind: look again shortly.
            Err(std::sync::mpsc::TryRecvError::Empty) => Some(std::time::Duration::from_millis(4)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => None,
        }
    }
}

/// A stream shown outside the chat's media cache: it steps itself on the window, swapping its
/// frame in the presented scene, until it is dropped.
pub struct Player {
    stream: std::cell::RefCell<Stream>,
    pub live: gpui::LiveImage,
    armed: std::cell::Cell<bool>,
}

impl Player {
    pub fn new(stream: Stream) -> std::rc::Rc<Self> {
        let live = std::rc::Rc::new(std::cell::RefCell::new(stream.current.clone()));
        std::rc::Rc::new(Self { stream: std::cell::RefCell::new(stream), live, armed: std::cell::Cell::new(false) })
    }

    /// Keeps it stepping; call on each draw, as a paused window stops it.
    pub fn arm(self: &std::rc::Rc<Self>, window: &mut gpui::Window, cx: &mut App) {
        if !self.armed.replace(true) {
            Self::step_in(std::rc::Rc::downgrade(self), std::time::Duration::ZERO, window, cx);
        }
    }

    /// The live frame, painted at `bounds` and stepped without a redraw.
    pub fn element(&self, corner: gpui::Pixels) -> gpui::Canvas<()> {
        let live = self.live.clone();
        gpui::canvas(|_, _, _| {}, move |b, _, window, _| {
            let _ = window.paint_live_image(b, gpui::Corners::all(corner), live);
        })
    }

    fn step_in(player: std::rc::Weak<Self>, due: std::time::Duration, window: &mut gpui::Window, cx: &mut App) {
        let step = move |window: &mut gpui::Window, cx: &mut App| {
            let Some(p) = player.upgrade() else { return };
            let moving = window.is_window_active() && !gpui::animations_asleep() && gpui::animations_held().is_none();
            let mut retired = Vec::new();
            let next = {
                let mut s = p.stream.borrow_mut();
                let next = s.tick(web_time::Instant::now(), moving, &mut retired);
                if !retired.is_empty() {
                    *p.live.borrow_mut() = s.current.clone();
                }
                next
            };
            if !retired.is_empty() {
                window.present_live();
            }
            for old in retired {
                let _ = window.drop_image(old);
            }
            match next {
                Some(due) => Self::step_in(player, due, window, cx),
                None => p.armed.set(false),
            }
        };
        // A frame early, so the swap lands on the frame it is due for.
        match due.checked_sub(std::time::Duration::from_millis(8)) {
            None => window.on_next_frame(step),
            Some(wait) => window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(wait).await;
                    cx.update(|window, _| window.on_next_frame(step)).ok();
                })
                .detach(),
        }
    }
}

/// Every frame of `bytes` at `to`, over and over, until the stream lets go.
fn stream_frames(bytes: &Arc<Vec<u8>>, natural: (u32, u32), to: (u32, u32), tx: &std::sync::mpsc::SyncSender<(Arc<RenderImage>, u32)>) {
    let scale = (to != natural).then_some(to);
    loop {
        let Some(mut source) = frame_source(bytes) else { return };
        let mut any = false;
        // A damaged frame ends the pass there, as browsers play what decodes.
        loop {
            let probe = gpui::draw_stats::probe_start();
            let Some(delay) = source.advance() else { break };
            let delay = browser_delay(delay);
            let buf = source.take(scale);
            let buf = if source.bgra() { buf } else { to_bgra(buf) };
            let frame = RenderImage::new(vec![Frame::from_parts(buf, 0, 0, image::Delay::from_numer_denom_ms(delay, 1))]);
            // Asked for as it is shown: it reads every pixel, so it is answered here, off the UI thread.
            frame.is_opaque();
            gpui::draw_stats::probe_since("stream_decode", probe);
            if tx.send((Arc::new(frame), delay)).is_err() {
                return;
            }
            any = true;
        }
        if !any {
            return;
        }
    }
}

/// A source that ends after its first frame.
#[cfg(feature = "video")]
struct FirstFrame<S>(S, bool);

#[cfg(feature = "video")]
impl<S: FrameSource> FrameSource for FirstFrame<S> {
    fn advance(&mut self) -> Option<u32> {
        if std::mem::replace(&mut self.1, true) { None } else { self.0.advance() }
    }
    fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        self.0.take(to)
    }
    fn bgra(&self) -> bool {
        self.0.bgra()
    }
}

/// An animation one frame at a time: its delay first, its pixels only for a frame that is kept.
trait FrameSource {
    /// The next frame's delay in ms; None at the end, or at a frame that won't decode.
    fn advance(&mut self) -> Option<u32>;
    /// The frame `advance` reached, scaled to `to` when given.
    fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage;
    /// Whether `take` hands over BGRA already.
    fn bgra(&self) -> bool {
        false
    }
}

impl<B: AsRef<[u8]>> FrameSource for crate::avis::Sequence<B> {
    fn advance(&mut self) -> Option<u32> {
        crate::avis::Sequence::advance(self)
    }

    fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        crate::avis::Sequence::take(self, to)
    }

    fn bgra(&self) -> bool {
        true
    }
}

#[cfg(feature = "video")]
impl FrameSource for crate::video::Sequence {
    fn advance(&mut self) -> Option<u32> {
        crate::video::Sequence::advance(self)
    }

    fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        crate::video::Sequence::take(self, to)
    }

    fn bgra(&self) -> bool {
        true
    }
}

/// Every frame of an animated GIF or APNG whole on its canvas (RGBA) with the delay a browser
/// plays it for. `None` when the bytes are neither, or the first frame won't decode.
pub(crate) fn each_frame(bytes: &[u8], mut f: impl FnMut(&image::RgbaImage, u32)) -> Option<()> {
    fn run(mut s: impl FrameSource, f: &mut impl FnMut(&image::RgbaImage, u32)) -> Option<()> {
        let mut any = false;
        while let Some(delay) = s.advance() {
            any = true;
            f(&s.take(None), browser_delay(delay));
        }
        any.then_some(())
    }
    if bytes.starts_with(b"GIF8") {
        return run(GifCanvas::new(bytes)?, &mut f);
    }
    if bytes.starts_with(b"\x89PNG") {
        ApngCanvas::shape(bytes)?;
        return run(ApngCanvas::new(bytes)?, &mut f);
    }
    None
}

/// Frames a decoder hands over whole.
struct Decoded<'a> {
    frames: image::Frames<'a>,
    at: Option<image::RgbaImage>,
}

impl<'a> Decoded<'a> {
    fn new(frames: image::Frames<'a>) -> Self {
        Self { frames, at: None }
    }
}

impl FrameSource for Decoded<'_> {
    fn advance(&mut self) -> Option<u32> {
        let f = self.frames.next()?.ok()?;
        let (n, d) = f.delay().numer_denom_ms();
        self.at = Some(f.into_buffer());
        Some(n / d.max(1))
    }

    fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        let buf = self.at.take().unwrap_or_default();
        match to {
            Some((w, h)) => gpui::resize_premultiplied(buf, w, h),
            None => buf,
        }
    }
}

/// A GIF composited on one canvas the whole way through, as the image crate composites it, but
/// with no buffer per frame: a long GIF scrolled past decoded hundreds of megabytes of frames
/// only to keep a few.
struct GifCanvas<'a> {
    reader: gif::Decoder<Cursor<&'a [u8]>>,
    /// What the next frame draws over: every frame so far, each disposed as it asked.
    canvas: image::RgbaImage,
    /// The frame just reached, drawn over the canvas.
    shown: image::RgbaImage,
    raw: Vec<u8>,
}

impl<'a> GifCanvas<'a> {
    fn new(bytes: &'a [u8]) -> Option<Self> {
        let mut opts = gif::DecodeOptions::new();
        opts.set_color_output(gif::ColorOutput::RGBA);
        let reader = opts.read_info(Cursor::new(bytes)).ok()?;
        let (w, h) = (u32::from(reader.width()), u32::from(reader.height()));
        if !canvas_fits(w, h) {
            return None;
        }
        Some(Self { reader, canvas: image::RgbaImage::new(w, h), shown: image::RgbaImage::new(w, h), raw: Vec::new() })
    }
}

impl FrameSource for GifCanvas<'_> {
    fn advance(&mut self) -> Option<u32> {
        let f = self.reader.next_frame_info().ok()??;
        let (left, top, fw, fh) = (f.left as usize, f.top as usize, f.width as usize, f.height as usize);
        let (dispose, delay) = (f.dispose, u32::from(f.delay) * 10);
        // A frame's own header claims its size; the buffer is sized before the crate checks it.
        if !canvas_fits(fw as u32, fh as u32) {
            return None;
        }
        // A pixel indexed past the palette is left unwritten, and must come out clear.
        self.raw.clear();
        self.raw.resize(self.reader.buffer_size(), 0);
        self.reader.read_into_buffer(&mut self.raw).ok()?;
        let cw = self.canvas.width() as usize;
        let ch = self.canvas.height() as usize;
        self.shown.copy_from_slice(&self.canvas);
        // The part of the frame on the canvas: a frame may overhang it.
        let (xs, ys) = (fw.min(cw.saturating_sub(left)), fh.min(ch.saturating_sub(top)));
        for y in 0..if xs == 0 { 0 } else { ys } {
            let src = &self.raw[y * fw * 4..][..xs * 4];
            let at = ((top + y) * cw + left) * 4;
            let shown = &mut (*self.shown)[at..at + xs * 4];
            let canvas = &mut (*self.canvas)[at..at + xs * 4];
            for ((s, o), c) in src.chunks_exact(4).zip(shown.chunks_exact_mut(4)).zip(canvas.chunks_exact_mut(4)) {
                if s[3] != 0 {
                    o.copy_from_slice(s);
                }
                match dispose {
                    gif::DisposalMethod::Any | gif::DisposalMethod::Keep => c.copy_from_slice(o),
                    gif::DisposalMethod::Background => c.fill(0),
                    gif::DisposalMethod::Previous => {}
                }
            }
        }
        Some(delay)
    }

    fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        match to {
            // `shown` is drawn afresh from the canvas each frame, so it may be scaled in place.
            Some((w, h)) => gpui::resize_premultiplied_from(&mut self.shown, w, h),
            None => self.shown.clone(),
        }
    }
}

fn frames_of(
    mut frames: impl FrameSource,
    w: u32,
    h: u32,
    to: &impl Fn(u32, u32) -> (u32, u32),
    mut finish: impl FnMut(image::RgbaImage) -> image::RgbaImage,
) -> Option<(Vec<ImageFrame>, u32, u32)> {
    let bgra = frames.bgra();
    let (tw, th) = to(w, h);
    let scale = (tw < w || th < h).then_some((tw.max(1), th.max(1)));
    let mut kept: Vec<ImageFrame> = Vec::new();
    // How many of `kept` are packed: the rest wait for a strip's worth.
    let mut packed = 0usize;
    let mut bytes = 0usize;
    let mut stride = 1usize;
    let mut i = 0usize;
    let delay_of = |f: &ImageFrame| {
        let (n, d) = f.delay().numer_denom_ms();
        n / d.max(1)
    };
    // A damaged frame ends the animation there, as browsers play what decodes.
    while let Some(delay) = frames.advance() {
        let delay = browser_delay(delay);
        let skip = i % stride != 0;
        i += 1;
        if skip {
            if let Some(last) = kept.last_mut() {
                let longer = delay_of(last) + delay;
                last.set_delay(image::Delay::from_numer_denom_ms(longer, 1));
            }
            continue;
        }
        let buf = frames.take(scale);
        let buf = if bgra { buf } else { to_bgra(buf) };
        let frame = ImageFrame::compact(Frame::from_parts(finish(buf), 0, 0, image::Delay::from_numer_denom_ms(delay, 1)));
        bytes += frame.held_bytes();
        kept.push(frame);
        if kept.len() - packed == gpui::PACKED_STRIP {
            let strip = gpui::pack_frames(kept.split_off(packed));
            kept.extend(strip);
            packed = kept.len();
            bytes = kept.iter().map(ImageFrame::held_bytes).sum();
        }
        if bytes > crate::tradeoffs::animation_budget() && kept.len() > 1 {
            let mut halved = Vec::with_capacity(kept.len() / 2 + 1);
            let mut it = kept.into_iter();
            while let Some(mut frame) = it.next() {
                if let Some(next) = it.next() {
                    let longer = delay_of(&frame) + delay_of(&next);
                    frame.set_delay(image::Delay::from_numer_denom_ms(longer, 1));
                }
                halved.push(frame);
            }
            // A strip keeps the bytes of frames gone from it: what is left packs again.
            kept = gpui::pack_frames(halved.into_iter().map(ImageFrame::repack).collect());
            packed = kept.len();
            bytes = kept.iter().map(ImageFrame::held_bytes).sum();
            stride *= 2;
        }
    }
    if kept.len() > 1 {
        let strip = gpui::pack_frames(kept.split_off(packed));
        kept.extend(strip);
    }
    Some((kept, w, h))
}

/// A GIF for a square tile it covers: no side drawn larger than `side` needs.
pub fn decode_gif_cover(bytes: &[u8], side: u32) -> Option<RenderImage> {
    decode_gif_cover_with(bytes, side, |f| f)
}

/// [`decode_gif_cover`] smoothed so the GPU's stretch of a tiny still shows no pixel steps.
pub fn decode_gif_veil(bytes: &[u8], side: u32) -> Option<RenderImage> {
    decode_gif_cover_with(bytes, side, |f| box_blur(f, (side / 24).max(1), 3))
}

/// Edge-clamped separable box blur; three passes approximate a Gaussian.
fn box_blur(mut img: image::RgbaImage, radius: u32, passes: u32) -> image::RgbaImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w == 0 || h == 0 {
        return img;
    }
    let r = radius as i64;
    let n = (2 * r + 1) as u32;
    let mut line = vec![[0u8; 4]; w.max(h)];
    for _ in 0..passes {
        for horizontal in [true, false] {
            let (len, lines) = if horizontal { (w, h) } else { (h, w) };
            for l in 0..lines {
                let at = |i: usize| if horizontal { (i, l) } else { (l, i) };
                for (i, out) in line.iter_mut().enumerate().take(len) {
                    let mut acc = [0u32; 4];
                    for k in -r..=r {
                        let (x, y) = at((i as i64 + k).clamp(0, len as i64 - 1) as usize);
                        let p = img.get_pixel(x as u32, y as u32).0;
                        for c in 0..4 {
                            acc[c] += u32::from(p[c]);
                        }
                    }
                    *out = [(acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8, (acc[3] / n) as u8];
                }
                for (i, p) in line.iter().enumerate().take(len) {
                    let (x, y) = at(i);
                    img.put_pixel(x as u32, y as u32, image::Rgba(*p));
                }
            }
        }
    }
    img
}

fn decode_gif_cover_with(bytes: &[u8], side: u32, finish: impl Fn(image::RgbaImage) -> image::RgbaImage + Copy) -> Option<RenderImage> {
    let cover = |w: u32, h: u32| {
        let s = (side as f32 / w.min(h).max(1) as f32).min(1.);
        ((w as f32 * s).round() as u32, (h as f32 * s).round() as u32)
    };
    #[cfg(feature = "video")]
    if crate::backend::inline::clip(bytes) {
        let (seq, w, h, _) = crate::video::Sequence::open(bytes.to_vec())?;
        let (frames, ..) = frames_of(seq, w, h, &cover, finish)?;
        return (!frames.is_empty()).then(|| RenderImage::from_frames(frames.into()));
    }
    let (frames, _, _) = gif_frames(bytes, cover, finish)?;
    (!frames.is_empty()).then(|| RenderImage::from_frames(frames.into()))
}

/// A picture as frames no larger than `max`, with its natural size.
thread_local! {
    /// The window's device pixels per point, 0 until it first draws.
    static SCALE: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) };
}

/// The window draws at `scale` device pixels per point.
pub fn set_scale(scale: f32) {
    SCALE.set(scale);
}

/// The window's device pixels per point, 2 until it first draws.
pub fn scale() -> f32 {
    match SCALE.get() {
        s if s > 0. => s,
        _ => 2.,
    }
}

/// A box of `pt` points as [`Media::custom_text`] fills it: whole device pixels.
pub fn text_box(pt: f32) -> f32 {
    let scale = SCALE.get();
    device_box(pt, scale).map_or(pt, |n| n as f32 / scale)
}

/// A text-size custom emoji's box in device pixels, for `scale` device pixels per point.
/// `VECTOR_EMOJI_EXACT=0` keeps text-size emoji on the shared [`EMOJI_SMALL`] decode.
fn device_box(pt: f32, scale: f32) -> Option<u32> {
    static OFF: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("VECTOR_EMOJI_EXACT").is_some_and(|v| v == "0"));
    (scale > 0. && pt > 0. && !*OFF).then(|| ((pt * scale).round() as u32).clamp(1, EMOJI_MAX))
}

/// The source and box size of a [`Media::custom_text`] key.
fn sized_key(key: &str) -> Option<(&str, u32)> {
    let at = key.rfind(PX)?;
    let n = key[at + PX.len()..].parse().ok()?;
    Some((&key[..at], n))
}

/// Every frame fitted to `side` device pixels on its longer side, larger or smaller than it
/// was, by a Lanczos-3 filter over premultiplied alpha: a downscale averages the whole area
/// each pixel covers, and no colour bleeds from clear pixels into the edge. A source far past
/// the box is first decoded to four times it, which the filter's reach still covers.
pub fn decode_exact(bytes: &[u8], ext: &str, side: u32) -> Option<(RenderImage, u32, u32)> {
    decode_exact_as(bytes, ext, side, false)
}

/// The longer side at which a picture covers a square of `side`.
fn covering(bytes: &Arc<Vec<u8>>, side: u32) -> u32 {
    let Some((w, h)) = own_size(bytes).filter(|(w, h)| *w > 0 && *h > 0) else { return side };
    (side as f32 * w.max(h) as f32 / w.min(h) as f32).round().min((side * 4) as f32) as u32
}

/// `decode_exact`, or with `still` an animation's first frame alone.
pub fn decode_exact_as(bytes: &[u8], ext: &str, side: u32, still: bool) -> Option<(RenderImage, u32, u32)> {
    let cap = side.saturating_mul(4).max(side);
    let mut resizer = fast_image_resize::Resizer::new();
    let mut exact = |buf: image::RgbaImage| {
        let (fw, fh) = buf.dimensions();
        let r = (side as f64 / fw.max(1) as f64).min(side as f64 / fh.max(1) as f64);
        let fit = |len: u32| ((len as f64 * r).round() as u32).max(1);
        let (nw, nh) = (fit(fw), fit(fh));
        if (nw, nh) == (fw, fh) {
            return buf;
        }
        let options = fast_image_resize::ResizeOptions::new()
            .resize_alg(fast_image_resize::ResizeAlg::Convolution(fast_image_resize::FilterType::Lanczos3));
        let resized = fast_image_resize::images::ImageRef::new(fw, fh, &buf, fast_image_resize::PixelType::U8x4).ok().and_then(|src| {
            let mut dst = fast_image_resize::images::Image::new(nw, nh, fast_image_resize::PixelType::U8x4);
            resizer.resize(&src, &mut dst, &options).ok()?;
            image::RgbaImage::from_raw(nw, nh, dst.into_vec())
        });
        resized.unwrap_or(buf)
    };
    // Resized as each frame decodes: a clip's frames at their source's size are never all held.
    if ext != "svg" && !still {
        let _trim = crate::trim::OnDrop;
        if let Some((frames, w, h)) = gif_frames(bytes, |w, h| fitted(w, h, (cap, cap)), &mut exact)
            && frames.len() > 1
        {
            return Some((RenderImage::from_frames(frames.into()), w, h));
        }
    }
    let (image, w, h) = decode_as(bytes, ext, (cap, cap), still)?;
    let frames = (0..image.frame_count())
        .map(|i| {
            let size = image.size(i);
            let buf = image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, image.as_bytes(i)?.into_owned())?;
            Some(ImageFrame::compact(Frame::from_parts(exact(buf), 0, 0, image.delay(i))))
        })
        .collect::<Option<Vec<ImageFrame>>>();
    // A frame only the GPU converts stays as decoded.
    let Some(frames) = frames else { return Some((image, w, h)) };
    Some((RenderImage::animation(frames), w, h))
}

/// `(w, h)` shrunk to fit `max`, as an animation's frames are.
fn fitted(w: u32, h: u32, max: (u32, u32)) -> (u32, u32) {
    let s = (max.0 as f32 / w.max(1) as f32).min(max.1 as f32 / h.max(1) as f32).min(1.);
    ((w as f32 * s).round() as u32, (h as f32 * s).round() as u32)
}

pub fn decode(bytes: &[u8], ext: &str, max: (u32, u32)) -> Option<(RenderImage, u32, u32)> {
    decode_as(bytes, ext, max, false)
}

/// `decode`, or with `still` an animation's first frame alone.
pub fn decode_as(bytes: &[u8], ext: &str, max: (u32, u32), still: bool) -> Option<(RenderImage, u32, u32)> {
    let _trim = crate::trim::OnDrop;
    #[cfg(not(target_family = "wasm"))]
    // i18n-exempt: log format
    let _crumb = (bytes.len() > 64 * 1024)
        // i18n-exempt: log format
        .then(|| crate::applog::Crumbed::new(format_args!("decode {ext} {} bytes into {}x{}", bytes.len(), max.0, max.1)));
    let _turn = if ext == "svg" { None } else { Some(crate::decodegate::turn(bytes, max)?) };
    if ext != "svg"
        && crate::heif::sniff(bytes)
        && let Some(d) = heif(bytes, max, still)
    {
        return Some(d);
    }
    #[cfg(feature = "video")]
    if crate::backend::inline::clip(bytes)
        && let Some((seq, w, h, _)) = crate::video::Sequence::open(bytes.to_vec())
    {
        let made = if still {
            frames_of(FirstFrame(seq, false), w, h, &|w, h| fitted(w, h, max), |f| f)
        } else {
            frames_of(seq, w, h, &|w, h| fitted(w, h, max), |f| f)
        };
        if let Some((frames, w, h)) = made
            && (still || frames.len() > 1)
        {
            return Some((RenderImage::from_frames(frames.into()), w, h));
        }
    }
    if ext != "svg"
        && !still
        && let Some((frames, w, h)) = gif_frames(bytes, |w, h| fitted(w, h, max), |f| f)
        && frames.len() > 1
    {
        return Some((RenderImage::from_frames(frames.into()), w, h));
    }
    if ext != "svg" && image::guess_format(bytes).ok() == Some(image::ImageFormat::Jpeg) {
        let need = |w: u32, h: u32| {
            if w <= max.0 && h <= max.1 {
                return Some(((w, h), None));
            }
            // As `DynamicImage::resize` sizes it, so the result matches the full decode's.
            let r = (max.0.max(1) as f64 / w as f64).min(max.1.max(1) as f64 / h as f64);
            let t = (((w as f64 * r).round() as u32).max(1), ((h as f64 * r).round() as u32).max(1));
            Some((t, Some(t)))
        };
        if let Some((img, w, h)) = gpui::jpeg_into(bytes, need, |_, _, w, h| (0, 0, w, h), FilterType::CatmullRom, true) {
            return Some((held_still(img), w, h));
        }
    }
    if ext != "svg" && crate::jxldec::sniff(bytes) {
        let (img, w, h) = jxl_into(bytes, max)?;
        return Some((held_still(img), w, h));
    }
    if bytes.starts_with(b"\x89PNG")
        && let Some((img, w, h)) = png_into(bytes, max)
    {
        return Some((held_still(img), w, h));
    }
    let img = if ext == "svg" {
        let png = vector_core::svg::rasterize_png(bytes, 1024).ok()?;
        image::load_from_memory(&png).ok()?
    } else {
        let mut dec = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .ok()?
            .into_decoder()
            .ok()?;
        // `from_decoder` skips the allocation limit `ImageReader::decode` checks.
        image::Limits::default().reserve(dec.total_bytes()).ok()?;
        let orientation = dec.orientation().ok();
        let mut img = DynamicImage::from_decoder(dec).ok()?;
        if let Some(o) = orientation {
            img.apply_orientation(o);
        }
        img
    };
    let (w, h) = (img.width(), img.height());
    let img = if w > max.0 || h > max.1 {
        gpui::resample_within(&img, max.0.max(1), max.1.max(1), FilterType::CatmullRom)
    } else {
        img
    };
    Some((
        held_still(to_bgra(img.into_rgba8())),
        w,
        h,
    ))
}

/// A JPEG XL still as BGRA, within `max`; one that is shrunk is read without the alpha it lacks.
fn jxl_into(bytes: &[u8], max: (u32, u32)) -> Option<(image::RgbaImage, u32, u32)> {
    let pic = crate::jxldec::Picture::open(bytes).ok()?;
    let (w, h) = (pic.width, pic.height);
    if w <= max.0 && h <= max.1 {
        return Some((pic.bgra().ok()?, w, h));
    }
    let max = (max.0.max(1), max.1.max(1));
    // Not yet measured in a browser.
    let pic = if cfg!(not(target_arch = "wasm32")) {
        // On macOS the tiles took about 4% more CPU over a scroll than the strips.
        let shrunk = if cfg!(target_os = "macos") { jxl_shrunk(pic, max) } else { jxl_tiled(pic, max) };
        if let Some(img) = shrunk {
            return Some((img, w, h));
        }
        // Not whole: what there is of it.
        crate::jxldec::Picture::open(bytes).ok()?
    } else {
        pic
    };
    let img = if pic.alpha { DynamicImage::ImageRgba8(pic.bgra().ok()?) } else { DynamicImage::ImageRgb8(pic.bgr().ok()?) };
    Some((gpui::resample_within(&img, max.0, max.1, FilterType::CatmullRom).into_rgba8(), w, h))
}

/// The picture resized as [`gpui::resample_within`] would, while it is decoded; far smaller than
/// it is, it looks the same rather than matching to the bit.
fn jxl_shrunk(pic: crate::jxldec::Picture<&[u8]>, max: (u32, u32)) -> Option<image::RgbaImage> {
    fn feed<const C: usize>(pic: crate::jxldec::Picture<&[u8]>, (tw, th): (u32, u32)) -> Option<image::RgbaImage> {
        let mut rows = gpui::Rows::<C>::new(pic.width, pic.height, tw, th, FilterType::CatmullRom)?;
        let source = pic.width as usize * C;
        let line = tw as usize * 4;
        let mut out = vec![0u8; line * th as usize];
        pic.rows(|first, some| {
            for (y, row) in (first..).zip(some.chunks_exact(source)) {
                rows.push(y, row, |r, made| {
                    for (p, o) in made.chunks_exact(C).zip(out[r * line..][..line].chunks_exact_mut(4)) {
                        o[..3].copy_from_slice(&p[..3]);
                        o[3] = if C == 4 { p[3] } else { 255 };
                    }
                });
            }
        })
        .ok()?;
        image::RgbaImage::from_raw(tw, th, out)
    }
    let to = fit_within((pic.width, pic.height), max);
    let pic = pic.shrink_to(to).ok()?;
    if pic.alpha { feed::<4>(pic, to) } else { feed::<3>(pic, to) }
}

/// The picture resized as [`gpui::resample_within`] would, each tile on the thread that decoded it.
fn jxl_tiled(pic: crate::jxldec::Picture<&[u8]>, max: (u32, u32)) -> Option<image::RgbaImage> {
    fn shrink<const C: usize>(pic: crate::jxldec::Picture<&[u8]>, (tw, th): (u32, u32)) -> Option<image::RgbaImage> {
        let mut out = vec![0u8; tw as usize * th as usize * 4];
        let tiles = gpui::Tiles::new((pic.width, pic.height), (tw, th), FilterType::CatmullRom, &mut out)?;
        let sink = Shrinking::<C> { tiles, spare: std::sync::Mutex::default() };
        pic.tiles(&sink).ok()?;
        if !sink.tiles.whole() {
            return None;
        }
        drop(sink);
        image::RgbaImage::from_raw(tw, th, out)
    }
    let to = fit_within((pic.width, pic.height), max);
    let pic = pic.shrink_to(to).ok()?;
    if pic.alpha { shrink::<4>(pic, to) } else { shrink::<3>(pic, to) }
}

/// Shrinks a picture's tiles on the threads that rendered them.
struct Shrinking<'a, const C: usize> {
    tiles: gpui::Tiles<'a, C>,
    /// Buffers to use again.
    spare: std::sync::Mutex<Vec<Vec<u8>>>,
}

impl<const C: usize> std::fmt::Debug for Shrinking<'_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shrinking").finish_non_exhaustive() // i18n-exempt: diagnostic
    }
}

impl<const C: usize> jxl::api::TileSink for Shrinking<'_, C> {
    fn tile(&self, bytes: usize) -> Vec<u8> {
        let mut tile = self.spare.lock().unwrap_or_else(|e| e.into_inner()).pop().unwrap_or_default();
        tile.resize(bytes, 0);
        tile
    }

    fn put(&self, origin: (usize, usize), size: (usize, usize), tile: Vec<u8>) {
        // SAFETY: the decoder refuses to render into a rectangle overlapping one in use, and a
        // tile's is in use until this returns.
        if let Some(tile) = unsafe { self.tiles.put(origin, size, tile) } {
            self.spare.lock().unwrap_or_else(|e| e.into_inner()).push(tile);
        }
    }
}

/// The image crate's fit within a box, its rounding included.
fn fit_within((w, h): (u32, u32), max: (u32, u32)) -> (u32, u32) {
    let r = (max.0 as f64 / w as f64).min(max.1 as f64 / h as f64);
    let fit = |len: u32| ((len as f64 * r).round() as u64).clamp(1, u32::MAX as u64) as u32;
    (fit(w), fit(h))
}

/// A still PNG decoded a row at a time into BGRA, resized as the general decode resizes it where
/// it passes `max`: no full-size copy is made. None for what the image crate decodes instead:
/// an interlaced, 16-bit or turned file, or one past its allocation limit.
fn png_into(bytes: &[u8], max: (u32, u32)) -> Option<(image::RgbaImage, u32, u32)> {
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND);
    let mut reader = dec.read_info().ok()?;
    let info = reader.info();
    let (w, h) = (info.width, info.height);
    if info.interlaced || info.bit_depth == png::BitDepth::Sixteen || u64::from(w) * u64::from(h) * 4 > 512 << 20 {
        return None;
    }
    let turned = info.exif_metadata.as_deref().and_then(image::metadata::Orientation::from_exif_chunk);
    if turned.is_some_and(|o| o != image::metadata::Orientation::NoTransforms) {
        return None;
    }
    let (tw, th) = if w > max.0 || h > max.1 {
        fit_within((w, h), (max.0.max(1), max.1.max(1)))
    } else {
        (w, h)
    };
    let mut out = vec![0u8; tw as usize * th as usize * 4];
    let line = tw as usize * 4;
    let c = match reader.output_color_type().0 {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return None,
    };
    let put = |src: &[u8], out: &mut [u8]| {
        for (p, o) in src.chunks_exact(c).zip(out.chunks_exact_mut(4)) {
            match c {
                1 => o.copy_from_slice(&[p[0], p[0], p[0], 255]),
                2 => o.copy_from_slice(&[p[0], p[0], p[0], p[1]]),
                3 => o.copy_from_slice(&[p[2], p[1], p[0], 255]),
                _ => o.copy_from_slice(&[p[2], p[1], p[0], p[3]]),
            }
        }
    };
    if (tw, th) == (w, h) {
        let mut y = 0;
        while let Some(row) = reader.next_row().ok()? {
            put(&row.data()[..w as usize * c], &mut out[y * line..][..line]);
            y += 1;
        }
        (y == h as usize).then_some(())?;
    } else {
        fn feed<const C: usize>(
            reader: &mut png::Reader<Cursor<&[u8]>>,
            (w, h, tw, th): (u32, u32, u32, u32),
            mut emit: impl FnMut(usize, &[u8]),
        ) -> Option<()> {
            let mut rows = gpui::Rows::<C>::new(w, h, tw, th, FilterType::CatmullRom)?;
            let mut y = 0;
            while let Some(row) = reader.next_row().ok()? {
                rows.push(y, row.data(), &mut emit);
                y += 1;
            }
            (y == h as usize).then_some(())
        }
        let sizes = (w, h, tw, th);
        let mut emit = |r: usize, o: &[u8]| put(o, &mut out[r * line..][..line]);
        match c {
            1 => feed::<1>(&mut reader, sizes, &mut emit),
            2 => feed::<2>(&mut reader, sizes, &mut emit),
            3 => feed::<3>(&mut reader, sizes, &mut emit),
            _ => feed::<4>(&mut reader, sizes, &mut emit),
        }?;
    }
    Some((image::RgbaImage::from_raw(tw, th, out)?, w, h))
}

/// A HEIF file: a sequence or burst plays as an animation, else its primary picture shows.
fn heif(bytes: &[u8], max: (u32, u32), still: bool) -> Option<(RenderImage, u32, u32)> {
    if !still
        && crate::avis::sniff(bytes)
        && let Some((seq, w, h, _)) = crate::avis::Sequence::open(bytes)
        && let Some((frames, w, h)) = frames_of(seq, w, h, &|w, h| crate::heif::fit((w, h), max), |f| f)
        && frames.len() > 1
    {
        return Some((RenderImage::from_frames(frames.into()), w, h));
    }
    #[cfg(feature = "video")]
    if !still
        && crate::heif::has_track(bytes)
        && let Some((seq, w, h, _)) = crate::video::Sequence::open(bytes.to_vec())
        && let Some((frames, w, h)) = frames_of(seq, w, h, &|w, h| crate::heif::fit((w, h), max), |f| f)
        && frames.len() > 1
    {
        return Some((RenderImage::from_frames(frames.into()), w, h));
    }
    let (img, w, h) = crate::heif::decode(bytes, max)?;
    Some((held_still(img), w, h))
}

/// Someone else's picture, within limits: a small file can claim a huge canvas.
pub fn decode_bounded(bytes: &[u8]) -> Option<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.limits(vector_core::crypto::bounded_image_limits());
    reader.decode().ok()
}

/// [`decode_bounded`] as RGBA no larger than `max_side`.
pub fn decode_rgba(bytes: &[u8], max_side: u32) -> Option<image::RgbaImage> {
    let img = decode_bounded(bytes)?;
    let img = if img.width() > max_side || img.height() > max_side {
        gpui::resample_within(&img, max_side, max_side, FilterType::Triangle)
    } else {
        img
    };
    Some(img.into_rgba8())
}

/// `formatBytes`: binary units, two decimals with trailing zeros dropped.
pub fn format_bytes(n: u64) -> String {
    format_bytes_with(n as f64, 2, false)
}

/// A rate as the transfer line shows it: padded, so it doesn't jitter.
fn format_bytes_rate(bps: f64) -> String {
    format_bytes_with(bps, if bps >= 1048576. { 2 } else { 0 }, true)
}

pub fn format_bytes_with(n: f64, decimals: usize, pad: bool) -> String {
    vector_i18n::locale().bytes(n, decimals, pad)
}

thread_local! {
    static SHARED: std::rc::Rc<std::cell::RefCell<Media>> = std::rc::Rc::default();
}

/// The window's one media cache, for renderers that aren't handed it.
pub fn shared() -> std::rc::Rc<std::cell::RefCell<Media>> {
    SHARED.with(|m| m.clone())
}

#[cfg(test)]
mod tests {

    #[cfg(feature = "video")]
    #[test]
    fn a_gifverse_clip_plays_as_a_looping_animation() {
        let bytes = include_bytes!("testdata/gifverse_clip.mp4").to_vec();
        assert_eq!(crate::backend::inline::sniff(&bytes), Some("mp4"));
        assert!(crate::formats::sniff(&bytes).is_none(), "an mp4 link is still no picture");
        let Some(crate::media::Picture::Held(image, w, h)) = crate::media::decode_linked(bytes, "mp4", &[]) else { panic!("held whole") };
        assert_eq!((w, h), (480, 480));
        assert!(image.frame_count() > 20, "{} frames", image.frame_count());
    }

    #[cfg(feature = "video")]
    #[test]
    fn a_gifverse_clip_covers_a_picker_tile() {
        let bytes = include_bytes!("testdata/gifverse_clip.mp4");
        let image = crate::media::decode_gif_cover(bytes, 120).expect("a cover");
        assert!(image.frame_count() > 20);
        assert_eq!(image.size(0).width.0, 120);
    }

    #[cfg(feature = "video")]
    #[test]
    fn a_veil_cover_has_no_steps_between_pixels() {
        let bytes = include_bytes!("testdata/gifverse_clip.mp4");
        let sharp = crate::media::decode_gif_cover(bytes, 24).expect("a cover");
        let soft = crate::media::decode_gif_veil(bytes, 24).expect("a veil");
        let (w, h) = (soft.size(0).width.0 as usize, soft.size(0).height.0 as usize);
        let step = |i: &gpui::RenderImage| {
            let b = i.as_bytes(0).unwrap();
            let mut worst = 0i32;
            for y in 0..h {
                for x in 1..w {
                    let (p, q) = ((y * w + x) * 4, (y * w + x - 1) * 4);
                    worst = worst.max((0..3).map(|c| (i32::from(b[p + c]) - i32::from(b[q + c])).abs()).max().unwrap());
                }
            }
            worst
        };
        assert!(step(&soft) * 2 < step(&sharp), "{} vs {}", step(&soft), step(&sharp));
        if let Ok(dir) = std::env::var("VEIL_DUMP") {
            for (name, i) in [("sharp", &sharp), ("soft", &soft)] {
                let mut px = i.as_bytes(0).unwrap().to_vec();
                px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
                let img = image::RgbaImage::from_raw(w as u32, h as u32, px).unwrap();
                image::imageops::resize(&img, 190, 190, image::imageops::FilterType::Triangle).save(format!("{dir}/{name}.png")).unwrap();
            }
        }
    }

    /// CPU ms, footprint and peak footprint in MB of this process, then of the system's video
    /// decoder services started since the first call: one per client holds its sessions' memory.
    #[cfg(all(feature = "video", target_os = "macos"))]
    fn usage() -> [(f64, f64, f64); 2] {
        let one = |pid: i32| {
            // SAFETY: plain queries into zeroed structs of the flavour asked for.
            unsafe {
                let mut u: libc::rusage_info_v4 = std::mem::zeroed();
                if libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, (&raw mut u).cast()) != 0 {
                    return None;
                }
                let mut t = std::mem::zeroed();
                #[allow(deprecated)]
                libc::mach_timebase_info(&mut t);
                let ms = (u.ri_user_time + u.ri_system_time) as f64 * t.numer as f64 / t.denom as f64 / 1e6;
                Some((ms, u.ri_phys_footprint as f64 / 1048576., u.ri_lifetime_max_phys_footprint as f64 / 1048576.))
            }
        };
        let mut pids = vec![0i32; 8192];
        // SAFETY: the buffer's own size in bytes.
        let n = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), (pids.len() * 4) as i32) }.max(0) as usize;
        pids.truncate(n);
        pids.retain(|&pid| {
            let mut name = [0u8; 64];
            // SAFETY: as above.
            let len = unsafe { libc::proc_name(pid, name.as_mut_ptr().cast(), 64) }.max(0) as usize;
            name[..len].starts_with(b"VTDecoderXPC")
        });
        static OTHERS: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();
        let others = OTHERS.get_or_init(|| pids.clone());
        let mut all = (0., 0., 0.);
        for &pid in pids.iter().filter(|p| !others.contains(p)) {
            if let Some(u) = one(pid) {
                all = (all.0 + u.0, all.1 + u.1, all.2 + u.2);
            }
        }
        [one(std::process::id() as i32).unwrap_or_default(), all]
    }

    #[cfg(all(feature = "video", not(target_os = "macos")))]
    fn usage() -> [(f64, f64, f64); 2] {
        let mb = std::fs::read_to_string("/proc/self/status").ok().and_then(|s| {
            s.lines().find(|l| l.starts_with("VmRSS")).and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        });
        [(0., mb.unwrap_or(0.) / 1024., 0.), (0., 0., 0.)]
    }

    /// `GV_DIR=<dir with <id>.original.gif and <id>.video.av1/.video.mp4> cargo test --release bench_gifverse -- --ignored --nocapture`
    /// `GV_ONLY=<id>:<gif|av1|h264>` runs one, for a peak of its own; `GV_LOOPS` sets the passes CPU is averaged over.
    #[cfg(feature = "video")]
    #[test]
    #[ignore]
    fn bench_gifverse() {
        let Ok(dir) = std::env::var("GV_DIR") else { return };
        let only = std::env::var("GV_ONLY").unwrap_or_default();
        let loops: usize = std::env::var("GV_LOOPS").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
        let mut ids: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten()
            .filter_map(|e| e.file_name().into_string().ok()?.strip_suffix(".original.gif").map(str::to_string)).collect();
        ids.sort();
        for id in ids {
            for (label, file, ext) in [("gif", "original.gif", "gif"), ("av1", "video.av1", "mp4"), ("h264", "video.mp4", "mp4")] {
                if !only.is_empty() && only != format!("{id}:{label}") {
                    continue;
                }
                let Ok(bytes) = std::fs::read(format!("{dir}/{id}.{file}")) else { continue };
                let again = bytes.clone();
                let n = bytes.len();
                let before = usage();
                let t = std::time::Instant::now();
                let pic = crate::media::decode_linked(bytes, ext, &[]);
                let ms = t.elapsed().as_secs_f64() * 1000.;
                let after = usage();
                let (kind, frames, held) = match &pic {
                    Some(crate::media::Picture::Held(i, ..)) => ("held", i.frame_count(), i.held_bytes()),
                    Some(crate::media::Picture::Stream(_)) => ("stream", 0, 0),
                    None => ("FAIL", 0, 0),
                };
                println!(
                    "{id:10} {label:5} wire {n:8} B  first {ms:7.1} ms  {kind} frames {frames:3} held {:6.2} MB  cpu {:.1}+{:.1} ms  footprint {:+.1} (peak {:.1}) service {:+.1} (peak {:.1}) MB",
                    held as f64 / 1048576.,
                    after[0].0 - before[0].0, after[1].0 - before[1].0,
                    after[0].1 - before[0].1, after[0].2,
                    after[1].1 - before[1].1, after[1].2,
                );
                drop(pic);
                let (mut best, mut frames) = (f64::MAX, 0);
                let before = usage();
                let t = std::time::Instant::now();
                for _ in 0..loops {
                    let t = std::time::Instant::now();
                    let whole = crate::media::decode_as(&again, ext, crate::media::LINKED_MAX, false);
                    best = best.min(t.elapsed().as_secs_f64() * 1000.);
                    frames = whole.map_or(0, |(i, ..)| i.frame_count());
                }
                let all = t.elapsed().as_secs_f64() * 1000. / loops.max(1) as f64;
                let after = usage();
                let per = |x: f64| x / (loops * frames).max(1) as f64;
                println!(
                    "{:17}every frame x{loops}: {all:6.1} ms (best {best:.1}) = {:.3} ms/frame, cpu {:.3}+{:.3} ms/frame, {frames} frames, service now {:.1} MB",
                    "", all / frames.max(1) as f64, per(after[0].0 - before[0].0), per(after[1].0 - before[1].0), after[1].1,
                );
                let bytes = std::sync::Arc::new(again);
                let Some((w, h, _)) = crate::media::streamable(&bytes) else { continue };
                let to = crate::media::within_max((w, h), crate::media::LINKED_MAX);
                let before = usage();
                let (t, mut frames) = (std::time::Instant::now(), 0);
                for _ in 0..loops {
                    let mut source = crate::media::frame_source(&bytes).unwrap();
                    while source.advance().is_some() {
                        std::hint::black_box(source.take((to != (w, h)).then_some(to)));
                        frames += 1;
                    }
                }
                let (all, after) = (t.elapsed().as_secs_f64() * 1000., usage());
                let per = |x: f64| x / frames.max(1) as f64;
                println!(
                    "{:17}decode alone: {:.3} ms/frame, cpu {:.3}+{:.3} ms/frame",
                    "", per(all), per(after[0].0 - before[0].0), per(after[1].0 - before[1].0),
                );
                // At its own pace for six seconds: from its held frames as the chat replays it, then streamed.
                let held = crate::media::decode_as(&bytes, ext, crate::media::LINKED_MAX, false).filter(|_| kind == "held");
                if let Some((i, ..)) = &held {
                    let (n, t) = (i.frame_count(), std::time::Instant::now());
                    for at in (0..n).cycle().take(n * 20) {
                        std::hint::black_box(i.as_bytes(at));
                    }
                    println!("{:17}unpack: {:.3} ms/frame", "", t.elapsed().as_secs_f64() * 50. / n as f64);
                }
                for how in ["held", "streamed"] {
                    let before = usage();
                    let t = std::time::Instant::now();
                    let (mut shown, mut late, mut due) = (0u32, 0u32, Duration::ZERO);
                    let mut pace = |ms: u32| {
                        due += Duration::from_millis(ms.into());
                        std::thread::sleep(due.saturating_sub(t.elapsed()));
                        shown += 1;
                        due < Duration::from_secs(6)
                    };
                    if how == "held" {
                        let Some((i, ..)) = &held else { continue };
                        for at in (0..i.frame_count()).cycle() {
                            std::hint::black_box(i.as_bytes(at));
                            let (n, d) = i.delay(at).numer_denom_ms();
                            if !pace(n / d.max(1)) {
                                break;
                            }
                        }
                    } else {
                        let Some(mut s) = crate::media::Stream::start(bytes.clone(), (w, h), to) else { continue };
                        while pace(s.delay) {
                            match s.frames.try_recv() {
                                Ok((_, delay)) => s.delay = delay,
                                Err(_) => late += 1,
                            }
                        }
                    }
                    let (after, secs) = (usage(), t.elapsed().as_secs_f64() * 10.);
                    println!(
                        "{:17}{how}: cpu {:.2}+{:.2} % of a core, {shown} frames {late} late, footprint {:.1}+{:.1} MB",
                        "", (after[0].0 - before[0].0) / secs, (after[1].0 - before[1].0) / secs, after[0].1, after[1].1,
                    );
                }
            }
        }
    }
    use image::codecs::gif::GifEncoder;
    use image::{Delay, Frame, RgbaImage};

    use std::time::Duration;
    use web_time::Instant;

    const IDLE: Duration = Duration::from_secs(90);

    /// A picture of `mb` megabytes, held as a custom emoji drawn `ago`.
    fn held(media: &mut super::Media, name: &str, mb: u32, ago: Duration) -> std::sync::Arc<gpui::RenderImage> {
        let side = (mb as f64 * 262144.).sqrt() as u32;
        let image = std::sync::Arc::new(gpui::RenderImage::new(vec![Frame::new(RgbaImage::new(side, side))]));
        media.custom.insert(name.into(), super::Custom::Ready(image.clone()));
        media.used.insert((3, name.into()), Instant::now() - ago);
        image
    }

    fn kept(media: &super::Media, names: &[&str]) -> Vec<String> {
        names.iter().filter(|n| media.custom.contains_key(**n)).map(|n| n.to_string()).collect()
    }

    #[test]
    fn animations_claiming_huge_canvases_decode_to_nothing() {
        let mut gif = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut gif, u16::MAX, u16::MAX, &[]).unwrap();
            for _ in 0..2 {
                enc.write_frame(&gif::Frame::from_rgba(1, 1, &mut [255, 0, 0, 255])).unwrap();
            }
        }
        assert!(super::decode(&gif, "gif", (64, 64)).is_none());
        // A small canvas whose frame claims to be huge.
        let mut gif = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut gif, 2, 2, &[]).unwrap();
            for _ in 0..2 {
                enc.write_frame(&gif::Frame::from_rgba(1, 1, &mut [255, 0, 0, 255])).unwrap();
            }
        }
        let at = gif.windows(9).position(|w| w == b"\x2c\0\0\0\0\x01\0\x01\0").unwrap();
        gif[at + 5..at + 9].fill(0xff);
        let _ = super::decode(&gif, "gif", (64, 64));
        let mut webp = b"RIFF\x16\0\0\0WEBPVP8X\x0a\0\0\0\x02\0\0\0".to_vec();
        webp.extend([0xff, 0x3f, 0, 0xff, 0x3f, 0]);
        assert!(super::decode(&webp, "webp", (64, 64)).is_none());
    }

    /// Animated pictures as other people send them: every format's own compositing code, fed
    /// valid files with random bytes changed. `PICFUZZ_ITERS` and `PICFUZZ_SEED` run more.
    #[test]
    fn no_damaged_animation_panics_the_decoder() {
        let mut gif = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut gif, 12, 10, &[]).unwrap();
            for i in 0..3u16 {
                let mut f = gif::Frame::from_rgba_speed(6, 5, &mut vec![(i * 60) as u8; 6 * 5 * 4], 30);
                f.left = i * 2;
                f.top = i;
                f.dispose = [gif::DisposalMethod::Keep, gif::DisposalMethod::Background, gif::DisposalMethod::Previous][i as usize];
                f.delay = 5;
                enc.write_frame(&f).unwrap();
            }
        }
        let mut apng = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut apng, 12, 10);
            enc.set_color(png::ColorType::Rgba);
            enc.set_animated(3, 0).unwrap();
            let mut w = enc.write_header().unwrap();
            for i in 0..3u8 {
                if i > 0 {
                    w.set_frame_dimension(6, 5).unwrap();
                    w.set_frame_position(u32::from(i) * 2, u32::from(i)).unwrap();
                    w.set_dispose_op([png::DisposeOp::None, png::DisposeOp::Background, png::DisposeOp::Previous][i as usize]).unwrap();
                    w.set_blend_op([png::BlendOp::Source, png::BlendOp::Over][i as usize % 2]).unwrap();
                }
                let (fw, fh) = if i == 0 { (12, 10) } else { (6, 5) };
                w.write_image_data(&vec![i * 80; fw * fh * 4]).unwrap();
            }
        }
        let webp = {
            let mut enc = crate::shared::animated_webp::Encoder::new(12, 10, 80.).unwrap();
            for i in 0..3u8 {
                enc.add(&vec![i * 80; 12 * 10 * 4], 50).unwrap();
            }
            enc.finish().unwrap()
        };
        let iters: usize = std::env::var("PICFUZZ_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
        let mut seed: u64 = std::env::var("PICFUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x2545_f491_4f6c_dd1d);
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut failed = Vec::new();
        for i in 0..iters {
            let mut b = [&gif, &apng, &webp][i % 3].clone();
            for _ in 0..1 + next() % 6 {
                let at = (next() % b.len() as u64) as usize;
                match next() % 5 {
                    0 => b[at] = next() as u8,
                    1 => b[at] = 0xff,
                    2 => b[at] = 0,
                    3 => b.truncate(at.max(8)),
                    _ => b[at] ^= 1 << (next() % 8),
                }
            }
            if std::panic::catch_unwind(|| super::decode(&b, "", (64, 64))).is_err() {
                failed.push(b);
                if failed.len() >= 3 {
                    break;
                }
            }
        }
        assert!(failed.is_empty(), "files that panicked: {failed:?}");
    }

    /// Still pictures as other people send them, in every format the viewer opens.
    /// `PICFUZZ_DIR` adds sample files as seeds; `PICFUZZ_OUT` keeps what failed.
    #[test]
    fn no_damaged_still_panics_the_decoder() {
        let (w, h) = (20u32, 14u32);
        let px: Vec<u8> = (0..w * h).flat_map(|i| [(i * 7) as u8, (i * 3) as u8, (i / 2) as u8, 200]).collect();
        let img = image::DynamicImage::ImageRgba8(RgbaImage::from_raw(w, h, px.clone()).unwrap());
        let encoded = |f: image::ImageFormat, img: &image::DynamicImage| {
            let mut out = std::io::Cursor::new(Vec::new());
            img.write_to(&mut out, f).unwrap();
            out.into_inner()
        };
        let rgb = image::DynamicImage::ImageRgb8(img.to_rgb8());
        let mut seeds: Vec<(Vec<u8>, String)> = vec![
            (encoded(image::ImageFormat::Png, &img), "png".into()),
            (encoded(image::ImageFormat::Jpeg, &rgb), "jpg".into()),
            (encoded(image::ImageFormat::Bmp, &img), "bmp".into()),
            (encoded(image::ImageFormat::Tiff, &img), "tiff".into()),
            (encoded(image::ImageFormat::Ico, &img), "ico".into()),
            (encoded(image::ImageFormat::WebP, &img), "webp".into()),
            (crate::jxl::lossless(&px, w, h, true).unwrap(), "jxl".into()),
            (
                br##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="14"><defs><linearGradient id="g"><stop offset="0" stop-color="#f00"/></linearGradient></defs><rect width="20" height="14" fill="url(#g)"/><text x="1" y="9">Hi</text></svg>"##.to_vec(),
                "svg".into(),
            ),
        ];
        if let Ok(dir) = std::env::var("PICFUZZ_DIR") {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let ext = e.path().extension().and_then(|x| x.to_str()).unwrap_or_default().to_ascii_lowercase();
                seeds.push((std::fs::read(e.path()).unwrap(), ext));
            }
        }
        let iters: usize = std::env::var("PICFUZZ_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(160);
        let mut seed: u64 = std::env::var("PICFUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x1234_5678_9abc_def1);
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut failed = Vec::new();
        for i in 0..iters {
            let (mut b, ext) = seeds[i % seeds.len()].clone();
            for _ in 0..1 + next() % 6 {
                let at = (next() % b.len() as u64) as usize;
                match next() % 6 {
                    0 => b[at] = next() as u8,
                    1 => b[at] = 0xff,
                    2 => b[at] = 0,
                    3 => b.truncate(at.max(8)),
                    4 => b[at..].iter_mut().take(4).for_each(|x| *x = 0xff),
                    _ => b[at] ^= 1 << (next() % 8),
                }
            }
            let max = if i % 2 == 0 { (8, 8) } else { (64, 64) };
            let t = Instant::now();
            if std::panic::catch_unwind(|| super::decode(&b, &ext, max)).is_err() || t.elapsed() > Duration::from_secs(5) {
                eprintln!("case {i} ({ext}, {} bytes)", b.len());
                failed.push((ext, b));
                if failed.len() >= 3 {
                    break;
                }
            }
        }
        if let Ok(out) = std::env::var("PICFUZZ_OUT") {
            for (i, (ext, b)) in failed.iter().enumerate() {
                std::fs::write(format!("{out}/bad-{i}.{ext}"), b).unwrap();
            }
        }
        assert!(failed.is_empty(), "{} damaged pictures panicked or stalled", failed.len());
    }

    #[test]
    fn pictures_drawn_from_disk_refuse_huge_canvases() {
        let open = |format, bytes: Vec<u8>| {
            gpui::Image::from_bytes(format, bytes).to_image_data(gpui::SvgRenderer::new(std::sync::Arc::new(())))
        };
        let mut gif = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut gif, 2, 2, &[]).unwrap();
            enc.write_frame(&gif::Frame::from_rgba_speed(2, 2, &mut vec![200; 16], 30)).unwrap();
        }
        assert!(open(gpui::ImageFormat::Gif, gif.clone()).is_ok());
        gif[6..10].fill(0xff);
        assert!(open(gpui::ImageFormat::Gif, gif).is_err(), "a 65535×65535 canvas");
        let png = |w, h| {
            let mut out = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageLuma8(image::GrayImage::new(w, h)).write_to(&mut out, image::ImageFormat::Png).unwrap();
            out.into_inner()
        };
        assert!(open(gpui::ImageFormat::Png, png(64, 64)).is_ok());
        assert!(open(gpui::ImageFormat::Png, png(16_385, 1)).is_err());
        assert!(open(gpui::ImageFormat::Png, png(9_000, 8_000)).is_err(), "72 megapixels, 288 MB as RGBA");
    }

    #[test]
    fn a_gif_composites_as_the_image_crate_does() {
        use super::FrameSource as _;
        use gif::DisposalMethod::*;
        use image::AnimationDecoder as _;
        let (w, h) = (24u16, 16u16);
        let mut bytes = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut bytes, w, h, &[]).unwrap();
            for (i, dispose) in [Keep, Background, Previous, Any, Keep, Previous, Background, Keep, Any].into_iter().enumerate() {
                let (fw, fh) = (8 + i as u16 % 3 * 4, 6 + i as u16 % 2 * 5);
                let mut rgba = vec![0u8; fw as usize * fh as usize * 4];
                for (j, px) in rgba.chunks_exact_mut(4).enumerate() {
                    if (i + j) % 5 != 0 {
                        px.copy_from_slice(&[(i * 30) as u8, (j * 7) as u8, (255 - i * 20) as u8, 255]);
                    }
                }
                let mut f = gif::Frame::from_rgba_speed(fw, fh, &mut rgba, 30);
                f.left = (i as u16 * 3) % (w - fw + 1);
                f.top = (i as u16 * 2) % (h - fh + 1);
                f.dispose = dispose;
                f.delay = i as u16;
                enc.write_frame(&f).unwrap();
            }
        }
        let expect: Vec<_> = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(&bytes)).unwrap().into_frames().map(Result::unwrap).collect();
        assert_eq!(expect.len(), 9);
        let mut gif = super::GifCanvas::new(&bytes).unwrap();
        for (i, e) in expect.iter().enumerate() {
            let (n, d) = e.delay().numer_denom_ms();
            assert_eq!(gif.advance(), Some(n / d), "frame {i}");
            assert_eq!(&gif.take(None), e.buffer(), "frame {i}");
        }
        assert_eq!(gif.advance(), None);
    }

    #[test]
    fn a_clear_index_past_the_palette_keeps_what_is_under_it() {
        use super::FrameSource as _;
        let palette = [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];
        let mut bytes = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut bytes, 8, 8, &palette).unwrap();
            let under = (0..64u8).map(|i| (i / 3) % 4).collect::<Vec<_>>();
            enc.write_frame(&gif::Frame { width: 8, height: 8, buffer: under.into(), ..Default::default() }).unwrap();
            let over = (0..30u8).map(|i| if i % 2 == 0 { 200 } else { 3 }).collect::<Vec<_>>();
            let frame = gif::Frame { left: 1, top: 2, width: 6, height: 5, transparent: Some(200), buffer: over.into(), ..Default::default() };
            enc.write_frame(&frame).unwrap();
        }
        let mut gif = super::GifCanvas::new(&bytes).unwrap();
        gif.advance().unwrap();
        let under = gif.take(None);
        gif.advance().unwrap();
        let shown = gif.take(None);
        for (x, y, px) in shown.enumerate_pixels() {
            let drawn = (1..7).contains(&x) && (2..7).contains(&y) && ((y - 2) * 6 + x - 1) % 2 == 1;
            let want = if drawn { image::Rgba([255; 4]) } else { *under.get_pixel(x, y) };
            assert_eq!(*px, want, "{x},{y}");
        }
    }

    fn pixels(colours: u32, count: usize) -> Vec<u8> {
        let mut seed = 0x2545_F491u32;
        (0..count)
            .flat_map(|i| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                // Every colour at least once, the rest scattered.
                let c = if (i as u32) < colours { i as u32 } else { seed % colours };
                (c.wrapping_mul(0x0101_0101) ^ c.wrapping_mul(0x9E37_79B1)).to_ne_bytes()
            })
            .collect()
    }

    fn frame_of(w: u32, h: u32, bgra: Vec<u8>) -> Frame {
        Frame::from_parts(RgbaImage::from_raw(w, h, bgra).unwrap(), 0, 0, Delay::from_numer_denom_ms(70, 1))
    }

    #[test]
    fn an_indexed_frame_expands_to_exactly_its_pixels() {
        for colours in [1, 2, 255, 256] {
            let bgra = pixels(colours, 97 * 61);
            let f = gpui::IndexedFrame::from_bgra(97, 61, &bgra, Delay::from_numer_denom_ms(40, 1)).expect("fits a palette");
            assert_eq!(f.expand(), bgra, "{colours} colours");
        }
    }

    #[test]
    fn a_packed_still_reads_back_its_pixels_every_time_and_drops_its_first_copy() {
        for alpha in [false, true] {
            let (w, h) = (203u32, 117u32);
            let bgra: Vec<u8> = (0..w * h).flat_map(|i| {
                let (x, y) = (i % w, i / w);
                [(x + y) as u8, (x * 2) as u8, (y * 3) as u8, if alpha { (x / 8 * 8) as u8 } else { 255 }]
            }).collect();
            let image = gpui::RenderImage::from_frames(vec![gpui::pack_still(gpui::ImageFrame::compact(frame_of(w, h, bgra.clone())))].into());
            let first = image.held_bytes();
            for _ in 0..3 {
                assert!(image.as_bytes(0).as_deref() == Some(&bgra[..]), "alpha {alpha}");
            }
            assert!(image.held_bytes() * 2 < first, "{first} bytes, then {}", image.held_bytes());
            assert_eq!(image.delay(0), Delay::from_numer_denom_ms(70, 1));
        }
    }

    #[test]
    fn past_256_colours_a_frame_stays_bgra() {
        let bgra = pixels(257, 64 * 64);
        assert!(gpui::IndexedFrame::from_bgra(64, 64, &bgra, Delay::from_numer_denom_ms(40, 1)).is_none());
        let image = gpui::RenderImage::from_frames(vec![gpui::ImageFrame::compact(frame_of(64, 64, bgra.clone()))].into());
        assert_eq!(image.held_bytes(), bgra.len());
        assert_eq!(image.as_bytes(0).as_deref(), Some(&bgra[..]));
    }

    #[test]
    fn a_compacted_frame_reads_back_its_pixels_from_a_quarter_the_bytes() {
        let bgra = pixels(200, 128 * 128);
        let image = gpui::RenderImage::from_frames(vec![gpui::ImageFrame::compact(frame_of(128, 128, bgra.clone()))].into());
        assert_eq!(image.held_bytes(), 128 * 128 + 200 * 4);
        assert_eq!(image.as_bytes(0).as_deref(), Some(&bgra[..]));
        assert_eq!((image.size(0).width.0, image.size(0).height.0), (128, 128));
        assert_eq!(image.delay(0), Delay::from_numer_denom_ms(70, 1));
    }

    /// Frames of `colours` distinct pixels each, over halves of the canvas kept between frames,
    /// so a composite can hold more colours than any one frame.
    fn halves_gif(w: u16, h: u16, colours: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut bytes, w, h, &[]).unwrap();
            for i in 0..4usize {
                let fw = w / 2;
                let mut rgba = vec![0u8; fw as usize * h as usize * 4];
                for (j, px) in rgba.chunks_exact_mut(4).enumerate() {
                    let c = (j % colours) as u8;
                    if j % 11 != 3 {
                        px.copy_from_slice(&[c, c.wrapping_mul(7).wrapping_add(i as u8 * 50), (i * 60) as u8, 255]);
                    }
                }
                let mut f = gif::Frame::from_rgba_speed(fw, h, &mut rgba, 30);
                f.left = if i % 2 == 0 { 0 } else { fw };
                f.dispose = gif::DisposalMethod::Keep;
                f.delay = 5;
                enc.write_frame(&f).unwrap();
            }
        }
        bytes
    }

    fn composited(bytes: &[u8]) -> Vec<Vec<u8>> {
        use super::FrameSource as _;
        let mut gif = super::GifCanvas::new(bytes).unwrap();
        let mut out = Vec::new();
        while gif.advance().is_some() {
            out.push(super::to_bgra(gif.take(None)).into_raw());
        }
        out
    }

    #[test]
    fn a_frame_written_for_the_compositor_matches_expand_blend_premultiply() {
        let (w, h) = (37usize, 23usize);
        let mut seed = 7u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        let bgra: Vec<u8> = (0..w * h).flat_map(|_| {
            let a = [255, 0, 128, 200][(rnd() % 4) as usize];
            [rnd() % 4 * 70, rnd() % 4 * 80, rnd() % 3 * 100, a]
        }).collect();
        let rect = |x, y, cw, ch| gpui::Bounds { origin: gpui::point(gpui::DevicePixels(x), gpui::DevicePixels(y)), size: gpui::size(gpui::DevicePixels(cw), gpui::DevicePixels(ch)) };
        let covers = vec![
            gpui::MediaCover { rect: rect(0, 0, 37, 5), blend: vec![[20., 30., 40., 0.7]] },
            gpui::MediaCover { rect: rect(3, 2, 10, 15), blend: (0..150).map(|i| [i as f32, 3., 200. - i as f32, 0.25 + i as f32 / 400.]).collect() },
        ];
        let indexed = gpui::IndexedFrame::from_bgra(w as u32, h as u32, &bgra, Delay::from_numer_denom_ms(40, 1)).expect("fits a palette");
        let image = gpui::RenderImage::new(vec![Frame::from_parts(RgbaImage::from_raw(w as u32, h as u32, bgra.clone()).unwrap(), 0, 0, Delay::from_numer_denom_ms(40, 1))]);
        let mut want = bgra.clone();
        for c in &covers {
            c.apply(&mut want, w);
        }
        for p in want.chunks_exact_mut(4) {
            let a = u32::from(p[3]);
            for c in &mut p[..3] {
                *c = ((u32::from(*c) * a + 127) / 255) as u8;
            }
        }
        let stride = w * 4 + 12;
        let expanded = indexed.expand();
        assert_eq!(expanded, bgra);
        for held in [true, false] {
            let mut out = vec![0u8; stride * h];
            if held {
                image.with_media_frame(0, |f| f.write_premultiplied(&covers, w, h, &mut out, stride)).unwrap();
            } else {
                gpui::MediaFrame::Bgra(&bgra).write_premultiplied(&covers, w, h, &mut out, stride);
            }
            for y in 0..h {
                assert_eq!(&out[y * stride..y * stride + w * 4], &want[y * w * 4..(y + 1) * w * 4], "row {y}");
            }
        }
        let held = gpui::RenderImage::from_frames(vec![gpui::ImageFrame::Indexed(indexed)].into());
        let mut out = vec![0u8; stride * h];
        held.with_media_frame(0, |f| f.write_premultiplied(&covers, w, h, &mut out, stride)).unwrap();
        for y in 0..h {
            assert_eq!(&out[y * stride..y * stride + w * 4], &want[y * w * 4..(y + 1) * w * 4], "indexed row {y}");
        }
    }

    #[test]
    fn rows_for_graphics_memory_match_the_frame_written_whole() {
        let (w, h) = (37usize, 9usize);
        let mut seed = 11u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        // Its first rows opaque, the rest not.
        let bgra: Vec<u8> = (0..w * h).flat_map(|i| [rnd() % 4 * 70, rnd() % 4 * 80, rnd() % 3 * 100, if i < w * 4 { 255 } else { rnd() }]).collect();
        let few: Vec<u8> = bgra.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2], p[3] | 0x7f]).collect();
        let bgr: Vec<u8> = bgra.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let indexed = gpui::RenderImage::from_frames(vec![gpui::ImageFrame::Indexed(gpui::IndexedFrame::from_bgra(w as u32, h as u32, &few, Delay::from_numer_denom_ms(40, 1)).expect("fits a palette"))].into());
        let same = |f: gpui::MediaFrame<'_>| {
            let mut want = vec![0u8; w * h * 4];
            f.write_premultiplied(&[], w, h, &mut want, w * 4);
            for bgra in [true, false] {
                let mut rows = 0;
                f.premultiplied_rows(bgra, w, h, |y, row| {
                    let mut want = want[y * w * 4..][..w * 4].to_vec();
                    if !bgra {
                        want.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
                    }
                    assert_eq!(row, want, "row {y}, bgra {bgra}");
                    rows += 1;
                });
                assert_eq!(rows, h);
            }
        };
        same(gpui::MediaFrame::Bgra(&bgra));
        same(gpui::MediaFrame::Bgr(&bgr));
        indexed.with_media_frame(0, same).unwrap();
    }

    #[test]
    fn a_held_animation_shows_exactly_the_pixels_it_composites_to() {
        // Two halves of 200 colours each composite past a palette: packed, they still shrink.
        for (colours, shrinks) in [(40, 3), (200, 2)] {
            let bytes = halves_gif(64, 32, colours);
            let want = composited(&bytes);
            let (image, _, _) = super::decode(&bytes, "gif", (64, 32)).unwrap();
            assert_eq!(image.frame_count(), want.len());
            for (i, w) in want.iter().enumerate() {
                assert_eq!(image.as_bytes(i).as_deref(), Some(&w[..]), "{colours} colours, frame {i}");
            }
            let full = want.iter().map(Vec::len).sum::<usize>();
            assert!(image.held_bytes() * shrinks < full, "{colours} colours: {} of {full} bytes", image.held_bytes());
        }
    }

    #[test]
    fn a_big_picture_off_screen_goes_sooner_than_a_small_one() {
        let mut media = super::Media::default();
        held(&mut media, "small", 1, Duration::from_secs(80));
        held(&mut media, "mid", 4, Duration::from_secs(40));
        held(&mut media, "big", 16, Duration::from_secs(30));
        assert_eq!(media.sweep(IDLE, |_| false).len(), 1);
        assert_eq!(kept(&media, &["small", "mid", "big"]), ["small", "mid"]);
        assert_eq!(super::idle_for(1 << 20, IDLE), IDLE);
        assert_eq!(super::idle_for(4 << 20, IDLE), IDLE / 2);
        assert_eq!(super::idle_for(1 << 30, IDLE), IDLE / 6);
    }

    #[test]
    fn past_the_budget_the_costliest_go_first_and_no_more_than_needed() {
        let mut media = super::Media::default();
        let big: Vec<_> = (2..6).map(|s| format!("big{s}")).collect();
        for (i, name) in big.iter().enumerate() {
            held(&mut media, name, 32, Duration::from_secs(2 + i as u64));
        }
        let small: Vec<_> = (0..20).map(|i| format!("small{i}")).collect();
        for (i, name) in small.iter().enumerate() {
            held(&mut media, name, 1, Duration::from_secs(20 + i as u64));
        }
        assert!(media.decoded_bytes() > crate::tradeoffs::decoded_budget());
        media.custom.insert("loading".into(), super::Custom::Pending);
        media.used.insert((3, "loading".into()), Instant::now() - Duration::from_secs(600));
        assert_eq!(media.sweep(IDLE, |_| false).len(), 3);
        // A 32 MB picture off screen 3 s outweighs a 1 MB one off screen 39 s.
        assert_eq!(kept(&media, &["big2", "big3", "big4", "big5"]), ["big2"]);
        assert!(small.iter().all(|n| media.custom.contains_key(n)));
        assert!(media.decoded_bytes() <= crate::tradeoffs::decoded_budget());
        assert!(matches!(media.custom.get("loading"), Some(super::Custom::Pending)));
    }

    #[test]
    fn what_is_on_screen_or_just_asked_for_stays_over_the_budget() {
        let mut media = super::Media::default();
        let shown = held(&mut media, "shown", 64, Duration::from_secs(300));
        held(&mut media, "asked", 64, Duration::from_millis(200));
        held(&mut media, "gone", 64, Duration::from_secs(4));
        let gone = media.sweep(IDLE, |i| i.id == shown.id);
        assert_eq!(gone.len(), 1);
        assert_eq!(kept(&media, &["shown", "asked", "gone"]), ["shown", "asked"]);
        assert!(!media.pressed(), "a sweep settles the pressure it was called for");
    }

    #[test]
    fn a_text_size_emoji_reuses_a_full_one_held_and_else_asks_for_its_own() {
        let mut media = super::Media::default();
        let full = held(&mut media, "https://e/a.png", 1, Duration::ZERO);
        assert!(matches!(media.custom_small("https://e/a.png"), super::Custom::Ready(i) if i.id == full.id));
        assert!(matches!(media.custom_small("https://e/b.png"), super::Custom::Pending));
        assert_eq!(media.custom_wants, [(format!("https://e/b.png{}", super::SMALL), false, false)]);
        media.land_custom(&format!("https://e/b.png{}", super::SMALL), 0, super::Custom::Missing("gone".into()), false);
        assert!(media.custom_missing("https://e/b.png"));
        assert!(!media.custom_missing("https://e/a.png"));
    }

    #[test]
    fn a_text_box_emoji_is_keyed_and_boxed_by_its_whole_device_pixels() {
        super::set_scale(2.);
        let mut media = super::Media::default();
        assert_eq!(super::text_box(17.25), 17.5);
        assert!(matches!(media.custom_text("https://e/c.png", 17.5), super::Custom::Pending));
        let key = format!("https://e/c.png{}35", super::PX);
        assert_eq!(media.custom_wants, [(key.clone(), false, false)]);
        assert_eq!(super::sized_key(&key), Some(("https://e/c.png", 35)));
        assert_eq!(super::sized_key(&format!("https://e/c.png{}", super::SMALL)), None);
        media.land_custom(&key, 0, super::Custom::Missing("gone".into()), false);
        assert!(media.custom_missing("https://e/c.png"));
        super::set_scale(0.);
        assert_eq!(super::text_box(17.25), 17.25, "before the window draws, boxes stay as laid out");
        assert!(matches!(media.custom_text("https://e/d.png", 17.25), super::Custom::Pending));
        assert_eq!(media.custom_wants.last().unwrap().0, format!("https://e/d.png{}", super::SMALL));
    }

    #[test]
    fn a_failed_emoji_is_asked_for_again_once_failures_are_forgotten() {
        let mut media = super::Media::default();
        media.custom("https://e/a.png", false);
        media.land_custom("https://e/a.png", 0, super::Custom::Missing("HTTP 403".into()), false);
        media.custom_wants.clear();
        assert!(matches!(media.custom("https://e/a.png", false), super::Custom::Missing(_)));
        media.forget_failures();
        assert!(!media.custom_missing("https://e/a.png"));
        assert!(matches!(media.custom("https://e/a.png", false), super::Custom::Pending));
        assert_eq!(media.custom_wants.len(), 1);
    }

    #[test]
    fn a_queued_emoji_nothing_asks_for_since_the_cut_is_dropped_and_asked_again() {
        let mut media = super::Media::default();
        media.custom_text("https://e/a.gif", 28.);
        media.custom_text("https://e/b.gif", 28.);
        let (a, b) = (media.custom_wants[0].0.clone(), media.custom_wants[1].0.clone());
        std::thread::sleep(std::time::Duration::from_millis(2));
        media.cut_custom();
        std::thread::sleep(std::time::Duration::from_millis(2));
        media.custom_text("https://e/a.gif", 28.);
        assert!(!media.custom_stale(&a));
        assert!(media.custom_stale(&b));
        media.drop_custom(&b, false);
        media.custom_wants.clear();
        media.custom_text("https://e/b.gif", 28.);
        assert_eq!(media.custom_wants.len(), 1);
    }

    #[test]
    fn an_exact_decode_fits_the_box_and_keeps_clear_edges_clean() {
        // 100x50: a red bar on clear pixels whose colour is black, as many encoders leave them.
        let mut img = RgbaImage::new(100, 50);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = if (30..70).contains(&x) { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 0, 0]) };
        }
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        for side in [34, 35, 160, 200] {
            let (image, w, h) = super::decode_exact(&png, "png", side).unwrap();
            assert_eq!((w, h), (100, 50));
            let size = image.size(0);
            let want = ((side as f64 / 100. * 50.).round()) as i32;
            assert_eq!((size.width.0, size.height.0), (side as i32, want), "fits {side}");
            // BGRA: wherever the bar shows through, it is red, never darkened toward the clear black.
            let px = image.as_bytes(0).unwrap();
            for p in px.chunks_exact(4).filter(|p| p[3] > 8) {
                assert!(p[2] >= 250 && p[1] <= 4 && p[0] <= 4, "{p:?} at {side}");
            }
        }
    }

    #[test]
    fn an_exact_decode_keeps_every_frame_and_its_time() {
        let mut bytes = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut bytes, 120, 120, &[0, 0, 0, 255, 255, 255]).unwrap();
            for i in 0..4usize {
                let buffer: Vec<u8> = (0..120 * 120).map(|p: usize| ((p + i) % 7 == 0) as u8).collect();
                let delay = 3 + i as u16;
                enc.write_frame(&gif::Frame { width: 120, height: 120, delay, buffer: buffer.into(), ..Default::default() }).unwrap();
            }
        }
        let (image, ..) = super::decode_exact(&bytes, "gif", 34).unwrap();
        assert_eq!(image.frame_count(), 4);
        assert_eq!((image.size(3).width.0, image.size(3).height.0), (34, 34));
        let src = super::decode(&bytes, "gif", (u32::MAX, u32::MAX)).unwrap().0;
        assert!((0..4).all(|i| image.delay(i) == src.delay(i)));
    }

    #[test]
    fn a_decode_scrolled_past_is_stale_but_one_on_a_resting_pane_is_not() {
        let mut media = super::Media::default();
        let key = (1u8, "a".to_string());
        media.used.insert(key.clone(), Instant::now() - Duration::from_secs(30));
        media.asked = Some(Instant::now() - Duration::from_secs(30));
        assert!(!media.stale(&key));
        media.asked = Some(Instant::now());
        assert!(media.stale(&key));
    }

    #[test]
    fn an_animation_is_sniffed_whatever_its_name() {
        let mut gif = Vec::new();
        {
            let mut enc = GifEncoder::new(&mut gif);
            for v in [0u8, 255] {
                let buf = RgbaImage::from_pixel(4, 4, image::Rgba([v, v, v, 255]));
                enc.encode_frame(Frame::from_parts(buf, 0, 0, Delay::from_numer_denom_ms(100, 1))).unwrap();
            }
        }
        let (img, w, h) = super::decode(&gif, "", (64, 64)).unwrap();
        assert_eq!((w, h), (4, 4));
        assert_eq!(img.frame_count(), 2);
        let mut png = Vec::new();
        RgbaImage::new(4, 4).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        assert_eq!(super::decode(&png, "png", (64, 64)).unwrap().0.frame_count(), 1);
    }
}

#[cfg(test)]
mod apng_tests {
    use super::*;

    /// A 4×1 APNG: red everywhere, then green over the left half disposed back to what was
    /// there, then blue over the right half.
    pub(super) fn sample() -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, 4, 1);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_animated(3, 0).unwrap();
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&[255, 0, 0, 255].repeat(4)).unwrap();
            w.set_frame_dimension(2, 1).unwrap();
            w.set_frame_position(0, 0).unwrap();
            w.set_dispose_op(png::DisposeOp::Previous).unwrap();
            w.write_image_data(&[0, 255, 0, 255].repeat(2)).unwrap();
            w.set_frame_position(2, 0).unwrap();
            w.set_dispose_op(png::DisposeOp::None).unwrap();
            w.write_image_data(&[0, 0, 255, 255].repeat(2)).unwrap();
            w.finish().unwrap();
        }
        out
    }

    fn row(f: &Frame) -> Vec<char> {
        f.buffer()
            .pixels()
            .map(|p| match (p[0], p[1], p[2]) {
                (255, 0, 0) => 'R',
                (0, 255, 0) => 'G',
                (0, 0, 255) => 'B',
                _ => '?',
            })
            .collect()
    }

    #[test]
    fn dispose_to_previous_puts_the_region_back() {
        let bytes = sample();
        let mut a = ApngCanvas::new(&bytes).unwrap();
        let (w, h) = a.canvas.dimensions();
        let mut frames = Vec::new();
        while let Some(d) = a.advance() {
            frames.push(Frame::from_parts(a.take(None), 0, 0, image::Delay::from_numer_denom_ms(d, 1)));
        }
        assert_eq!((w, h, frames.len()), (4, 1, 3));
        assert_eq!(row(&frames[0]), "RRRR".chars().collect::<Vec<_>>());
        assert_eq!(row(&frames[1]), "GGRR".chars().collect::<Vec<_>>());
        assert_eq!(row(&frames[2]), "RRBB".chars().collect::<Vec<_>>());
    }
}

#[cfg(test)]
mod budget_tests {
    use super::*;

    /// `count` frames of `w`×`h`, each `delay_cs` hundredths of a second.
    fn gif(w: u16, h: u16, count: usize, delay_cs: u16) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = gif::Encoder::new(&mut out, w, h, &[0, 0, 0, 255, 255, 255]).unwrap();
            enc.set_repeat(gif::Repeat::Infinite).unwrap();
            for i in 0..count {
                let buffer: Vec<u8> = (0..w as usize * h as usize).map(|p| ((p + i) % 7 == 0) as u8).collect();
                let frame = gif::Frame { width: w, height: h, delay: delay_cs, buffer: buffer.into(), ..Default::default() };
                enc.write_frame(&frame).unwrap();
            }
        }
        out
    }

    #[test]
    fn a_small_preview_shrinks_rather_than_drop_frames() {
        let bytes = Arc::new(gif(400, 300, 300, 4));
        let max = preview_max(&bytes, (256, 256), 32);
        assert!(max.0 < 256, "shrunk past the box: {max:?}");
        let (image, _, _) = decode(&bytes, "gif", max).unwrap();
        assert_eq!(image.frame_count(), 300, "no frame dropped");
        let delays: u32 = (0..300).map(|i| image.delay(i).numer_denom_ms().0).sum();
        assert_eq!(delays, 300 * 40, "every frame at its own delay");
        assert_eq!(preview_max(&Arc::new(gif(40, 30, 3, 4)), (256, 256), 32), (256, 256), "one that fits keeps the box");
    }

    #[test]
    fn an_animation_that_fits_is_held_whole_at_its_drawn_size() {
        let bytes = gif(200, 150, 300, 4);
        let Some(Picture::Held(image, w, h)) = decode_or_stream(Arc::new(bytes), "gif", (100, 100), false, (100, 100)) else {
            panic!("a 9 MB animation is held");
        };
        assert_eq!((w, h), (200, 150));
        assert_eq!(image.frame_count(), 300, "no frame dropped");
        assert_eq!((image.size(0).width.0, image.size(0).height.0), (100, 75), "decoded at the drawn size");
    }

    #[test]
    fn an_animation_that_fits_as_palette_indices_is_held_whole() {
        let bytes = gif(200, 150, 300, 4);
        let Some(Picture::Held(image, _, _)) = decode_or_stream(Arc::new(bytes), "gif", (400, 400), false, (400, 400)) else {
            panic!("36 MB of frames as colours is 9 MB as indices: held");
        };
        assert_eq!(image.frame_count(), 300, "no frame dropped");
        assert!(image.held_bytes() <= crate::tradeoffs::animation_budget());
    }

    #[test]
    fn an_over_budget_animation_streams_at_its_drawn_size_and_native_delays() {
        let bytes = gif(400, 300, 300, 4);
        let Some(Picture::Stream(mut s)) = decode_or_stream(Arc::new(bytes), "gif", (800, 800), false, (800, 800)) else {
            panic!("36 MB of frames even as indices stream");
        };
        assert_eq!((s.w, s.h), (400, 300));
        assert_eq!((s.current.size(0).width.0, s.current.size(0).height.0), (400, 300), "never enlarged, never shrunk");
        let mut retired = Vec::new();
        let mut now = web_time::Instant::now();
        assert_eq!(s.tick(now, true, &mut retired), Some(std::time::Duration::from_millis(40)));
        for k in 1..=20 {
            now += std::time::Duration::from_millis(40);
            loop {
                match s.tick(now, true, &mut retired) {
                    Some(d) if retired.len() == k => {
                        assert_eq!(d, std::time::Duration::from_millis(40), "the GIF's own pace");
                        break;
                    }
                    // The decoder is a frame behind: it asks again shortly.
                    Some(d) => std::thread::sleep(d),
                    None => panic!("the stream ended"),
                }
            }
        }
        assert_eq!(retired.len(), 20, "one frame per 40 ms, none skipped");
        assert_eq!(s.tick(now, false, &mut retired), None, "a still window steps nothing");
    }

    #[test]
    fn a_linked_picture_holds_the_pixels_it_shows_and_follows_the_window() {
        let mut bytes = Vec::new();
        image::RgbImage::from_fn(2000, 1000, |x, y| image::Rgb([x as u8, y as u8, 9]))
            .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
            .unwrap();
        let url = "https://example.com/a.png".to_string();
        let settle = |m: &mut super::Media| m.view.1 = m.view.1.and_then(|at| at.checked_sub(std::time::Duration::from_secs(5)));
        let decode_again = |m: &mut super::Media| {
            let asked = std::mem::take(&mut m.linked_wants);
            if !asked.is_empty() {
                let boxes = m.boxes[&url].clone();
                m.resize_ended(&(2, url.clone()));
                m.land_linked(url.clone(), decode_linked(bytes.clone(), "png", &boxes));
            }
            asked.len()
        };
        let held = |m: &mut super::Media, shown| match m.linked(&url, shown) {
            Linked::Ready { image, w, h } => (super::held_size(&image), (w, h)),
            _ => panic!("ready"),
        };
        super::set_scale(2.);
        let mut m = super::Media::default();
        m.set_view(2000, 2.);
        assert!(matches!(m.linked(&url, Shown::whole(300., 300.)), Linked::Loading(_)));
        assert_eq!(decode_again(&mut m), 1);
        assert_eq!(held(&mut m, Shown::whole(300., 300.)), ((600, 300), (2000, 1000)), "its own size is still told");
        // Shown larger beside it, both draw one decode, and the smaller asks for nothing.
        settle(&mut m);
        assert_eq!(held(&mut m, Shown::filling(200., 200.)).0, (600, 300), "shown as it was meanwhile");
        assert_eq!(decode_again(&mut m), 1);
        assert_eq!(held(&mut m, Shown::whole(300., 300.)).0, (800, 400));
        assert_eq!(decode_again(&mut m), 0);
        // A narrower window decodes it smaller, once the window has kept its size.
        m.set_view(1000, 2.);
        held(&mut m, Shown::whole(100., 300.));
        assert_eq!(decode_again(&mut m), 0);
        settle(&mut m);
        held(&mut m, Shown::whole(100., 300.));
        assert_eq!(decode_again(&mut m), 1);
        assert_eq!(held(&mut m, Shown::whole(100., 300.)).0, (200, 100));
        // Never enlarged.
        held(&mut m, Shown::whole(5000., 5000.));
        decode_again(&mut m);
        assert_eq!(held(&mut m, Shown::whole(5000., 5000.)).0, (2000, 1000));
        assert_eq!(decode_again(&mut m), 0);
        super::set_scale(0.);
    }

    #[test]
    fn a_linked_animation_over_budget_streams_every_frame_and_restarts_when_seen_again() {
        let bytes = gif(400, 300, 300, 4);
        let (held, _, _) = decode(&bytes, "gif", LINKED_MAX).unwrap();
        assert!(held.held_bytes() <= crate::tradeoffs::animation_budget());
        let mut m = super::Media::default();
        let url = "https://example.com/a.gif".to_string();
        m.land_linked(url.clone(), decode_linked(bytes, "gif", &[]));
        assert!(matches!(m.linked(&url, Shown::whole(2000., 2000.)), Linked::Ready { w: 400, h: 300, .. }));
        let live = m.live_of(&url).expect("plays from its bytes");
        let first = live.borrow().clone();
        let until = web_time::Instant::now() + std::time::Duration::from_secs(2);
        while Arc::ptr_eq(&first, &live.borrow()) && web_time::Instant::now() < until {
            let wait = m.tick_streams(true).unwrap_or(std::time::Duration::from_millis(4));
            std::thread::sleep(wait);
        }
        assert!(!Arc::ptr_eq(&first, &live.borrow()), "the live picture steps");
        assert_eq!(m.stream_retired.len(), 1, "one frame at a time");

        m.streams.get_mut(&url).unwrap().seen -= STREAM_UNSEEN * 2;
        m.tick_streams(true);
        assert!(m.live_of(&url).is_none(), "let go off screen");
        assert!(matches!(m.linked(&url, Shown::whole(2000., 2000.)), Linked::Ready { .. }), "its last frame stays in place");
        assert_eq!(m.linked_wants, vec![url.clone()], "and it starts again from its bytes");
        m.linked(&url, Shown::whole(2000., 2000.));
        assert_eq!(m.linked_wants.len(), 1, "once");
    }

    #[test]
    fn an_over_budget_apng_streams_too() {
        let (w, h, count) = (400u32, 300u32, 300u32);
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_animated(count, 0).unwrap();
            enc.set_frame_delay(1, 25).unwrap();
            let mut wr = enc.write_header().unwrap();
            for i in 0..count {
                let px: Vec<u8> = (0..w * h).flat_map(|p| [((p + i) % 251) as u8, 0, 0, 255]).collect();
                wr.write_image_data(&px).unwrap();
            }
            wr.finish().unwrap();
        }
        let Some(Picture::Stream(s)) = decode_or_stream(Arc::new(out), "png", (400, 400), false, (400, 400)) else {
            panic!("144 MB of APNG frames at the drawn size stream");
        };
        assert_eq!((s.w, s.h), (400, 300));
        assert_eq!(s.delay, 40, "its own 1/25 s");
    }

    /// Steps `s` through `n` frames at their own pace, returning each frame's delay.
    fn play(s: &mut Stream, n: usize) -> Vec<u32> {
        let mut retired = Vec::new();
        let mut now = web_time::Instant::now();
        let mut delays = vec![s.delay];
        s.tick(now, true, &mut retired);
        while retired.len() < n {
            now += std::time::Duration::from_millis(s.delay.into());
            let before = retired.len();
            while retired.len() == before {
                if s.tick(now, true, &mut retired) == Some(std::time::Duration::from_millis(4)) {
                    std::thread::sleep(std::time::Duration::from_millis(4));
                }
            }
            delays.push(s.delay);
        }
        delays
    }

    #[cfg(feature = "video")]
    #[test]
    fn a_heif_sequence_streams_every_frame_at_its_rate() {
        let bytes = std::fs::read(format!("{}/reference/media/sequence.heics", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let mut s = Stream::start(Arc::new(bytes), (64, 48), (64, 48)).expect("a sequence streams");
        assert_eq!((s.current.size(0).width.0, s.current.size(0).height.0), (64, 48));
        // Two passes: the end starts it over, every frame 100 ms.
        assert_eq!(play(&mut s, 12), vec![100; 13]);
    }

    #[test]
    fn a_streamed_apng_draws_what_the_held_one_does() {
        let bytes = Arc::new(apng_tests::sample());
        let mut s = Stream::start(bytes.clone(), (4, 1), (4, 1)).expect("an APNG streams");
        let mut held = ApngCanvas::new(&bytes).unwrap();
        for _ in 0..3 {
            held.advance().unwrap();
            let want = to_bgra(held.take(None));
            let mut retired = Vec::new();
            assert_eq!(s.current.as_bytes(0).unwrap(), &*want);
            let now = web_time::Instant::now() + std::time::Duration::from_secs(60);
            s.due = Some(now - std::time::Duration::from_millis(1));
            while retired.is_empty() {
                s.tick(now, true, &mut retired);
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
}

#[cfg(test)]
mod jpeg_tests {
    use super::*;
    use image::codecs::jpeg::JpegEncoder;
    use image::{ImageEncoder, RgbImage, RgbaImage};

    /// A smooth photo-like JPEG, with an EXIF orientation when given.
    fn jpeg(w: u32, h: u32, orientation: Option<u8>) -> Vec<u8> {
        encoded(w, h, orientation, false)
    }

    fn encoded(w: u32, h: u32, orientation: Option<u8>, grey: bool) -> Vec<u8> {
        let img = RgbImage::from_fn(w, h, |x, y| {
            image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, ((x + y) * 127 / (w + h)) as u8])
        });
        let (raw, kind) = if grey {
            (DynamicImage::ImageRgb8(img).into_luma8().into_raw(), image::ExtendedColorType::L8)
        } else {
            (img.into_raw(), image::ExtendedColorType::Rgb8)
        };
        let mut out = Vec::new();
        let mut enc = JpegEncoder::new_with_quality(&mut out, 90);
        if let Some(o) = orientation {
            let exif = [
                b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, o, 0, 0, 0, 0, 0, 0,
            ];
            enc.set_exif_metadata(exif.to_vec()).unwrap();
        }
        enc.write_image(&raw, w, h, kind).unwrap();
        out
    }

    /// What `decode` gave before it decoded JPEGs scaled: the full picture, then resized.
    fn full(bytes: &[u8], max: (u32, u32)) -> (RgbaImage, u32, u32) {
        let mut dec = ImageReader::new(Cursor::new(bytes)).with_guessed_format().unwrap().into_decoder().unwrap();
        let o = dec.orientation().unwrap();
        let mut img = DynamicImage::from_decoder(dec).unwrap();
        img.apply_orientation(o);
        let (w, h) = (img.width(), img.height());
        (img.resize(max.0, max.1, FilterType::CatmullRom).into_rgba8(), w, h)
    }

    fn mean_diff(a: &[u8], b: &[u8]) -> f64 {
        a.iter().zip(b).map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as f64).sum::<f64>() / a.len() as f64
    }

    #[test]
    fn a_jpeg_decodes_scaled_to_the_same_size_and_look() {
        for (w, h, o, max) in [(1600, 1200, None, (400, 400)), (1600, 1200, Some(6), (300, 500)), (999, 333, Some(3), (120, 90))] {
            let bytes = jpeg(w, h, o);
            let (want, fw, fh) = full(&bytes, max);
            let (got, gw, gh) = decode(&bytes, "jpg", max).unwrap();
            assert_eq!((gw, gh), (fw, fh), "natural size");
            let size = got.size(0);
            assert_eq!((size.width.0 as u32, size.height.0 as u32), want.dimensions(), "{w}x{h} {o:?}");
            let mut want = want.into_raw();
            for p in want.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            let d = mean_diff(&got.as_bytes(0).unwrap(), &want);
            assert!(d < 3., "{w}x{h} {o:?}: mean difference {d}");
        }
    }

    // The JPEG path before rows went straight to their upright place, as it shipped.
    fn old_decode_jpeg_scaled(
        bytes: &[u8],
        need: impl FnOnce(u32, u32) -> (u32, u32),
    ) -> Option<(image::RgbaImage, u32, u32)> {
        use image::metadata::Orientation;
        let mut dec = jpeg_decoder::Decoder::new(bytes);
        dec.read_info().ok()?;
        let info = dec.info()?;
        let (w, h) = (info.width as u32, info.height as u32);
        // The image crate's allocation limit, which this decoder lacks: a progressive file keeps
        // coefficients for every pixel the header claims.
        if u64::from(w) * u64::from(h) * 4 > 512 << 20 {
            return None;
        }
        let orientation = dec
            .exif_data()
            .and_then(Orientation::from_exif_chunk)
            .unwrap_or(Orientation::NoTransforms);
        let turned = matches!(
            orientation,
            Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipH | Orientation::Rotate270FlipH
        );
        let (uw, uh) = if turned { (h, w) } else { (w, h) };
        let (nw, nh) = need(uw, uh);
        let (rw, rh) = if turned { (nh, nw) } else { (nw, nh) };
        let scaled = |len: u32, s: u32| (len * s - 1) / 8 + 1;
        let s = [1u32, 2, 4, 8].into_iter().find(|&s| scaled(w, s) >= rw && scaled(h, s) >= rh)?;
        let (sw, sh) = dec.scale(scaled(w, s) as u16, scaled(h, s) as u16).ok()?;
        let (sw, sh) = (sw as u32, sh as u32);
        if sw < rw || sh < rh {
            return None;
        }
        let px = dec.decode().ok()?;
        let mut rgba = Vec::with_capacity(sw as usize * sh as usize * 4);
        match info.pixel_format {
            jpeg_decoder::PixelFormat::RGB24 => {
                for p in px.chunks_exact(3) {
                    rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
                }
            }
            jpeg_decoder::PixelFormat::L8 => {
                for &l in &px {
                    rgba.extend_from_slice(&[l, l, l, 255]);
                }
            }
            _ => return None,
        }
        drop(px);
        let mut img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(sw, sh, rgba)?);
        img.apply_orientation(orientation);
        Some((img.into_rgba8(), uw, uh))
    }

    fn old_jpeg_fitted(bytes: &[u8], max: u32, square: bool) -> Option<image::Frame> {
        let mut target = None;
        let (img, w, h) = old_decode_jpeg_scaled(bytes, |w, h| {
            let (cw, ch) = if square { (w.min(h), w.min(h)) } else { (w, h) };
            if (cw == w && ch == h && w.max(h) <= max) || max == 0 || cw == 0 {
                return (w, h);
            }
            let scale = (max as f64 / cw.max(ch) as f64).min(1.);
            let (nw, nh) = (
                ((cw as f64 * scale).round() as u32).max(1),
                ((ch as f64 * scale).round() as u32).max(1),
            );
            target = Some((nw, nh));
            (
                (w as f64 * nw as f64 / cw as f64).ceil() as u32,
                (h as f64 * nh as f64 / ch as f64).ceil() as u32,
            )
        })?;
        let (nw, nh) = target?;
        let (sw, sh) = img.dimensions();
        let k = sw as f64 / w as f64;
        let (cw, ch) = if square { (w.min(h), w.min(h)) } else { (w, h) };
        let (cw, ch) = (((cw as f64 * k).round() as u32).clamp(1, sw), ((ch as f64 * k).round() as u32).clamp(1, sh));
        let cut = if (cw, ch) == (sw, sh) {
            img
        } else {
            image::imageops::crop_imm(&img, (sw - cw) / 2, (sh - ch) / 2, cw, ch).to_image()
        };
        let mut buffer = if (cw, ch) == (nw, nh) { cut } else { gpui::resize_premultiplied(cut, nw, nh) };
        for p in buffer.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        Some(image::Frame::new(buffer))
    }

    #[test]
    fn rows_written_upright_match_the_copies_they_replaced() {
        for o in 1..=8u8 {
            for (w, h, grey) in [(1600, 1200, false), (333, 999, false), (97, 65, false), (333, 999, true)] {
                let bytes = encoded(w, h, Some(o), grey);
                for square in [false, true] {
                    for max in [(w.min(h) / 5).max(2), w.max(h) / 3] {
                        let f = gpui::jpeg_fitted(&bytes, gpui::Fit::side(max, square)).map(|f| f.into_buffer());
                        let want = old_jpeg_fitted(&bytes, max, square).map(|f| f.into_buffer());
                        assert!(alike(f, want, o), "{w}x{h} orientation {o} square {square} max {max}");
                    }
                }
                let need = |w: u32, h: u32| (w / 3, h / 7);
                let got = gpui::decode_jpeg_scaled(&bytes, need);
                assert!(got == old_decode_jpeg_scaled(&bytes, need), "{w}x{h} orientation {o}");
                assert!(got.is_some());
            }
        }
    }

    // Scaled upright in one pass, or as decoded and then turned: a flip or turn may round one
    // level apart where the filter's sums run in another order.
    fn alike(a: Option<image::RgbaImage>, b: Option<image::RgbaImage>, orientation: u8) -> bool {
        match (a, b) {
            (Some(a), Some(b)) if orientation != 1 => {
                a.dimensions() == b.dimensions() && a.iter().zip(b.iter()).all(|(x, y)| x.abs_diff(*y) <= 1)
            }
            (a, b) => a == b,
        }
    }

    #[test]
    fn photos_scaled_as_they_decode_match_a_scale_after() {
        for o in 1..=8u8 {
            for (w, h, grey) in [(1600, 1200, false), (333, 999, false), (97, 65, false), (333, 999, true)] {
                let bytes = encoded(w, h, Some(o), grey);
                for max in [(w / 5, h / 5), (w / 3, h), (w * 2, h / 2), (17, 2000)] {
                    let got = decode(&bytes, "jpg", max).map(|(img, ..)| {
                        let s = img.size(0);
                        let mut px = img.as_bytes(0).unwrap().to_vec();
                        for p in px.chunks_exact_mut(4) {
                            p.swap(0, 2);
                        }
                        image::RgbaImage::from_raw(s.width.0 as u32, s.height.0 as u32, px).unwrap()
                    });
                    let mut target = None;
                    let want = old_decode_jpeg_scaled(&bytes, |w, h| {
                        let r = (max.0 as f64 / w as f64).min(max.1 as f64 / h as f64);
                        let t = (((w as f64 * r).round() as u32).max(1), ((h as f64 * r).round() as u32).max(1));
                        target = Some(t);
                        t
                    })
                    .map(|(img, ..)| {
                        let (tw, th) = target.unwrap();
                        gpui::resample(&img, tw, th, FilterType::CatmullRom)
                    });
                    assert!(alike(got, want, o), "{w}x{h} orientation {o} into {max:?}");
                }
            }
        }
    }

    fn png_of(w: u32, h: u32, colour: png::ColorType, depth: png::BitDepth, trns: bool) -> Vec<u8> {
        let mut seed = w * 31 + h;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let channels = match colour {
            png::ColorType::Grayscale | png::ColorType::Indexed => 1,
            png::ColorType::GrayscaleAlpha => 2,
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
        };
        let bits = depth as usize;
        let row = (w as usize * channels * bits).div_ceil(8);
        // Smooth enough to read as a picture, with noise in the low bits.
        let data: Vec<u8> = (0..h as usize)
            .flat_map(|y| (0..row).map(move |x| (x * 3 + y * 5) as u8))
            .map(|v| v ^ (next() as u8 & 7))
            .collect();
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(colour);
        enc.set_depth(depth);
        if colour == png::ColorType::Indexed {
            let n = 1usize << bits;
            enc.set_palette((0..n * 3).map(|i| (i * 37) as u8).collect::<Vec<_>>());
            if trns {
                enc.set_trns((0..n).map(|i| (i * 91) as u8).collect::<Vec<_>>());
            }
        } else if trns && colour == png::ColorType::Rgb {
            enc.set_trns(vec![0, 3, 0, 6, 0, 9]);
        }
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&data).unwrap();
        drop(wr);
        out
    }

    #[test]
    fn pngs_decoded_a_row_at_a_time_match_the_whole_decode() {
        use png::{BitDepth as B, ColorType as T};
        let kinds = [
            (T::Rgba, B::Eight, false),
            (T::Rgb, B::Eight, false),
            (T::Rgb, B::Eight, true),
            (T::Grayscale, B::Eight, false),
            (T::Grayscale, B::Two, false),
            (T::GrayscaleAlpha, B::Eight, false),
            (T::Indexed, B::Eight, false),
            (T::Indexed, B::Four, true),
        ];
        for (colour, depth, trns) in kinds {
            for (w, h) in [(333, 199), (97, 65), (1, 40)] {
                let bytes = png_of(w, h, colour, depth, trns);
                for max in [(w, h), (w / 3 + 1, h), (w * 2, h / 4 + 1), (5000, 5000)] {
                    let got = png_into(&bytes, max).map(|(img, ..)| img.into_raw());
                    let img = image::load_from_memory(&bytes).unwrap();
                    let img = if w > max.0 || h > max.1 {
                        gpui::resample_within(&img, max.0, max.1, FilterType::CatmullRom)
                    } else {
                        img
                    };
                    let want = to_bgra(img.into_rgba8()).into_raw();
                    assert!(got.as_ref() == Some(&want), "{colour:?} {depth:?} trns {trns} {w}x{h} into {max:?}");
                }
            }
        }
        // The header's interlace byte set, its CRC redone: refused before any data is read.
        let mut interlaced = png_of(8, 8, T::Grayscale, B::Eight, false);
        interlaced[28] = 1;
        let crc = interlaced[12..29].iter().fold(!0u32, |c, &b| {
            (0..8).fold(c ^ u32::from(b), |c, _| if c & 1 == 1 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 })
        });
        interlaced[29..33].copy_from_slice(&(!crc).to_be_bytes());
        assert!(png::Decoder::new(Cursor::new(&interlaced[..])).read_info().unwrap().info().interlaced);
        assert!(png_into(&interlaced, (4, 4)).is_none());
        assert!(png_into(&png_of(9, 9, T::Rgb, B::Sixteen, false), (4, 4)).is_none());
        let mut cut = png_of(97, 65, T::Rgb, B::Eight, false);
        cut.truncate(cut.len() / 2);
        assert!(png_into(&cut, (40, 40)).is_none());
    }

    #[test]
    fn rows_fed_one_at_a_time_match_the_whole_picture() {
        let mut seed = 0x9e37_79b9u32;
        for (w, h, nw, nh) in [(97, 65, 31, 20), (31, 20, 97, 65), (640, 480, 100, 75), (5, 300, 3, 7), (1, 1, 4, 4), (300, 2, 299, 1)] {
            let px: Vec<u8> = (0..w * h * 3)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    seed as u8
                })
                .collect();
            let img = image::RgbImage::from_raw(w, h, px).unwrap();
            for filter in [FilterType::Triangle, FilterType::CatmullRom] {
                let want = gpui::resample(&img, nw, nh, filter).into_raw();
                let mut got = vec![0u8; want.len()];
                let mut rows = gpui::Rows::<3>::new(w, h, nw, nh, filter).unwrap();
                let line = nw as usize * 3;
                for (y, row) in img.as_raw().chunks_exact(w as usize * 3).enumerate() {
                    rows.push(y, row, |r, o| got[r * line..][..line].copy_from_slice(o));
                }
                assert!(got == want, "{w}x{h} into {nw}x{nh} {filter:?}");
            }
        }
    }

    #[test]
    fn tiles_from_any_thread_in_any_order_match_the_whole_picture() {
        type Tile = ((usize, usize), (usize, usize), Vec<u8>);
        let mut seed = 0x9e37_79b9u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize
        };
        for (w, h, nw, nh) in [(97, 65, 31, 20), (31, 20, 97, 65), (640, 480, 100, 75), (640, 480, 3, 2), (5, 300, 3, 7), (1, 1, 4, 4), (300, 2, 299, 1)] {
            let px: Vec<u8> = (0..w * h * 3).map(|_| next() as u8).collect();
            let img = image::RgbImage::from_raw(w, h, px).unwrap();
            let want = DynamicImage::ImageRgb8(gpui::resample(&img, nw, nh, FilterType::CatmullRom)).into_rgba8().into_raw();
            for around in [1, 7, 64] {
                // Bands of uneven height, each cut at its own places.
                let (mut tiles, mut y) = (Vec::<Tile>::new(), 0);
                while y < h as usize {
                    let (high, mut x) = ((1 + next() % (2 * around)).min(h as usize - y), 0);
                    while x < w as usize {
                        let wide = (1 + next() % (2 * around)).min(w as usize - x);
                        let row = |y: usize| &img.as_raw()[(y * w as usize + x) * 3..][..wide * 3];
                        tiles.push(((x * 3, y), (wide * 3, high), (y..y + high).flat_map(row).copied().collect()));
                        x += wide;
                    }
                    y += high;
                }
                for i in (1..tiles.len()).rev() {
                    tiles.swap(i, next() % (i + 1));
                }
                let shrink = |tiles: &[Tile]| {
                    let mut out = vec![0u8; want.len()];
                    let all = gpui::Tiles::<3>::new((w, h), (nw, nh), FilterType::CatmullRom, &mut out).unwrap();
                    std::thread::scope(|s| {
                        for some in tiles.chunks(tiles.len().div_ceil(4)) {
                            // SAFETY: the tiles are cut from one picture, side by side.
                            s.spawn(|| some.iter().for_each(|(at, size, t)| drop(unsafe { all.put(*at, *size, t.clone()) })));
                        }
                    });
                    let whole = all.whole();
                    drop(all);
                    whole.then_some(out)
                };
                assert!(shrink(&tiles).as_ref() == Some(&want), "{w}x{h} into {nw}x{nh}, tiles around {around}");
                if tiles.len() > 1 {
                    assert!(shrink(&tiles[1..]).is_none(), "one missing");
                }
                let all = gpui::Tiles::<3>::new((w, h), (nw, nh), FilterType::CatmullRom, &mut vec![0; want.len()]).map(|all| {
                    // SAFETY: one at a time.
                    tiles.iter().chain(&tiles[..1]).for_each(|(at, size, t)| drop(unsafe { all.put(*at, *size, t.clone()) }));
                    all.whole()
                });
                assert_eq!(all, Some(false), "one twice");
            }
        }
    }

    #[test]
    fn a_fitted_jpeg_comes_out_at_the_fitted_size() {
        let bytes = jpeg(1600, 1200, Some(6));
        // Decoded at a quarter, never the full 1600 by 1200, and turned upright.
        let (img, w, h) = gpui::decode_jpeg_scaled(&bytes, |_, _| (300, 400)).unwrap();
        assert_eq!((img.dimensions(), w, h), ((300, 400), 1200, 1600));
        // Upright it's 1200 by 1600.
        let f = gpui::jpeg_fitted(&bytes, gpui::Fit::side(100, false)).unwrap();
        assert_eq!(f.buffer().dimensions(), (75, 100));
        let f = gpui::jpeg_fitted(&bytes, gpui::Fit::side(64, true)).unwrap();
        assert_eq!(f.buffer().dimensions(), (64, 64));
        // Small enough already: decoded whole, as it is.
        let f = gpui::jpeg_fitted(&jpeg(80, 60, None), gpui::Fit::side(100, false)).unwrap();
        assert_eq!(f.buffer().dimensions(), (80, 60));
    }
}

/// Decoded size of every frame of `image`.
/// How long an entry of `bytes` is kept off screen: `idle` at [`IDLE_AT`] or less, shrinking
/// with the square root of its size, to a sixth of it.
fn idle_for(bytes: usize, idle: std::time::Duration) -> std::time::Duration {
    let s = (IDLE_AT as f64 / bytes.max(1) as f64).sqrt().clamp(1. / 6., 1.);
    idle.mul_f64(s)
}

pub fn image_bytes(image: &RenderImage) -> usize {
    image.held_bytes()
}

#[cfg(test)]
mod resample_tests {
    use image::imageops::{self, FilterType};
    use image::{ImageBuffer, Luma, Pixel, Rgb, Rgba};

    fn noise<P: Pixel<Subpixel = u8> + 'static>(w: u32, h: u32, seed: u64) -> ImageBuffer<P, Vec<u8>> {
        let mut s = seed | 1;
        let raw = (0..w as usize * h as usize * P::CHANNEL_COUNT as usize)
            .map(|i| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                // Half noise, half smooth ramps: rounding ties show up on flat areas.
                if (i / 97) % 2 == 0 { s as u8 } else { (i % 256) as u8 }
            })
            .collect();
        ImageBuffer::from_raw(w, h, raw).unwrap()
    }

    fn same<P: Pixel<Subpixel = u8> + 'static>(w: u32, h: u32, nw: u32, nh: u32, f: FilterType) {
        let img = noise::<P>(w, h, (w * 31 + h * 7 + nw) as u64);
        let ours = gpui::resample(&img, nw, nh, f);
        let theirs = imageops::resize(&img, nw, nh, f);
        assert_eq!(ours.dimensions(), theirs.dimensions());
        assert!(ours.as_raw() == theirs.as_raw(), "{w}x{h} -> {nw}x{nh} {f:?} {}ch", P::CHANNEL_COUNT);
    }

    #[test]
    fn the_streamed_resize_matches_the_image_crate_to_the_bit() {
        let sizes = [
            (640, 480, 160, 120),
            (1008, 756, 600, 450),
            (333, 777, 101, 37),
            (64, 64, 63, 65),
            (7, 5, 40, 29),
            (1, 1, 9, 4),
            (500, 1, 13, 1),
            (1, 300, 1, 2),
            (32, 32, 1, 1),
        ];
        for (w, h, nw, nh) in sizes {
            for f in [FilterType::Triangle, FilterType::CatmullRom] {
                same::<Rgba<u8>>(w, h, nw, nh, f);
                same::<Rgb<u8>>(w, h, nw, nh, f);
                same::<Luma<u8>>(w, h, nw, nh, f);
            }
        }
    }
}

#[cfg(test)]
mod swap_tests {
    #[test]
    fn swap_red_blue_matches_the_byte_swap_at_every_offset_and_length() {
        let src: Vec<u8> = (0..4099u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        for off in 0..8 {
            for len in [0, 4, 8, 12, 64, 1020, 4084] {
                let len = len.min(src.len() - off) / 4 * 4;
                let mut want = src[off..off + len].to_vec();
                for px in want.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
                let mut buf = src.clone();
                super::swap_red_blue(&mut buf[off..off + len]);
                assert_eq!(&buf[off..off + len], &want[..], "offset {off}, length {len}");
                assert_eq!(&buf[..off], &src[..off]);
                assert_eq!(&buf[off + len..], &src[off + len..]);
            }
        }
    }
}

#[cfg(test)]
mod packed_tests {
    use std::time::Duration;

    use gpui::{ImageFrame, RenderImage};
    use image::{Delay, Frame, RgbaImage};

    fn noise(seed: &mut u32) -> u8 {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (*seed >> 24) as u8
    }

    /// A moving gradient with a little noise; `alpha` clears a border.
    fn clip(w: u32, h: u32, n: u32, alpha: bool, rough: u8) -> Vec<Vec<u8>> {
        let mut seed = 7;
        (0..n)
            .map(|t| {
                (0..w * h)
                    .flat_map(|p| {
                        let (x, y) = (p % w, p / w);
                        let k = if rough == 0 { 0 } else { noise(&mut seed) % rough };
                        let a = if alpha && (x < 3 || y < 2) { 0 } else { 255 - if alpha { (x % 5) as u8 } else { 0 } };
                        [(x + t) as u8 ^ k, (y * 2 + t) as u8, (x + y) as u8 ^ k, a]
                    })
                    .collect()
            })
            .collect()
    }

    fn frames(px: &[Vec<u8>], w: u32, h: u32) -> Vec<ImageFrame> {
        px.iter()
            .enumerate()
            .map(|(i, p)| {
                let buf = RgbaImage::from_raw(w, h, p.clone()).unwrap();
                ImageFrame::compact(Frame::from_parts(buf, 0, 0, Delay::from_numer_denom_ms(20 + i as u32, 1)))
            })
            .collect()
    }

    fn layer(image: &RenderImage, i: usize, w: u32, h: u32) -> Vec<u8> {
        let mut out = vec![0; (w * h * 4) as usize];
        image.with_media_frame(i, |f| f.write_premultiplied(&[], w as usize, h as usize, &mut out, w as usize * 4)).unwrap();
        out
    }

    #[test]
    fn packed_frames_unpack_exactly_in_any_order() {
        for (w, h, n, alpha, rough) in [(160, 160, 20, false, 4), (44, 44, 17, true, 3), (33, 7, 9, true, 0), (64, 5, 30, false, 8), (17, 40, 8, false, 3)] {
            let px = clip(w, h, n, alpha, rough);
            let plain = RenderImage::from_frames(frames(&px, w, h).into());
            let packed = RenderImage::animation(frames(&px, w, h));
            assert!(packed.held_bytes() < plain.held_bytes(), "{w}x{h} packs");
            let order = (0..n).chain((0..n).rev()).chain((0..60).map(|i| i * 7 % n)).chain([0, 0, n - 1]);
            for i in order.map(|i| i as usize) {
                assert_eq!(packed.as_bytes(i).as_deref(), Some(&px[i][..]), "{w}x{h} frame {i}");
                if i % 5 == 0 {
                    gpui::rest_packed(Duration::ZERO);
                }
                assert_eq!(layer(&packed, i, w, h), layer(&plain, i, w, h), "{w}x{h} frame {i} on a layer");
                assert_eq!(packed.delay(i), plain.delay(i));
            }
            assert_eq!(packed.ink(), plain.ink());
            assert_eq!(packed.is_opaque(), plain.is_opaque());
            for (x0, y0, x1, y1) in [(0, 0, 3, 9), (0, 0, 4, 1), (3, 2, 4, 3), (0, 0, 99, 2), (5, 5, 5, 9)] {
                assert_eq!(packed.clear_in(x0, y0, x1, y1), plain.clear_in(x0, y0, x1, y1), "{w}x{h} {x0},{y0} {x1},{y1}");
            }
        }
    }

    #[test]
    fn frames_that_would_not_shrink_stay_as_they_are() {
        let mut seed = 3;
        let wild: Vec<Vec<u8>> = (0..12).map(|_| (0..64 * 64).flat_map(|_| [noise(&mut seed), noise(&mut seed), noise(&mut seed), 255]).collect()).collect();
        assert!(gpui::pack_frames(frames(&wild, 64, 64)).iter().all(|f| matches!(f, ImageFrame::Bgr(_))));
    }

    #[test]
    fn a_frame_taken_out_of_its_strip_is_unchanged() {
        let px = clip(40, 30, 10, true, 2);
        let out: Vec<ImageFrame> = gpui::pack_frames(frames(&px, 40, 30)).into_iter().map(ImageFrame::repack).collect();
        assert!(!out.iter().any(|f| matches!(f, ImageFrame::Packed(_))));
        let image = RenderImage::from_frames(out.into());
        for (i, want) in px.iter().enumerate() {
            assert_eq!(image.as_bytes(i).as_deref(), Some(&want[..]));
        }
    }
}

#[cfg(test)]
mod glide_tests {
    use super::Glide;
    use std::time::Duration;
    use web_time::Instant;

    fn ms(t0: Instant, n: u64) -> Instant {
        t0 + Duration::from_millis(n)
    }

    #[test]
    fn it_travels_to_each_report_and_never_past_it() {
        let t0 = Instant::now();
        let mut g = Glide::still(0., t0);
        let mut last = 0.;
        // Bursts of uneven spacing.
        let reports = [(400, 10.), (900, 25.), (1200, 40.), (1900, 55.), (2400, 80.)];
        let mut next = reports.iter().peekable();
        for now in (0..4000).step_by(8) {
            while let Some(&&(at, pct)) = next.peek().filter(|r| r.0 <= now) {
                g.aim(pct, ms(t0, at));
                next.next();
            }
            let reported = reports.iter().filter(|r| r.0 <= now).map(|r| r.1).last().unwrap_or(0.);
            let drawn = g.at(ms(t0, now));
            assert!(drawn >= last - 1e-3 && drawn <= reported + 1e-3, "{now}ms: {drawn} after {last}, {reported} reported");
            // No step a frame could show as a jump.
            assert!(drawn - last < 1.5, "{now}ms: {last} -> {drawn}");
            last = drawn;
        }
        assert_eq!(last, 80.);
    }

    #[test]
    fn a_fast_upload_is_not_held_back() {
        let t0 = Instant::now();
        let mut g = Glide::still(0., t0);
        g.aim(60., ms(t0, 100));
        g.aim(100., ms(t0, 200));
        assert_eq!(g.at(ms(t0, 350)), 100.);
        let mut slow_start = Glide::still(0., t0);
        slow_start.aim(100., ms(t0, 1500));
        assert_eq!(slow_start.at(ms(t0, 1650)), 100.);
    }

    #[test]
    fn a_restart_drops_at_once() {
        let t0 = Instant::now();
        let mut g = Glide::still(0., t0);
        g.aim(70., ms(t0, 500));
        g.aim(0., ms(t0, 600));
        assert_eq!(g.at(ms(t0, 600)), 0.);
    }
}

#[cfg(test)]
mod auto_tests {
    use super::*;

    #[test]
    fn a_fetch_on_sight_that_gives_no_result_gets_one_more_try() {
        let mut media = Media::default();
        assert!(media.want_auto("c", "m", "a"));
        assert!(!media.want_auto("c", "m", "a"), "still queued");
        media.auto_taken("a");
        media.started.insert("a".into());
        assert!(!media.want_auto("c", "m", "a"), "running");
        media.started.remove("a");
        assert!(media.want_auto("c", "m", "a"));
        media.auto_taken("a");
        assert!(!media.want_auto("c", "m", "a"), "no third try");
        assert_eq!(media.auto_queue.len(), 2);
    }

    #[test]
    fn a_cancelled_fetch_waits_for_a_tap_and_a_lost_file_is_fetched_again() {
        let mut media = Media::default();
        assert!(media.want_auto("c", "m", "a"));
        media.auto_taken("a");
        media.auto_stopped("a");
        assert!(!media.want_auto("c", "m", "a"));
        media.auto_arrived("a");
        assert!(media.want_auto("c", "m", "a"), "held once, then let go");
    }
}

#[cfg(test)]
mod ahead_tests {
    use super::*;

    #[test]
    fn a_picture_read_ahead_is_there_when_first_asked_for() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/testdata/stripe.jxl");
        let mut media = Media::default();
        for key in ["a", "b", "c"] {
            media.read_ahead(key, Source::File(file.clone()), "jxl", (31, 31), false);
        }
        assert_eq!(media.ahead.len(), 3);
        let shown = (0..500).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            // Asked for afresh: a picture asked for too early is read by `pump`.
            media.images.clear();
            matches!(media.image("a", Source::File(file.clone()), "jxl", (31, 31)), Slot::Ready { .. })
        });
        assert!(shown);
        assert!(matches!(media.image("b", Source::File(file.clone()), "jxl", (7, 7)), Slot::Loading), "read for another size");
        media.drop_ahead();
        assert!(matches!(media.image("c", Source::File(file), "jxl", (31, 31)), Slot::Loading));
    }
}

#[cfg(test)]
mod jxl_tests {
    use super::*;

    #[test]
    fn a_picture_shrunk_as_it_decodes_is_the_one_shrunk_after() {
        for file in [&include_bytes!("testdata/stripe.jxl")[..], include_bytes!("testdata/turned.jxl")] {
            let open = || crate::jxldec::Picture::open(file).unwrap();
            assert!(crate::jxldec::Picture::open(&file[..file.len() - 9]).is_ok_and(|p| jxl_tiled(p, (20, 20)).is_none()), "cut short");
            for max in [(31, 31), (20, 20), (7, 30), (1, 1)] {
                let whole = if open().alpha { DynamicImage::ImageRgba8(open().bgra().unwrap()) } else { DynamicImage::ImageRgb8(open().bgr().unwrap()) };
                let after = gpui::resample_within(&whole, max.0, max.1, FilterType::CatmullRom).into_rgba8();
                let made = jxl_shrunk(open(), max).unwrap();
                assert!(jxl_tiled(open(), max).unwrap() == made);
                // To the bit, unless the photo was rendered smaller to begin with.
                let to = fit_within((open().width, open().height), max);
                if open().shrink_to(to).unwrap().width == open().width {
                    assert!(made == after);
                } else {
                    assert_eq!(made.dimensions(), after.dimensions());
                }
            }
        }
    }
}

//! Audio attachments on the shared engine (`AudioPlayer.svelte`, `AudioSession`): play and
//! pause, the spectral bars, the scrub, and one player sounding at a time.

use crate::kit::Tipped as _;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use web_time::Instant;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gpui::{
    AnyElement, App, Bounds, Corners, CursorStyle, HitboxBehavior, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement,
    Pixels, RenderImage, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, fill, point,
    prelude::*, px, size, svg,
};
use vector_media::audio_engine::{AudioEngine, AudioInput};

use crate::t;
use crate::theme::*;

pub const EXTENSIONS: &[&str] = &["wav", "mp3", "flac", "aac", "m4a", "ogg", "oga", "opus"];

/// A bar at rest: this short, lifted this far.
const REST_SCALE: f32 = 0.15;
const REST_Y: f32 = -9.;

static EVENTS: OnceLock<UnboundedSender<(String, serde_json::Value)>> = OnceLock::new();

/// The engine's own events (`audio_waveform`, `audio_ended`, `audio_duration`), for the UI.
pub fn engine_event(event: &str, payload: serde_json::Value) {
    if let Some(tx) = EVENTS.get() {
        let _ = tx.unbounded_send((event.to_string(), payload));
    }
}

pub fn listen() -> Option<UnboundedReceiver<(String, serde_json::Value)>> {
    let (tx, rx) = unbounded();
    EVENTS.set(tx).ok().map(|_| rx)
}

pub fn engine() -> Result<&'static AudioEngine, String> {
    AudioEngine::init();
    AudioEngine::get()
}

struct Wave {
    data: Vec<u8>,
    fps: f32,
    bins: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// Never played: the stylesheet's resting dots.
    Fresh,
    Live,
    /// Stopped: the bars settle, the played part brighter.
    Settling,
    Rest,
}

pub struct Player {
    pub msg: String,
    path: Option<AudioInputSpec>,
    source: Option<u32>,
    pub loading: bool,
    pub playing: bool,
    paused_at: u64,
    start_pos: u64,
    started: Option<Instant>,
    pub duration: u64,
    wave: Option<Wave>,
    display: Vec<f32>,
    lift: f32,
    look: Look,
    last_seek: Option<Instant>,
    pub album: Option<crate::album::Album>,
    /// Played by a widget elsewhere (`crate::soundcloud`): its news moves the clock.
    remote: bool,
}

/// Where the audio is, kept so a load can run off the UI thread.
#[derive(Clone)]
pub enum AudioInputSpec {
    File(std::path::PathBuf),
    Held([u8; 32]),
    /// A sealed cache file, and the type of its bytes.
    Sealed(std::path::PathBuf, &'static str),
    /// A web video read while it downloads.
    Stream(std::sync::Arc<crate::backend::stream::Stream<crate::backend::stream::Web>>),
}

impl AudioInputSpec {
    pub(crate) fn open(&self) -> Result<AudioInput, String> {
        match self {
            AudioInputSpec::File(p) => {
                if let Some(bytes) = crate::backend::pasted::get(p) {
                    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
                    let key = vector_core::media::url_key("held-file", &p.to_string_lossy());
                    return vector_core::media::ram::insert(key, bytes.to_vec(), vector_core::crypto::mime_from_extension(ext))
                        .map(|e| AudioInput::Held(e))
                        .map_err(|_| t::audio_not_found().into());
                }
                if p.exists() {
                    Ok(AudioInput::File(p.clone()))
                } else {
                    Err(t::audio_not_found().into())
                }
            }
            AudioInputSpec::Sealed(p, mime) => vector_core::vcache::open(p, mime)
                .map(AudioInput::Held)
                .ok_or_else(|| t::audio_video_not_found().into()),
            AudioInputSpec::Held(h) => vector_core::media::open(h)
                .map(AudioInput::Held)
                .ok_or_else(|| t::audio_not_found().into()),
            AudioInputSpec::Stream(s) => Ok(AudioInput::Held(s.clone())),
        }
    }
}

impl Player {
    fn new(msg: &str) -> Self {
        Player {
            msg: msg.to_string(),
            path: None,
            source: None,
            loading: false,
            playing: false,
            paused_at: 0,
            start_pos: 0,
            started: None,
            duration: 0,
            wave: None,
            display: Vec::new(),
            lift: REST_Y,
            look: Look::Fresh,
            last_seek: None,
            album: None,
            remote: false,
        }
    }

    pub fn position(&self) -> u64 {
        if !self.playing {
            return self.paused_at;
        }
        let p = self.start_pos + self.started.map_or(0, |s| s.elapsed().as_millis() as u64);
        if self.duration > 0 { p.min(self.duration) } else { p }
    }

    pub fn display(&self) -> &[f32] {
        &self.display
    }

    fn progress(&self) -> f32 {
        if self.duration == 0 {
            return 0.;
        }
        self.position() as f32 / self.duration as f32
    }
}

#[derive(Default)]
pub struct Audio {
    players: HashMap<String, Player>,
    /// When the main window last stepped the players, and whether they moved.
    ticked: Option<(Instant, bool)>,
    /// Durations read from the file's header, before anything plays.
    probed: HashMap<String, u64>,
    probing: HashSet<String>,
    sources: HashMap<u32, String>,
    active: Option<String>,
    /// Work a draw asked for, for the app to run.
    pub queue: Vec<Work>,
    /// A named file's tags: None once read and found empty.
    tags: HashMap<String, Option<Arc<Tags>>>,
    reading: HashSet<String>,
    art: ArtKept,
    pub sheets: HashMap<String, crate::lyrics::Sheet>,
    /// Albums showing every song rather than the first few.
    pub all_tracks: HashSet<String>,
    pub transcripts: crate::transcript::Transcripts,
    /// Auto-transcribe is on and its model is here; None until read, and after a settings change.
    pub auto_transcribe: Option<bool>,
    /// Cards whose content box measured 380px or less last frame (the album's container query).
    pub narrow: Rc<std::cell::RefCell<HashSet<String>>>,
}

/// Distinct pictures of cover art kept decoded.
const ART_KEPT: usize = 32;

/// The cover art read from files, least lately wanted first: each picture once, with the files
/// that carry it.
#[derive(Default)]
struct ArtKept {
    held: std::collections::VecDeque<(u64, Vec<String>)>,
    /// Files whose art was let go: read again when next wanted.
    dropped: HashSet<String>,
}

impl ArtKept {
    fn touch(&mut self, att: &str) {
        if let Some(i) = self.held.iter().position(|(_, atts)| atts.iter().any(|a| a == att))
            && i + 1 < self.held.len()
            && let Some(entry) = self.held.remove(i)
        {
            self.held.push_back(entry);
        }
    }
}

/// What a file's tags give the card.
#[derive(Clone)]
pub struct Tags {
    /// A hash of the cover's bytes, so files sharing a picture share its decode.
    art_key: u64,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub year: Option<u16>,
    pub cover: Option<Arc<RenderImage>>,
    /// The art shrunk to a few pixels: scaled up, it is the card's blurred glow.
    pub glow: Option<Arc<RenderImage>>,
    /// The same for the card with its lyrics open, a taller window on the art.
    pub glow_tall: Option<Arc<RenderImage>>,
    /// The art's own colour for the controls; white where the art has none.
    pub accent: Option<gpui::Hsla>,
    pub lyrics: Option<vector_media::lyrics::Lyrics>,
    pub chapters: Vec<vector_media::chapters::Chapter>,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    Toggle,
    /// A scrub to this fraction; `done` on release.
    Seek(f32, bool),
    Lyrics,
    /// The cover art, opened in the viewer.
    Art,
    Album(AlbumAct),
    Transcribe,
    /// A transcript section clicked: to this millisecond.
    SeekTo(u64),
    /// A lyric line clicked (play from it), or None: the reader scrolled, so hold the view.
    Line(Option<u32>),
    /// The transcript's translation: the menu's Translate, or its tag.
    Translate(crate::translation::Act),
}

#[derive(Clone, Copy, Debug)]
pub enum AlbumAct {
    /// Play from the first song, or a random one.
    Play(bool),
    Track(usize),
    Next,
    Prev,
    Shuffle,
    Repeat,
    More,
    Art,
}

/// What the app does for the audio state: the work that needs the engine or a thread.
pub enum Work {
    Probe(String, AudioInputSpec),
    Load(String, AudioInputSpec),
    Tags(String, AudioInputSpec),
    Transcribe(String, AudioInputSpec, crate::backend::transcribe::Hint),
}

impl Audio {
    pub fn duration(&self, att: &str) -> u64 {
        self.players
            .get(att)
            .map(|p| p.duration)
            .filter(|d| *d > 0)
            .or_else(|| self.probed.get(att).copied())
            .unwrap_or(0)
    }

    /// A read of a named file's tags, once per file.
    pub fn want_tags(&mut self, att: &str, input: &AudioInputSpec) {
        self.art.touch(att);
        if (!self.tags.contains_key(att) || self.art.dropped.remove(att)) && self.reading.insert(att.to_string()) {
            self.queue.push(Work::Tags(att.to_string(), input.clone()));
        }
    }

    /// The transcript lands; a translation made with it comes back with the text it was made
    /// from, for the app to keep beside its other translations.
    pub fn transcribed(&mut self, att: &str, res: Result<crate::backend::transcribe::Voice, String>) -> Option<(String, crate::backend::transcribe::Translated)> {
        use crate::transcript::Phase;
        let mut translated = None;
        let phase = match res {
            Ok(crate::backend::transcribe::Voice { native: r, translated: t }) => {
                let sections = crate::backend::transcribe::sentences(&r);
                if let Some(mut t) = t {
                    if let Some(ats) = t.ats.take() {
                        self.transcripts.set_translated_ats(att, ats);
                    }
                    translated = Some((crate::transcript::source(&sections), t));
                }
                Phase::Ready { sections, lang: r.lang, language: r.language }
            }
            Err(e) => Phase::Error(e),
        };
        self.transcripts.landed(att, phase);
        translated
    }

    /// Read, and found to be music: it has its own words, or none to transcribe.
    pub fn tags_read(&self, att: &str) -> Option<bool> {
        self.tags.get(att).map(|t| {
            t.as_ref().is_some_and(|t| t.title.is_some() || t.artist.is_some() || t.album.is_some() || t.lyrics.is_some())
        })
    }

/// The music Vector itself is playing: only a file tagged with its title and artist, so a
    /// voice message or a bare recording never shows as Listening.
    pub fn now_playing(&self) -> Option<crate::listening::Track> {
        let att = self.active.as_deref()?;
        let p = self.players.get(att)?;
        let t = self.tags(att)?;
        let (title, artist) = (t.title.clone()?, t.artist.clone()?);
        Some(crate::listening::Track {
            file: Some(att.to_string()),
            player: crate::listening::OWN_PLAYER.to_string(),
            title,
            artist: Some(artist),
            album: t.album.clone(),
            duration_ms: p.duration,
            position_ms: p.position(),
            playing: p.playing,
            ..Default::default()
        })
    }

    pub fn tags(&self, att: &str) -> Option<&Arc<Tags>> {
        self.tags.get(att).and_then(|t| t.as_ref())
    }

    /// Tags read from a file, whose art can be read again: returns the pictures let go for it,
    /// for the window to drop from its atlas.
    #[must_use]
    pub fn read_file_tags(&mut self, att: String, tags: Option<Tags>) -> Vec<Arc<RenderImage>> {
        let Some(mut tags) = tags else {
            // A read that failed keeps what an earlier one found.
            self.reading.remove(&att);
            self.tags.entry(att).or_insert(None);
            return Vec::new();
        };
        if tags.cover.is_none() {
            self.read_tags(att, Some(tags));
            return Vec::new();
        }
        let key = tags.art_key;
        let mut entry = match self.art.held.iter().position(|(k, _)| *k == key) {
            Some(i) => self.art.held.remove(i).unwrap_or((key, Vec::new())),
            None => (key, Vec::new()),
        };
        if let Some(kept) = entry.1.iter().find_map(|a| self.tags.get(a).and_then(|t| t.as_ref())) {
            (tags.cover, tags.glow, tags.glow_tall) = (kept.cover.clone(), kept.glow.clone(), kept.glow_tall.clone());
        }
        if !entry.1.contains(&att) {
            entry.1.push(att.clone());
        }
        self.art.held.push_back(entry);
        self.read_tags(att, Some(tags));
        let mut freed = Vec::new();
        while self.art.held.len() > ART_KEPT {
            // The playing track's art stays: the player card shows it without asking.
            let active = self.active.as_deref();
            let Some(i) = self.art.held.iter().position(|(_, atts)| !atts.iter().any(|a| Some(a.as_str()) == active)) else { break };
            let Some((_, atts)) = self.art.held.remove(i) else { break };
            for att in atts {
                if let Some(Some(t)) = self.tags.get_mut(&att) {
                    let t = Arc::make_mut(t);
                    freed.extend([t.cover.take(), t.glow.take(), t.glow_tall.take()].into_iter().flatten());
                    self.art.dropped.insert(att);
                }
            }
        }
        // One picture can be listed by several files; only the last holder lets it go.
        freed.sort_by_key(|i| Arc::as_ptr(i) as usize);
        let mut out: Vec<Arc<RenderImage>> = Vec::new();
        let mut at = 0;
        while at < freed.len() {
            let same = freed[at..].iter().take_while(|i| Arc::ptr_eq(i, &freed[at])).count();
            if Arc::strong_count(&freed[at]) == same {
                out.push(freed[at].clone());
            }
            at += same;
        }
        out
    }

    pub fn read_tags(&mut self, att: String, tags: Option<Tags>) {
        self.reading.remove(&att);
        self.tags.insert(att, tags.map(Arc::new));
    }

    /// A probe for the header's duration, once per file.
    pub fn want_probe(&mut self, att: &str, input: &AudioInputSpec) {
        if !self.probed.contains_key(att) && self.probing.insert(att.to_string()) {
            self.queue.push(Work::Probe(att.to_string(), input.clone()));
        }
    }

    /// `autoTranscribe`: a fresh voice message from someone else transcribes itself.
    pub fn want_transcript(&mut self, att: &str, input: &AudioInputSpec) {
        if self.transcripts.get(att).is_some() || self.transcripts.fetching() {
            return;
        }
        let on = *self.auto_transcribe.get_or_insert_with(|| {
            crate::backend::transcribe::auto_transcribe()
                && crate::backend::transcribe::downloaded(&crate::backend::transcribe::choice().0)
        });
        if on && self.transcripts.toggle(att).is_some() {
            self.queue.push(Work::Transcribe(att.to_string(), input.clone(), Default::default()));
        }
    }

    pub fn probed(&mut self, att: String, ms: u64) {
        self.probing.remove(&att);
        self.probed.insert(att, ms);
    }

    pub fn player(&self, att: &str) -> Option<&Player> {
        self.players.get(att)
    }

    pub fn act(&mut self, msg: &str, att: &str, input: AudioInputSpec, act: Act) -> Option<Work> {
        match act {
            Act::Toggle => {
                if self.players.get(att).is_some_and(|p| p.playing || p.loading) {
                    self.pause(att);
                    None
                } else {
                    self.play(msg, att, input)
                }
            }
            Act::Lyrics => {
                self.sheets.entry(att.to_string()).or_default().toggle();
                None
            }
            Act::Art | Act::Translate(_) => None,
            Act::Line(None) => {
                self.sheets.entry(att.to_string()).or_default().hold();
                None
            }
            Act::Line(Some(ms)) => {
                self.sheets.entry(att.to_string()).or_default().release();
                let duration = self.duration(att).max(1);
                let work = self.act(msg, att, input.clone(), Act::Seek(ms as f32 / duration as f32, true));
                if self.players.get(att).is_some_and(|p| p.playing || p.loading) {
                    work
                } else {
                    self.play(msg, att, input)
                }
            }
            Act::Album(a) => self.album_act(msg, att, input, a),
            Act::Transcribe => {
                if self.transcripts.get(att).is_some_and(crate::transcript::Transcript::stoppable) {
                    crate::backend::transcribe::cancel_download();
                    return None;
                }
                self.transcripts.toggle(att)?;
                let (model, _) = crate::backend::transcribe::choice();
                if !crate::backend::transcribe::downloaded(&model) {
                    self.transcripts.expect(att, model != "tinyasr");
                }
                Some(Work::Transcribe(att.to_string(), input, Default::default()))
            }
            Act::SeekTo(ms) => {
                if let Some(t) = self.transcripts.get_mut(att) {
                    t.chat.hold();
                    t.pop.hold();
                }
                let p = self.player_mut(msg, att);
                if let Some(a) = p.album.as_mut() {
                    a.seeked(ms);
                }
                self.seek_ms(att, ms);
                None
            }
            Act::Seek(frac, done) => {
                let probed = self.probed.get(att).copied().unwrap_or(0);
                let p = self.player_mut(msg, att);
                if p.duration == 0 {
                    p.duration = probed;
                }
                if p.duration == 0 {
                    return None;
                }
                let (start, end) = p.album.as_ref().map_or((0, p.duration), |a| a.now(p.duration));
                let ms = start + (frac.clamp(0., 1.) * end.saturating_sub(start) as f32) as u64;
                if let Some(a) = p.album.as_mut() {
                    a.seeked(ms);
                }
                if p.playing {
                    p.start_pos = ms;
                    p.started = Some(Instant::now());
                } else {
                    p.paused_at = ms;
                    if p.look == Look::Fresh {
                        p.look = Look::Rest;
                    }
                }
                if p.remote {
                    if done {
                        crate::soundcloud::seek(ms);
                    }
                    return None;
                }
                let due = done || p.last_seek.is_none_or(|t| t.elapsed().as_millis() >= 50);
                if due && let (Some(id), Ok(e)) = (p.source, engine()) {
                    let _ = e.seek(id, ms);
                    p.last_seek = Some(Instant::now());
                }
                if done {
                    p.last_seek = None;
                }
                None
            }
        }
    }

    /// The player for `att`, knowing its album once the tags have one.
    fn player_mut(&mut self, msg: &str, att: &str) -> &mut Player {
        let chapters = self
            .tags
            .get(att)
            .and_then(|t| t.as_ref())
            .filter(|t| t.chapters.len() > 1)
            .map(|t| t.chapters.clone());
        let p = self.players.entry(att.to_string()).or_insert_with(|| Player::new(msg));
        if p.album.is_none()
            && let Some(ch) = chapters
        {
            p.album = Some(crate::album::Album::new(&ch, p.position()));
        }
        p
    }

    /// Move the playhead to `ms`, playing or not.
    fn seek_ms(&mut self, att: &str, ms: u64) {
        let Some(p) = self.players.get_mut(att) else { return };
        if p.playing {
            p.start_pos = ms;
            p.started = Some(Instant::now());
        } else {
            p.paused_at = ms;
            if p.look == Look::Fresh {
                p.look = Look::Rest;
            }
        }
        if p.remote {
            crate::soundcloud::seek(ms);
        } else if let (Some(id), Ok(e)) = (p.source, engine()) {
            let _ = e.seek(id, ms);
        }
    }

    fn album_act(&mut self, msg: &str, att: &str, input: AudioInputSpec, act: AlbumAct) -> Option<Work> {
        if let AlbumAct::Art = act {
            return None;
        }
        if let AlbumAct::More = act {
            if !self.all_tracks.remove(att) {
                self.all_tracks.insert(att.to_string());
            }
            return None;
        }
        let probed = self.probed.get(att).copied().unwrap_or(0);
        let p = self.player_mut(msg, att);
        if p.duration == 0 {
            p.duration = probed;
        }
        let (pos, duration, playing) = (p.position(), p.duration, p.playing || p.loading);
        let a = p.album.as_mut()?;
        let (to, start) = match act {
            AlbumAct::Play(shuffled) => {
                a.set_shuffle(shuffled);
                let i = if shuffled { rand::random::<usize>() % a.tracks.len().max(1) } else { 0 };
                (a.play_track(i), true)
            }
            AlbumAct::Track(i) => (a.play_track(i), true),
            AlbumAct::Next => (a.next(), false),
            AlbumAct::Prev => (Some(a.prev(pos, duration)), false),
            AlbumAct::Shuffle => {
                let on = !a.shuffle;
                a.set_shuffle(on);
                (None, false)
            }
            AlbumAct::Repeat => {
                a.cycle_repeat();
                (None, false)
            }
            AlbumAct::More | AlbumAct::Art => unreachable!(),
        };
        if let Some(ms) = to {
            self.seek_ms(att, ms);
        }
        if start && !playing { self.play(msg, att, input) } else { None }
    }

    fn claim(&mut self, att: &str) {
        if let Some(prev) = self.active.replace(att.to_string())
            && prev != att
        {
            self.pause(&prev);
        }
    }

    pub fn play(&mut self, msg: &str, att: &str, input: AudioInputSpec) -> Option<Work> {
        self.claim(att);
        let probed = self.probed.get(att).copied().unwrap_or(0);
        let p = self
            .players
            .entry(att.to_string())
            .or_insert_with(|| Player::new(msg));
        if p.duration == 0 {
            p.duration = probed;
        }
        p.path = Some(input.clone());
        if crate::soundcloud::is_remote(att) {
            p.remote = true;
            p.loading = true;
            crate::soundcloud::play(att, p.paused_at);
            return None;
        }
        let _ = self.player_mut(msg, att);
        let p = self.players.get_mut(att)?;
        match p.source {
            None => {
                p.loading = true;
                Some(Work::Load(att.to_string(), input))
            }
            Some(id) => {
                let Ok(e) = engine() else { return None };
                match e.play(id) {
                    Ok(pos) => {
                        p.start_pos = pos;
                        p.started = Some(Instant::now());
                        p.playing = true;
                        p.look = Look::Live;
                        None
                    }
                    // The engine evicts paused sources past its cap: load it again where it was.
                    Err(_) => {
                        self.sources.remove(&id);
                        p.source = None;
                        p.loading = true;
                        Some(Work::Load(att.to_string(), input))
                    }
                }
            }
        }
    }

    /// A load landed: start it, unless it was called off meanwhile.
    pub fn loaded(&mut self, att: &str, res: Result<(u32, u64), String>) {
        let still = self.active.as_deref() == Some(att);
        let Some(p) = self.players.get_mut(att) else {
            return;
        };
        let was_loading = std::mem::replace(&mut p.loading, false);
        let Ok((id, duration)) = res else {
            if still {
                self.active = None;
            }
            return;
        };
        p.source = Some(id);
        self.sources.insert(id, att.to_string());
        if duration > 0 {
            p.duration = duration;
        }
        if !was_loading || !still {
            return;
        }
        let Ok(e) = engine() else { return };
        if p.paused_at > 0 {
            let _ = e.seek(id, p.paused_at);
        }
        if let Ok(pos) = e.play(id) {
            p.start_pos = pos;
            p.started = Some(Instant::now());
            p.playing = true;
            p.look = Look::Live;
        }
    }

    /// The attachment sounding now, if any.
    pub fn playing(&self) -> Option<&str> {
        let a = self.active.as_deref()?;
        self.players.get(a).is_some_and(|p| p.playing || p.loading).then_some(a)
    }

    pub fn pause(&mut self, att: &str) {
        if self.active.as_deref() == Some(att) {
            self.active = None;
        }
        let Some(p) = self.players.get_mut(att) else {
            return;
        };
        let was_loading = std::mem::replace(&mut p.loading, false);
        if p.remote && (p.playing || was_loading) {
            crate::soundcloud::pause(att);
        }
        if !p.playing {
            return;
        }
        p.paused_at = p.position();
        p.playing = false;
        p.look = Look::Settling;
        if let (Some(id), Ok(e)) = (p.source, engine()) {
            let _ = e.pause(id);
        }
    }

    /// The remote widget's news for `att`; returns it when it played to its end.
    pub fn remote_event(&mut self, att: &str, ev: &str, v: &serde_json::Value) -> Option<String> {
        let at = v.get("at").and_then(|a| a.as_u64());
        let p = self.players.get_mut(att).filter(|p| p.remote)?;
        match ev {
            "play" => {
                // A pause asked while it was still loading wins over the widget's late start.
                if !p.loading && !p.playing {
                    crate::soundcloud::pause(att);
                    return None;
                }
                p.loading = false;
                p.playing = true;
                p.start_pos = at.unwrap_or(p.paused_at);
                p.started = Some(Instant::now());
                p.look = Look::Live;
            }
            "seek" | "playProgress" if p.playing => {
                if let Some(at) = at {
                    p.start_pos = at;
                    p.started = Some(Instant::now());
                }
            }
            "pause" if p.playing => {
                p.paused_at = at.unwrap_or_else(|| p.position());
                p.playing = false;
                p.look = Look::Settling;
            }
            "finish" => {
                p.playing = false;
                p.loading = false;
                p.paused_at = 0;
                p.look = Look::Settling;
                if self.active.as_deref() == Some(att) {
                    self.active = None;
                }
                return Some(att.to_string());
            }
            "error" | "gone" => {
                if p.playing {
                    p.paused_at = p.position();
                    p.look = Look::Settling;
                }
                p.playing = false;
                p.loading = false;
                if self.active.as_deref() == Some(att) {
                    self.active = None;
                }
            }
            _ => {}
        }
        None
    }

    /// A remote track's length and its shape: `samples` across the whole track, 0..1. The bars
    /// show the stretch around the playhead, moving with it.
    pub fn remote_shape(&mut self, msg: &str, att: &str, duration: u64, samples: &[f32]) {
        let p = self.player_mut(msg, att);
        p.remote = true;
        if duration > 0 {
            p.duration = duration;
        }
        if samples.is_empty() || p.duration == 0 {
            return;
        }
        const FPS: f32 = 20.;
        const BINS: usize = 64;
        let frames = ((p.duration as f32 / 1000.) * FPS).ceil() as usize + 1;
        let n = samples.len() as f32;
        let mut data = Vec::with_capacity(frames * BINS);
        for f in 0..frames {
            let centre = (f as f32 / FPS) * 1000. / p.duration as f32 * n;
            for i in 0..BINS {
                let k = (centre + (i as f32 - BINS as f32 / 2.) * 0.5) as isize;
                let v = samples.get(k.max(0) as usize).copied().unwrap_or(0.);
                let lean = 1. - (i as f32 / BINS as f32) * 0.35;
                data.push((v * lean * 255.).clamp(0., 255.) as u8);
            }
        }
        p.wave = Some(Wave { data, fps: FPS, bins: BINS });
    }

    /// An engine event; returns the attachment that just ended.
    pub fn on_event(&mut self, name: &str, v: &serde_json::Value) -> Option<String> {
        if name == "whisper_download_progress" {
            let pct = v.get("progress").and_then(|p| p.as_f64()).unwrap_or(0.);
            crate::captions::model_progress(pct as u32);
            let file = v.get("fetch").and_then(|f| f.as_str()).unwrap_or_default();
            if v.get("done").is_some() {
                self.transcripts.fetched(file);
                return None;
            }
            // What a transcription fetches for itself partway: TinyASR's files, or the Whisper
            // model for a language it lacks.
            let own = v.get("tinyasr").is_some() || file == "small";
            let bytes = |k: &str| v.get(k).and_then(|b| b.as_u64()).unwrap_or(0);
            // "French (Français)" without its own name for itself.
            let language = v.get("language").and_then(|l| l.as_str()).map(crate::backend::translate::name);
            self.transcripts.progress(own, &crate::transcript::Fetched {
                file,
                language: language.as_deref().map(|l| l.split(" (").next().unwrap_or(l)),
                pct: pct as f32,
                got: bytes("downloaded_bytes"),
                total: bytes("total_bytes"),
            });
            return None;
        }
        let id = v.get("id").and_then(|i| i.as_u64())? as u32;
        let att = self.sources.get(&id)?.clone();
        let p = self.players.get_mut(&att)?;
        match name {
            "audio_waveform" => {
                use base64::Engine;
                let data = v
                    .get("waveform")
                    .and_then(|w| w.as_str())
                    .and_then(|s| base64::engine::general_purpose::STANDARD.decode(s).ok())?;
                p.wave = Some(Wave {
                    data,
                    fps: v.get("waveform_fps").and_then(|f| f.as_f64()).unwrap_or(30.) as f32,
                    bins: v.get("bins").and_then(|b| b.as_u64()).unwrap_or(64).max(1) as usize,
                });
                None
            }
            "audio_duration" => {
                if let Some(ms) = v.get("duration_ms").and_then(|d| d.as_u64()) {
                    p.duration = ms;
                }
                None
            }
            "audio_ended" => {
                p.playing = false;
                p.paused_at = 0;
                if self.active.as_deref() == Some(att.as_str()) {
                    self.active = None;
                }
                // The file's end is the last song's end: the listener's way decides what follows.
                if let Some(ms) = p.album.as_mut().and_then(|a| a.ended()) {
                    p.paused_at = ms;
                    let (msg, path) = (p.msg.clone(), p.path.clone());
                    if let Some(input) = path
                        && let Some(w) = self.play(&msg, &att, input)
                    {
                        self.queue.push(w);
                    }
                    return None;
                }
                p.look = Look::Settling;
                (!p.album.is_some()).then_some(att)
            }
            _ => None,
        }
    }

    /// One frame of the bars; true while any still moves.
    /// One frame of each open transcript keeping its spoken line in a view spanning
    /// `top..bottom`, `pop` picking the pop-out's over the timeline's. True while one glides.
    pub fn follow(&mut self, pop: bool, only: Option<&str>, top: f32, bottom: f32, mut by: impl FnMut(f32)) -> bool {
        let mut moving = false;
        for (att, t) in self.transcripts.iter_mut() {
            if !t.open || only.is_some_and(|o| o != att) {
                continue;
            }
            let playing = self.players.get(att).is_some_and(|p| p.playing);
            let f = if pop { &mut t.pop } else { &mut t.chat };
            moving |= f.step(playing, top, bottom, &mut by);
        }
        moving
    }

    /// The reader moved the timeline: its transcripts stay where they were put for a while.
    pub fn hold_chat_transcripts(&mut self) {
        for (_, t) in self.transcripts.iter_mut() {
            t.chat.hold();
        }
    }

    pub fn tick(&mut self) -> bool {
        let moving = self.step_players();
        self.ticked = Some((Instant::now(), moving));
        moving
    }

    /// As [`Self::tick`], from a window over the main one, which may not draw: each frame steps once.
    pub fn tick_over(&mut self) -> bool {
        match self.ticked {
            // One may have started since.
            Some((at, moving)) if at.elapsed() < std::time::Duration::from_millis(50) => {
                moving || self.players.values().any(|p| matches!(p.look, Look::Live | Look::Settling))
            }
            _ => self.step_players(),
        }
    }

    #[cfg(test)]
    pub fn settle(&mut self, msg: &str, att: &str) {
        let p = self.player_mut(msg, att);
        (p.look, p.lift) = (Look::Settling, 100.);
        self.ticked = None;
    }

    #[cfg(test)]
    pub fn settled(&self, att: &str) -> bool {
        self.players.get(att).is_some_and(|p| p.look == Look::Rest)
    }

    fn step_players(&mut self) -> bool {
        let mut moving = self.transcripts.tick();
        let mut steps = Vec::new();
        for (att, p) in self.players.iter_mut() {
            let pos = p.position();
            if p.playing
                && let Some(a) = p.album.as_mut()
            {
                match a.tick(pos) {
                    crate::album::Step::Stay => {}
                    step => steps.push((att.clone(), step)),
                }
            }
        }
        for (att, step) in steps {
            match step {
                crate::album::Step::Seek(ms) => self.seek_ms(&att, ms),
                crate::album::Step::Stop(ms) => {
                    self.pause(&att);
                    self.seek_ms(&att, ms);
                }
                crate::album::Step::Stay => {}
            }
        }
        for (att, sheet) in self.sheets.iter_mut() {
            if let Some(l) = self.tags.get(att).and_then(|t| t.as_ref()).and_then(|t| t.lyrics.as_ref()) {
                let pos = self.players.get(att).map_or(0, |p| p.position());
                moving |= sheet.tick(l, pos);
            }
        }
        for p in self.players.values_mut() {
            match p.look {
                Look::Live => {
                    moving = true;
                    let Some(w) = &p.wave else { continue };
                    let pos = p.position();
                    let offset = ((pos as f32 / 1000.) * w.fps) as usize * w.bins;
                    p.display.resize(w.bins, 0.);
                    p.lift *= 0.92;
                    for i in 0..w.bins {
                        let v = w.data.get(offset + i).map_or(0., |b| *b as f32 / 255.);
                        p.display[i] = smooth(p.display[i], v);
                    }
                }
                Look::Settling => {
                    p.lift = p.lift * 0.92 + REST_Y * 0.08;
                    let mut settled = (p.lift - REST_Y).abs() < 0.2;
                    for d in &mut p.display {
                        *d *= 0.94;
                        if *d > REST_SCALE {
                            settled = false;
                        }
                    }
                    if settled {
                        p.lift = REST_Y;
                        p.look = Look::Rest;
                    } else {
                        moving = true;
                    }
                }
                _ => {}
            }
        }
        moving
    }

}

/// An account swap replaces the app's media: what it was playing stops with it.
impl Drop for Audio {
    fn drop(&mut self) {
        if self.players.values().any(|p| p.remote) {
            crate::soundcloud::close();
        }
        if self.sources.is_empty() {
            return;
        }
        if let Ok(e) = engine() {
            for id in self.sources.keys() {
                let _ = e.stop(*id);
            }
        }
    }
}

fn smooth(prev: f32, level: f32) -> f32 {
    let target = (level * level.sqrt()).min(1.);
    if target > prev { prev * 0.7 + target * 0.3 } else { prev * 0.85 + target * 0.15 }
}

/// A file too large for the page's media cache: held only while something plays it, and
/// shared by its picture and its sound.
#[cfg(target_family = "wasm")]
mod loose {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::{Arc, Weak};

    pub struct Bytes(zeroize::Zeroizing<Vec<u8>>, String);

    thread_local! {
        static HELD: RefCell<HashMap<[u8; 32], Weak<Bytes>>> = RefCell::default();
    }

    pub fn get(key: &[u8; 32]) -> Option<Arc<Bytes>> {
        HELD.with_borrow(|m| m.get(key).and_then(Weak::upgrade))
    }

    pub fn keep(key: [u8; 32], bytes: Vec<u8>, mime: String) -> Arc<Bytes> {
        let held = Arc::new(Bytes(zeroize::Zeroizing::new(bytes), mime));
        HELD.with_borrow_mut(|m| {
            m.retain(|_, w| w.strong_count() > 0);
            m.insert(key, Arc::downgrade(&held));
        });
        held
    }

    impl vector_core::media::MediaSource for Bytes {
        fn len(&self) -> u64 {
            self.0.len() as u64
        }

        fn mime(&self) -> &str {
            &self.1
        }

        fn read_at(&self, offset: u64, buf: &mut [u8]) -> std::io::Result<usize> {
            let from = (offset as usize).min(self.0.len());
            let n = buf.len().min(self.0.len() - from);
            buf[..n].copy_from_slice(&self.0[from..from + n]);
            Ok(n)
        }
    }
}

/// [`resident`] for a caller that can't wait: only what memory holds already.
#[cfg(target_family = "wasm")]
pub(crate) fn peek(input: &AudioInputSpec) -> Option<AudioInput> {
    if let AudioInputSpec::File(p) | AudioInputSpec::Sealed(p, _) = input {
        let key = vector_core::media::url_key("audio", &p.to_string_lossy());
        let held = loose::get(&key).map(|b| b as _).or_else(|| vector_core::media::open(&key).map(|e| e as _));
        if let Some(held) = held {
            return Some(AudioInput::Held(held));
        }
    }
    input.open().ok()
}

/// The input with its bytes in memory: the browser's files and kept media read asynchronously.
#[cfg(target_family = "wasm")]
pub(crate) async fn resident(input: &AudioInputSpec) -> Result<AudioInput, String> {
    let (key, bytes, mime) = match input {
        AudioInputSpec::Held(h) => {
            if let Ok(i) = input.open() {
                return Ok(i);
            }
            let (bytes, mime) = vector_core::media::held_bytes(h).await.ok_or_else(|| t::audio_not_found().to_string())?;
            (*h, bytes, mime)
        }
        AudioInputSpec::File(p) | AudioInputSpec::Sealed(p, _) => {
            if let Some(b) = loose::get(&vector_core::media::url_key("audio", &p.to_string_lossy())) {
                return Ok(AudioInput::Held(b));
            }
            let raw = vector_core::webfiles::read(p).await.map_err(|_| t::audio_not_found().to_string())?;
            let bytes = match input {
                AudioInputSpec::Sealed(..) => vector_core::vcache::unseal(raw)?.to_vec(),
                _ => raw,
            };
            let mime = match input {
                AudioInputSpec::Sealed(_, m) => m.to_string(),
                _ => vector_core::crypto::mime_from_extension(p.extension().and_then(|e| e.to_str()).unwrap_or("")).to_string(),
            };
            (vector_core::media::url_key("audio", &p.to_string_lossy()), bytes, mime)
        }
        AudioInputSpec::Stream(_) => return input.open(),
    };
    if !vector_core::media::ram::cache().admits(bytes.len() as u64) {
        return Ok(AudioInput::Held(loose::keep(key, bytes, mime)));
    }
    vector_core::media::ram::insert(key, bytes, &mime)
        .map(|e| AudioInput::Held(e))
        .map_err(|_| t::audio_not_found().to_string())
}

/// Runs the engine work a player asked for, on the page's thread: its players live there.
#[cfg(target_family = "wasm")]
pub fn run(work: Work) -> futures::channel::oneshot::Receiver<WorkDone> {
    let (tx, rx) = futures::channel::oneshot::channel();
    // spawn-detached: reads bytes already chosen and hands them to the page's player.
    wasm_bindgen_futures::spawn_local(async move {
        let done = match work {
            Work::Probe(att, input) => WorkDone::Probed(att, match resident(&input).await {
                Ok(i) => vector_media::audio_engine::probe(&i).await,
                Err(_) => 0,
            }),
            Work::Load(att, input) => {
                let res = match (resident(&input).await, engine()) {
                    (Ok(i), Ok(e)) => e.load(&i).await.map(|r| (r.id, r.duration_ms)),
                    (Err(e), _) | (_, Err(e)) => Err(e),
                };
                WorkDone::Loaded(att, res)
            }
            Work::Transcribe(att, input, hint) => WorkDone::Transcribed(att, match resident(&input).await {
                Ok(i) => crate::backend::transcribe::voice(i, hint).await,
                Err(e) => Err(e),
            }),
            Work::Tags(att, input) => WorkDone::Tags(
                att,
                resident(&input).await.ok().and_then(|i| vector_media::tags::read(&i).ok().flatten()).map(tags_from),
            ),
        };
        let _ = tx.send(done);
    });
    rx
}

/// Runs the engine work a player asked for.
#[cfg(not(target_family = "wasm"))]
pub fn run(work: Work) -> futures::channel::oneshot::Receiver<WorkDone> {
    let (tx, rx) = futures::channel::oneshot::channel();
    crate::thread::spawn(move || {
        let done = match work {
            Work::Probe(att, input) => WorkDone::Probed(
                att,
                input
                    .open()
                    .and_then(|i| vector_media::audio_engine::probe_duration(&i))
                    .unwrap_or(0),
            ),
            Work::Load(att, input) => WorkDone::Loaded(
                att,
                input
                    .open()
                    .and_then(|i| engine()?.load_from_file(&i))
                    .map(|r| (r.id, r.duration_ms)),
            ),
            Work::Transcribe(att, input, hint) => {
                let res = input.open().and_then(|i| {
                    tauri::async_runtime::block_on(crate::backend::transcribe::voice(i, hint))
                });
                WorkDone::Transcribed(att, res)
            }
            Work::Tags(att, input) => WorkDone::Tags(
                att,
                input
                    .open()
                    .and_then(|i| vector_media::tags::read(&i))
                    .ok()
                    .flatten()
                    .map(tags_from),
            ),
        };
        let _ = tx.send(done);
    });
    rx
}

pub enum WorkDone {
    Probed(String, u64),
    Loaded(String, Result<(u32, u64), String>),
    Tags(String, Option<Tags>),
    Transcribed(String, Result<crate::backend::transcribe::Voice, String>),
}

/// A remote track's card: its title, who made it, and its art's bytes.
pub fn remote_tags(title: String, artist: String, cover: Option<Vec<u8>>) -> Tags {
    tags_from(vector_media::tags::Meta {
        title: Some(title),
        artist: Some(artist),
        album: None,
        cover,
        lyrics: None,
        year: None,
        chapters: Vec::new(),
    })
}

fn tags_from(m: vector_media::tags::Meta) -> Tags {
    let art_key = m.cover.as_deref().map_or(0, |b| {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        b.hash(&mut h);
        h.finish()
    });
    let art = m.cover.as_deref().and_then(crate::media::decode_bounded);
    let cover = art.as_ref().map(|a| {
        let a = a.resize_to_fill(256, 256, image::imageops::FilterType::CatmullRom);
        Arc::new(RenderImage::new(vec![image::Frame::new(crate::media::to_bgra(a.into_rgba8()))]))
    });
    let small = art.as_ref().map(|a| a.resize_exact(24, 24, image::imageops::FilterType::Triangle).into_rgba8());
    // `.audio-art-glow` covers 160% of the card, so a 500x150 card sees this band of the
    // art, and one with its lyrics open (500x422) a taller one.
    let square = art.as_ref().map(|a| a.resize_exact(256, 256, image::imageops::FilterType::Triangle).into_rgba8());
    let band = |y: u32, h: u32, out: (u32, u32)| {
        square.as_ref().map(|a| {
            let band = image::imageops::crop_imm(a, 48, y, 160, h).to_image();
            let small = image::imageops::resize(&band, out.0, out.1, image::imageops::FilterType::Triangle);
            let mut g = image::imageops::blur(&small, 8.);
            for px in g.pixels_mut() {
                saturate(px, 1.4);
            }
            Arc::new(RenderImage::new(vec![image::Frame::new(crate::media::to_bgra(g))]))
        })
    };
    let glow = band(104, 48, (100, 30));
    let glow_tall = band(60, 136, (100, 84));
    let accent = cover
        .as_ref()
        .map(|_| small.as_ref().and_then(art_accent).unwrap_or(gpui::hsla(0., 0., 0.949, 1.)));
    Tags {
        art_key,
        title: m.title.map(|t| crate::kit::one_line(&t).into_owned()).filter(|t| !t.is_empty()),
        artist: m.artist.map(|t| crate::kit::one_line(&t).into_owned()).filter(|t| !t.is_empty()),
        album: m.album.map(|t| crate::kit::one_line(&t).into_owned()).filter(|t| !t.is_empty()),
        year: m.year,
        cover,
        glow,
        glow_tall,
        accent,
        lyrics: m.lyrics,
        chapters: m.chapters,
    }
}

fn saturate(px: &mut image::Rgba<u8>, k: f32) {
    let [r, g, b, _] = px.0.map(|v| v as f32);
    let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    for (i, v) in [r, g, b].into_iter().enumerate() {
        px.0[i] = (l + (v - l) * k).clamp(0., 255.) as u8;
    }
}

/// `artAccent`: the weightiest hue among the art's saturated mid-tones, lifted to 68% light.
fn art_accent(px: &image::RgbaImage) -> Option<gpui::Hsla> {
    let mut bins = [(0f32, 0f32, 0f32, 0f32); 12];
    let mut total = 0f32;
    for p in px.pixels() {
        let [r, g, b] = [p[0], p[1], p[2]].map(|v| v as f32 / 255.);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let l = (max + min) / 2.;
        let sat = if max == min { 0. } else { (max - min) / (1. - (2. * l - 1.).abs()) };
        let w = sat * sat * (1. - (2. * l - 1.).abs());
        total += 1.;
        if w < 0.02 {
            continue;
        }
        let d = max - min;
        let hue = if max == r {
            ((g - b) / d) % 6.
        } else if max == g {
            (b - r) / d + 2.
        } else {
            (r - g) / d + 4.
        };
        let bin = &mut bins[(((hue * 60. + 360.) % 360.) / 30.) as usize % 12];
        bin.0 += w;
        bin.1 += p[0] as f32 * w;
        bin.2 += p[1] as f32 * w;
        bin.3 += p[2] as f32 * w;
    }
    let top = bins.iter().copied().fold((0., 0., 0., 0.), |a, b| if b.0 > a.0 { b } else { a });
    if total == 0. || top.0 / total < 0.03 {
        return None;
    }
    let (r, g, b) = (top.1 / top.0 / 255., top.2 / top.0 / 255., top.3 / top.0 / 255.);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2., max - min);
    if d == 0. {
        return None;
    }
    let s = d / (1. - (2. * l - 1.).abs());
    let h = if max == r {
        ((g - b) / d + 6.) % 6.
    } else if max == g {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    Some(gpui::hsla(h * 60. / 360., s.clamp(0.45, 0.85), 0.68, 1.))
}

/// `splitTitle`: an edition note ("Remastered 2011", "Live") set apart from the title.
pub fn split_title(t: &str) -> (String, String) {
    match edition(t) {
        Some((at, note)) => (t[..at].trim().to_string(), note.trim().to_string()),
        None => (t.to_string(), String::new()),
    }
}

/// `(?i)\s*(?:\(([^()]*\b(?:remaster(?:ed)?|…|bonus)\b[^()]*)\)|-\s*(…|live|radio edit))\s*$`: where
/// the note starts, whitespace before it included, and the note.
fn edition(t: &str) -> Option<(usize, &str)> {
    use crate::scan::{boundary, digit, lit_i};
    const WORDS: &[&str] = &["remastered", "remaster", "remix", "live", "mono", "stereo", "edit", "version", "demo", "acoustic", "deluxe", "bonus"];
    let body = t.trim_end();
    let ws_from = |i: usize| t[..i].trim_end().len();
    let paren = body.strip_suffix(')').and_then(|inner| {
        let open = inner.rfind(['(', ')']).filter(|&o| inner.as_bytes()[o] == b'(')?;
        let x = (open + 1, inner.len());
        let named = t[x.0..x.1].char_indices().map(|(i, _)| x.0 + i).any(|q| {
            boundary(t, q) && WORDS.iter().any(|w| lit_i(t, q, w).is_some_and(|e| boundary(t, e)))
        });
        named.then(|| (ws_from(open), &t[x.0..x.1]))
    });
    // `(?:\d{4}\s*)?remaster(?:ed)?(?:\s*\d{4})?`, whole.
    let remaster = |s: &str| {
        let year = |s: &str| {
            let mut cs = s.char_indices();
            (0..4).all(|_| cs.next().is_some_and(|(_, c)| digit(c))).then(|| cs.next().map_or(s.len(), |(i, _)| i))
        };
        let s = year(s).map_or(s, |n| s[n..].trim_start());
        let Some(e) = lit_i(s, 0, "remaster") else { return false };
        let rest = lit_i(s, e, "ed").map_or(&s[e..], |e| &s[e..]);
        let rest = rest.trim_start();
        rest.is_empty() || year(rest) == Some(rest.len())
    };
    let dash = t.match_indices('-').find_map(|(d, _)| {
        let note = t[d + 1..].trim();
        // i18n-exempt: tag words in track titles
        (lit_i(note, 0, "live") == Some(note.len()) || lit_i(note, 0, "radio edit") == Some(note.len()) || remaster(note))
            .then(|| (ws_from(d), note))
    });
    match (paren, dash) {
        (Some(p), Some(d)) => Some(if d.0 < p.0 { d } else { p }),
        (p, d) => p.or(d),
    }
}

#[cfg(test)]
mod edition_tests {
    #[test]
    fn edition_matches_the_pattern_it_replaces() {
        // i18n-exempt: test pattern
        let re = regex::Regex::new(r"(?i)\s*(?:\(([^()]*\b(?:remaster(?:ed)?|remix|live|mono|stereo|edit|version|demo|acoustic|deluxe|bonus)\b[^()]*)\)|-\s*((?:\d{4}\s*)?remaster(?:ed)?(?:\s*\d{4})?|live|radio edit))\s*$").unwrap();
        const PARTS: &[&str] = &[
            // i18n-exempt: test input
            "Song", " ", "  ", "(", ")", "-", " - ", "Remastered", "remaster", "REMASTER", "ed", "2011", "201", "Live",
            // i18n-exempt: test input
            "live", "Radio Edit", "radio  edit", "mono", "x", "liver", "\u{3000}", "ſtereo", "deluxe", "é", "edition",
        ];
        let mut seed = 0x7777_1234u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..40_000 {
            let s: String = (0..1 + next() % 10).map(|_| PARTS[(next() % PARTS.len() as u64) as usize]).collect();
            let want = re.captures(&s).map(|c| (c.get(0).unwrap().start(), c.get(1).or(c.get(2)).unwrap().as_str().trim()));
            assert_eq!(super::edition(&s).map(|(a, n)| (a, n.trim())), want, "{s:?}");
        }
    }
}

#[cfg(test)]
mod file_fuzz {
    use vector_media::audio_engine::{AudioEngine, AudioInput};

    /// A text frame of an ID3v2.4 tag.
    fn frame(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let n = body.len() as u32;
        let mut f = id.to_vec();
        f.extend([((n >> 21) & 0x7f) as u8, ((n >> 14) & 0x7f) as u8, ((n >> 7) & 0x7f) as u8, (n & 0x7f) as u8, 0, 0]);
        f.extend_from_slice(body);
        f
    }

    /// An ID3v2.4 tag with a title, art, plain and synced lyrics and a chapter, before `audio`.
    fn tagged(audio: &[u8]) -> Vec<u8> {
        let mut chap = b"c1\0".to_vec();
        for n in [0u32, 1000, u32::MAX, u32::MAX] {
            chap.extend(n.to_be_bytes());
        }
        chap.extend(frame(b"TIT2", b"\x03One"));
        let mut sylt = b"\x03eng\x02\x01\0".to_vec();
        for (t, w) in [(0u32, "a"), (500, "b")] {
            sylt.extend(w.as_bytes());
            sylt.push(0);
            sylt.extend(t.to_be_bytes());
        }
        let frames = [
            frame(b"TIT2", b"\x03Song"),
            frame(b"TPE1", b"\x03Artist"),
            frame(b"USLT", b"\x03eng\0[00:01.00]one\n[00:02.00]two"),
            frame(b"SYLT", &sylt),
            frame(b"CHAP", &chap),
            frame(b"APIC", b"\x00image/png\0\x03\0\x89PNG\r\n\x1a\n"),
        ]
        .concat();
        let n = frames.len() as u32;
        let mut t = b"ID3\x04\x00\x00".to_vec();
        t.extend([((n >> 21) & 0x7f) as u8, ((n >> 14) & 0x7f) as u8, ((n >> 7) & 0x7f) as u8, (n & 0x7f) as u8]);
        t.extend(frames);
        t.extend_from_slice(audio);
        t
    }

    fn wav() -> Vec<u8> {
        let samples: Vec<i16> = (0..4000).map(|i| ((i as f32 * 0.05).sin() * 8000.) as i16).collect();
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut w = b"RIFF".to_vec();
        w.extend((36 + data.len() as u32).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(16u32.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(8000u32.to_le_bytes());
        w.extend(16000u32.to_le_bytes());
        w.extend(2u16.to_le_bytes());
        w.extend(16u16.to_le_bytes());
        w.extend(b"data");
        w.extend((data.len() as u32).to_le_bytes());
        w.extend(data);
        w
    }

    /// Damaged audio from anyone: tags, the duration probe and the decoder must not panic, on
    /// this thread or the engine's. `AUDIOFUZZ_DIR` adds sample files as seeds.
    #[test]
    fn no_damaged_audio_panics() {
        let mut seeds: Vec<(Vec<u8>, String)> = vec![(wav(), "wav".into()), (tagged(&[0xff, 0xfb, 0x90, 0x64, 0, 0, 0, 0]), "mp3".into())];
        if let Ok(dir) = std::env::var("AUDIOFUZZ_DIR") {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let ext = e.path().extension().and_then(|x| x.to_str()).unwrap_or_default().to_ascii_lowercase();
                let mut b = std::fs::read(e.path()).unwrap();
                b.truncate(96 << 10);
                if ext == "mp3" {
                    seeds.push((tagged(&b), ext.clone()));
                }
                seeds.push((b, ext));
            }
        }
        static PANICS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        // Overflow inside a dependency panics only with debug assertions; release wraps it.
        static WRAPS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
            let msg = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
            if msg.contains("with overflow") && at.contains("/.cargo/registry/") {
                WRAPS.lock().unwrap_or_else(|e| e.into_inner()).push(at);
                return;
            }
            PANICS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            default_hook(info);
        }));
        let rt: &'static tokio::runtime::Runtime = Box::leak(Box::new(tokio::runtime::Runtime::new().unwrap()));
        tauri::async_runtime::set(rt.handle().clone());
        AudioEngine::init();
        let dir = std::env::temp_dir().join(format!("vector-audiofuzz-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let iters: usize = std::env::var("AUDIOFUZZ_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        let mut seed: u64 = std::env::var("AUDIOFUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x5851_f42d_4c95_7f2d);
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
                let at = (next() % b.len().max(1) as u64) as usize;
                match next() % 6 {
                    0 => b[at] = next() as u8,
                    1 => b[at] = 0xff,
                    2 => b[at] = 0,
                    3 => b.truncate(at.max(12)),
                    4 => b[at..].iter_mut().take(4).for_each(|x| *x = 0xff),
                    _ => b[at] ^= 1 << (next() % 8),
                }
            }
            let path = dir.join(format!("case.{ext}"));
            std::fs::write(&path, &b).unwrap();
            let before = PANICS.load(std::sync::atomic::Ordering::SeqCst);
            let t = web_time::Instant::now();
            let input = AudioInput::File(path.clone());
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = vector_media::tags::read(&input);
                let _ = vector_media::audio_engine::probe_duration(&input);
                if let Ok(e) = AudioEngine::get()
                    && let Ok(r) = e.load_from_file(&input)
                {
                    std::thread::sleep(std::time::Duration::from_millis(40));
                    let _ = e.stop(r.id);
                }
            }));
            if PANICS.load(std::sync::atomic::Ordering::SeqCst) > before || t.elapsed() > std::time::Duration::from_secs(5) {
                eprintln!("case {i} ({ext}, {} bytes)", b.len());
                failed.push((ext, b));
                if failed.len() >= 3 {
                    break;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
        let _ = std::panic::take_hook();
        if let Ok(out) = std::env::var("AUDIOFUZZ_OUT") {
            for (i, (ext, b)) in failed.iter().enumerate() {
                std::fs::write(format!("{out}/bad-{i}.{ext}"), b).unwrap();
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        let mut wraps = WRAPS.lock().unwrap_or_else(|e| e.into_inner()).clone();
        wraps.sort();
        wraps.dedup();
        if !wraps.is_empty() {
            eprintln!("dependency overflow (wraps in release): {wraps:?}");
        }
        assert!(failed.is_empty() && PANICS.load(std::sync::atomic::Ordering::SeqCst) == 0, "damaged audio panicked or stalled");
    }
}

pub fn format_time(ms: u64) -> String {
    let s = ms / 1000;
    crate::lang::digits(if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) })
}

/// `.audio-album.is-full`: the art beside the head, then the songs; the caller adds the
/// controls under them.
#[allow(clippy::too_many_arguments)]
fn album_view(
    att: &vector_core::Attachment,
    t: &Tags,
    art: Option<Arc<RenderImage>>,
    album: Option<&crate::album::Album>,
    playing: bool,
    duration: u64,
    accent: gpui::Hsla,
    all: bool,
    narrow: bool,
    on: Rc<dyn Fn(AlbumAct, &mut Window, &mut App)>,
) -> gpui::Div {
    let art_px = if narrow { 64. } else { 128. };
    let id = &att.id;
    let line = |d: gpui::Div| d.overflow_hidden().text_ellipsis().whitespace_nowrap();
    let full = t.album.clone().or(t.title.clone()).unwrap_or_else(|| crate::kit::one_line(&att.name).into_owned());
    let (main, note) = split_title(&full);
    let byline = [t.artist.clone(), t.year.map(|y| y.to_string())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" \u{b7} ");
    let n = t.chapters.len();
    let stats = if duration > 0 {
        t::audio_album_stats(n, (duration as f64 / 60000.).round() as i64)
    } else {
        t::audio_album_songs(n)
    };
    let shuffle_on = album.is_some_and(|a| a.shuffle);
    let repeat = album.map_or(crate::album::Repeat::Off, |a| a.repeat);
    let pill = |key: &str, act: AlbumAct, primary: bool, icon: &'static str, label: SharedString| {
        let on = on.clone();
        div()
            .id(SharedString::from(format!("album-{key}-{id}")))
            .flex()
            .items_center()
            .gap(px(5.))
            .pl(px(10.))
            .pr(px(14.))
            .py(px(6.))
            .rounded_full()
            .text_size(px(12.3))
            .line_height(px(17.22))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .cursor_pointer()
            .when(primary, |d| d.bg(accent).text_color(c(0x0a0a0a)).hover(|s| s.opacity(0.92)))
            .when(!primary, |d| {
                d.border_1()
                    .border_color(c(0x363636))
                    .bg(white_a(0.04))
                    .text_color(white_a(0.92))
                    .hover(|s| s.bg(white_a(0.09)))
            })
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(act, w, cx)
            })
            .child(
                svg()
                    .path(icon)
                    .size(px(if primary { 16. } else { 14. }))
                    .text_color(if primary { c(0x0a0a0a) } else { white_a(0.7) }),
            )
            .child(label)
    };
    let toggle = |key: &str, act: AlbumAct, lit: bool, icon: &'static str| {
        let on = on.clone();
        let tip = match (key, repeat) {
            ("shuffle", _) => t::audio_shuffle(),
            (_, crate::album::Repeat::One) => t::audio_repeat_one(),
            (_, crate::album::Repeat::All) => t::audio_repeat_all(),
            _ => t::audio_repeat(),
        };
        div()
            .id(SharedString::from(format!("album-{key}-{id}")))
            .tip(tip)
            .size(px(30.))
            .rounded(px(8.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.07)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(act, w, cx)
            })
            .child(svg().path(icon).size(px(16.)).text_color(if lit { accent } else { white_a(0.34) }))
    };
    let head = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.))
        .child(
            line(div())
                .id("audio-album-title")
                .tip(full.clone())
                .text_size(px(15.75))
                .line_height(px(19.7))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(white_a(0.92))
                .child(main)
                .when(!note.is_empty(), |d| {
                    d.child(
                        div()
                            .ml(px(4.7))
                            .font_weight(gpui::FontWeight::NORMAL)
                            .opacity(0.5)
                            .child(note),
                    )
                })
                .flex(),
        )
        .when(!byline.is_empty(), |d| {
            d.child(
                line(div())
                    .id("audio-album-byline")
                    .tip(byline.clone())
                    .text_size(px(12.))
                    .line_height(px(15.))
                    .text_color(white_a(0.55))
                    .child(byline),
            )
        })
        .child(
            div()
                .mt(px(1.))
                .text_size(px(11.4))
                .line_height(px(15.96))
                .text_color(white_a(0.34))
                .child(stats),
        )
        .child(
            div()
                .mt(px(10.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(pill("play", AlbumAct::Play(false), true, "icons/play.svg", t::audio_play()))
                .child(pill("shuffle-play", AlbumAct::Play(true), false, "icons/shuffle.svg", t::audio_shuffle()))
                .child(
                    div()
                        .ml_auto()
                        .flex()
                        .gap(px(2.))
                        .child(toggle("shuffle", AlbumAct::Shuffle, shuffle_on, "icons/shuffle.svg"))
                        .child(toggle(
                            "repeat",
                            AlbumAct::Repeat,
                            repeat != crate::album::Repeat::Off,
                            if repeat == crate::album::Repeat::One { "icons/repeat-one.svg" } else { "icons/repeat.svg" },
                        )),
                ),
        );
    let current = album.map_or(-1, |a| a.track);
    let shown = if all { n } else { n.min(4) };
    let eq = |t: f32| {
        div().h(px(12.)).flex().items_end().gap(px(2.)).children((0..3).map(move |k| {
            let p = ((t / 0.9 + k as f32 / 3.).fract() * std::f32::consts::TAU).cos();
            let scale = 0.3 + 0.7 * (1. - p) / 2.;
            div().w(px(3.)).h(px(12. * scale)).rounded(px(1.)).bg(accent)
        }))
    };
    let clock = album_clock();
    let tracks = t.chapters.iter().take(shown).enumerate().map(|(i, ch)| {
        let (tmain, tnote) = split_title(&ch.title);
        let len = ch.end_ms.map_or(duration, u64::from).saturating_sub(ch.start_ms as u64);
        let is_cur = i as isize == current;
        let on = on.clone();
        div()
            .id(SharedString::from(format!("album-track-{i}-{id}")))
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(6.))
            .py(px(7.))
            .rounded(px(8.))
            .text_size(px(13.2))
            .line_height(px(18.48))
            .text_color(if is_cur { accent } else { white_a(0.92) })
            .when(is_cur, |d| d.font_weight(gpui::FontWeight::SEMIBOLD))
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.05)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(AlbumAct::Track(i), w, cx)
            })
            .child(
                div()
                    .w(px(26.))
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(white_a(0.34))
                    .child(if is_cur && playing {
                        eq(clock).into_any_element()
                    } else {
                        (i + 1).to_string().into_any_element()
                    }),
            )
            .child(
                line(div().flex_1().min_w_0().flex())
                    .child(tmain)
                    .when(!tnote.is_empty(), |d| {
                        d.child(div().ml(px(4.)).font_weight(gpui::FontWeight::NORMAL).opacity(0.5).child(tnote))
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(white_a(0.34))
                    .font_features(crate::kit::tabular())
                    .child(format_time(len)),
            )
    });
    let more = (n > 4).then(|| {
        let on = on.clone();
        div()
            .id(SharedString::from(format!("album-more-{id}")))
            .w_full()
            .pt(px(7.))
            .pb(px(3.))
            .flex()
            .justify_center()
            .text_size(px(12.))
            .line_height(px(16.8))
            .text_color(white_a(0.55))
            .cursor_pointer()
            .hover(|s| s.text_color(white_a(0.92)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(AlbumAct::More, w, cx)
            })
            .child(if all { t::audio_show_fewer() } else { t::audio_show_all(n) })
    });
    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .gap(px(14.))
                .when_some(art, |d, art| {
                    let on = on.clone();
                    d.child(
                        div()
                            .id(SharedString::from(format!("album-art-{id}")))
                            .aria_label(t::audio_cover_art())
                            .size(px(art_px))
                            .flex_shrink_0()
                            .rounded(px(10.))
                            .cursor(gpui::CursorStyle::PointingHand)
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                on(AlbumAct::Art, w, cx)
                            })
                            .bg(c(0x262626))
                            .shadow(vec![gpui::BoxShadow {
                                color: ca(0, 0, 0, 0.35),
                                offset: point(px(0.), px(4.)),
                                blur_radius: px(14.),
                                spread_radius: px(0.),
                                inset: false,
                            }])
                            .child(crate::pic::img(art).size_full().rounded(px(10.))),
                    )
                })
                .child(head),
        )
        .child(
            div()
                .pt(px(4.))
                .border_t_1()
                .border_color(white_a(0.06))
                .children(tracks.map(|t| div().pt(px(4.)).h(px(36.45)).child(t)))
                .children(more.map(|m| div().pt(px(4.)).pb(px(4.1)).child(m))),
        )
}

/// Seconds on a shared clock, for the playing song's bars.
fn album_clock() -> f32 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f32()
}

/// `.audio-art-glow`, crossfading to the taller window as the lyrics open.
pub(crate) fn glows(tags: Option<&Tags>, open: f32) -> Vec<AnyElement> {
    let Some(t) = tags else { return Vec::new() };
    [(t.glow.clone(), 1. - open), (t.glow_tall.clone(), open)]
        .into_iter()
        .filter_map(|(g, w)| g.filter(|_| w > 0.).map(|g| (g, w)))
        .map(|(g, w)| {
            div()
                .absolute()
                .inset_0()
                .opacity(0.22 * w)
                .child(crate::pic::img(g).size_full().rounded(px(11.)).object_fit(gpui::ObjectFit::Fill))
                .into_any_element()
        })
        .collect()
}

/// The bars, painted per frame, and the scrub across them.
fn waveform(
    id: SharedString,
    p: Option<&Player>,
    duration: u64,
    accent: gpui::Hsla,
    tall: f32,
    span: (u64, u64),
    on_seek: Rc<dyn Fn(f32, bool, &mut Window, &mut App)>,
) -> impl IntoElement {
    let look = p.map_or(Look::Fresh, |p| p.look);
    let playing = p.is_some_and(|p| p.playing);
    let progress = p.map_or(0., |p| {
        if span.1 > span.0 {
            (p.position().saturating_sub(span.0) as f32 / (span.1 - span.0) as f32).min(1.)
        } else {
            p.progress()
        }
    });
    let at_zero = p.is_none_or(|p| p.position() == 0);
    let lift = p.map_or(REST_Y, |p| p.lift);
    let display: Rc<[f32]> = p.map_or_else(|| Rc::from([]), |p| Rc::from(p.display.as_slice()));
    let has_wave = p.is_some_and(|p| p.wave.is_some());
    let seekable = duration > 0;
    let touch_key = SharedString::from(format!("wave-{id}"));
    let (start, total) = if span.1 > span.0 { (span.0, span.1 - span.0) } else { (0, duration) };
    let spoken = format!("{} / {}", format_time(p.map_or(0, |p| p.position().saturating_sub(start))), format_time(total));
    div()
        .id(id)
        .as_slider(t::audio_seek(), spoken, progress)
        .when(seekable, |d| {
            let on = on_seek.clone();
            d.seek_keys(progress, 0.05, move |f, w, cx| on(f, true, w, cx))
        })
        .group("audio-waveform")
        .flex_1()
        .h(px(tall))
        .mx(px(8.))
        .child(
            canvas(
                move |bounds, window, _| {
                    window.insert_hitbox(bounds, HitboxBehavior::Normal)
                },
                move |bounds, hitbox, window, _| {
                    let w = f32::from(bounds.size.width);
                    let n = ((w / 5.).floor() as usize).clamp(16, 64);
                    let gap = 2.;
                    let bw = ((w - gap * (n - 1) as f32) / n as f32).max(2.);
                    let hovered = hitbox.is_hovered(window);
                    let group = if playing || hovered { 1. } else { 0.8 };
                    let bins = display.len().max(1);
                    for i in 0..n {
                        let at = (i as f32 + 0.5) / n as f32;
                        let (scale, y, opacity, glow) = match look {
                            Look::Fresh => (REST_SCALE, REST_Y, 1., 0.),
                            Look::Live if !has_wave => (
                                0.25,
                                -7.,
                                if at <= progress { 0.5 } else { 0.2 },
                                0.,
                            ),
                            Look::Live => {
                                let v = display.get(i * bins / n).copied().unwrap_or(0.);
                                let played = at <= progress;
                                let o = (0.3 + v * 0.7) * if played { 1. } else { 0.4 };
                                let glow = if v > 0.7 && played { v - 0.7 } else { 0. };
                                (v.max(REST_SCALE), lift, o, glow)
                            }
                            Look::Settling | Look::Rest => {
                                let v = display.get(i * bins / n).copied().unwrap_or(0.);
                                let o = if at_zero || at <= progress { 0.3 } else { 0.15 };
                                (v.max(REST_SCALE), lift, o, 0.)
                            }
                        };
                        let y = if y.abs() > 0.5 { y } else { 0. };
                        let h = 20. * scale;
                        let x = f32::from(bounds.origin.x) + i as f32 * (bw + gap);
                        let bottom = f32::from(bounds.origin.y) + tall / 2. + 10. + y;
                        let rect = Bounds::new(point(px(x), px(bottom - h)), size(px(bw), px(h)));
                        let color = accent;
                        if glow > 0. {
                            let r = glow * 8.;
                            window.paint_quad(
                                fill(
                                    Bounds::new(
                                        point(px(x - r / 2.), px(bottom - h - r / 2.)),
                                        size(px(bw + r), px(h + r)),
                                    ),
                                    color.opacity(0.25 * opacity * group),
                                )
                                .corner_radii(Corners::all(px(1.5 + r / 2.))),
                            );
                        }
                        window.paint_quad(
                            fill(rect, color.opacity(opacity * group))
                                .corner_radii(Corners::all(px(1.5_f32.min(h / 2.)))),
                        );
                    }
                    if !seekable {
                        return;
                    }
                    window.set_cursor_style(CursorStyle::PointingHand, &hitbox);
                    let frac = move |x: Pixels| {
                        f32::from(x - bounds.origin.x) / f32::from(bounds.size.width).max(1.)
                    };
                    let dragging = Rc::new(Cell::new(false));
                    {
                        let (dragging, on_seek, hitbox) =
                            (dragging.clone(), on_seek.clone(), hitbox.clone());
                        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                            if phase.bubble()
                                && e.button == MouseButton::Left
                                && hitbox.is_hovered(window)
                            {
                                dragging.set(true);
                                cx.stop_propagation();
                                on_seek(frac(e.position.x), false, window, cx);
                            }
                        });
                    }
                    {
                        let (dragging, on_seek) = (dragging.clone(), on_seek.clone());
                        window.on_hover_change(move |e: &MouseMoveEvent, phase, window, cx| {
                            if phase.bubble() && dragging.get() && e.dragging() {
                                on_seek(frac(e.position.x), false, window, cx);
                            }
                        });
                    }
                    {
                        // A finger scrubs from touch-down, as the video bar does: a pan would scroll the chat.
                        let (on_seek, hitbox, key) = (on_seek.clone(), hitbox.clone(), touch_key.clone());
                        window.on_mouse_event(move |e: &gpui::TouchDragEvent, phase, window, cx| {
                            if !phase.bubble() {
                                return;
                            }
                            match e.phase {
                                gpui::TouchPhase::Started if !window.default_prevented() && hitbox.is_hovered(window) => {
                                    window.prevent_default();
                                    crate::video::press(&key);
                                }
                                gpui::TouchPhase::Moved if crate::video::is_pressed(&key) => {}
                                gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled if crate::video::release(&key) => {}
                                _ => return,
                            }
                            let done = matches!(e.phase, gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled);
                            on_seek(frac(e.position.x).clamp(0., 1.), done, window, cx);
                        });
                    }
                    window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
                        if phase.bubble() && dragging.replace(false) {
                            on_seek(frac(e.position.x), true, window, cx);
                        }
                    });
                },
            )
            .size_full(),
        )
}

/// `.custom-audio-player`: a voice message, or a named clip with its name over the bars.
/// The player's narrowest, where its container leaves the room.
pub const MIN_W: f32 = 240.;

pub fn view(
    att: &vector_core::Attachment,
    p: Option<&Player>,
    duration: u64,
    tags: Option<&Tags>,
    sheet: Option<&crate::lyrics::Sheet>,
    all_tracks: bool,
    transcripts: Option<&crate::transcript::Transcripts>,
    voice_tr: Option<&crate::translation::Translation>,
    narrow_set: &Rc<std::cell::RefCell<HashSet<String>>>,
    select: Option<crate::select::Key>,
    min_w: f32,
    overlay: bool,
    on: Rc<dyn Fn(Act, &mut Window, &mut App)>,
) -> AnyElement {
    if p.is_some_and(|p| p.playing || p.loading || matches!(p.look, Look::Live | Look::Settling))
        || sheet.is_some_and(crate::lyrics::Sheet::moving)
        || transcripts.is_some_and(|t| t.moving(&att.id))
    {
        gpui::keyed_volatile();
    }
    // Per place: the overlay draws the same player narrower than the timeline.
    let id: String = if overlay { format!("over:{}", att.id) } else { att.id.clone() };
    let narrow = narrow_set.borrow().contains(&id);
    let probe = {
        let set = narrow_set.clone();
        gpui::canvas(
            move |b, window, _| {
                let now = f32::from(b.size.width) - 26. <= 380.;
                let mut set = set.borrow_mut();
                if now != set.contains(&id) {
                    if now { set.insert(id.clone()); } else { set.remove(&id); }
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    };
    let chapters = tags.map(|t| t.chapters.as_slice()).filter(|c| c.len() > 1);
    let album = p.and_then(|p| p.album.as_ref());
    let span = match (album, chapters) {
        (Some(a), _) => a.now(duration),
        (None, Some(ch)) => (ch[0].start_ms as u64, ch[0].end_ms.map_or(duration, u64::from)),
        _ => (0, duration),
    };
    let track_idx = album.map_or(-1, |a| a.track);
    let lyrics_btn = tags.and_then(|t| t.lyrics.as_ref()).map(|_| {
        let open = sheet.is_some_and(|s| s.open);
        let on = on.clone();
        div()
            .id(SharedString::from(format!("audio-lyrics-{}", att.id)))
            .tip(if open { t::audio_lyrics_hide() } else { t::audio_lyrics() })
            .size(px(34.))
            .ml(px(10.))
            .flex_shrink_0()
            .rounded(px(8.))
            .border_1()
            .border_color(c(0x363636))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.07)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(Act::Lyrics, w, cx)
            })
            .child(svg().path("icons/align-left.svg").size(px(17.)).text_color(if open {
                tags.and_then(|t| t.accent).unwrap_or(c(PRIMARY))
            } else {
                white_a(0.7)
            }))
    });
    let sheet_el = tags.and_then(|t| t.lyrics.as_ref()).zip(sheet).and_then(|(l, s)| {
        let on = on.clone();
        crate::lyrics::view(
            &att.id,
            l,
            s,
            p.map_or(0, |p| p.position()),
            p.is_some_and(|p| p.playing),
            Rc::new(move |ms, w, cx| on(Act::Line(ms), w, cx)),
        )
    });
    let accent = tags.and_then(|t| t.accent).unwrap_or(c(PRIMARY));
    let art = tags.and_then(|t| t.cover.clone());
    let playing = p.is_some_and(|p| p.playing);
    let loading = p.is_some_and(|p| p.loading);
    let pos = p.map_or(0, |p| p.position()).min(duration.max(1));
    let pos = if duration == 0 { p.map_or(0, |p| p.position()) } else { pos };
    let id = att.id.clone();
    let toggle = on.clone();
    let on_album: Rc<dyn Fn(AlbumAct, &mut Window, &mut App)> = {
        let on = on.clone();
        Rc::new(move |a, w, cx| on(Act::Album(a), w, cx))
    };
    let seek: Rc<dyn Fn(f32, bool, &mut Window, &mut App)> = {
        let on = on.clone();
        Rc::new(move |f, done, w, cx| on(Act::Seek(f, done), w, cx))
    };
    let icon = if loading {
        "icons/loading.svg"
    } else if playing {
        "icons/pause.svg"
    } else {
        "icons/play.svg"
    };
    let button = div()
        .id(SharedString::from(format!("audio-play-{id}")))
        .aria_label(if playing { t::audio_pause() } else { t::audio_play() })
        .size(px(40.))
        .flex_shrink_0()
        .rounded_full()
        .bg(accent)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.opacity(0.93))
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            toggle(Act::Toggle, w, cx)
        })
        .child(
            svg()
                .path(icon)
                .size(px(28.))
                .when(!playing && !loading, |s| s.ml(px(1.4)))
                .text_color(c(0x0a0a0a)),
        );
    let bars = waveform(
        SharedString::from(format!("audio-wave-{id}")),
        p,
        duration,
        accent,
        if (att.name.is_empty() || art.is_some()) && chapters.is_none() { 30. } else { 20. },
        span,
        seek,
    );
    // `artist — track`, else the file's name.
    let title = match tags.and_then(|t| t.title.as_deref()) {
        Some(track) => match tags.and_then(|t| t.artist.as_deref()) {
            Some(artist) => format!("{artist} \u{2014} {track}"), // i18n-exempt: two names
            None => track.to_string(),
        },
        None => crate::kit::one_line(&att.name).into_owned(),
    };
    let now_title = chapters.and_then(|ch| ch.get(track_idx.max(0) as usize)).map(|c| split_title(&c.title).0);
    let title = now_title.unwrap_or(title);
    let transcript = transcripts.and_then(|t| t.get(&att.id));
    let transcribe_btn = transcripts.map(|_| {
        let on = on.clone();
        crate::transcript::button(&att.id, transcript, accent, Rc::new(move |w, cx| on(Act::Transcribe, w, cx)))
    });
    let on_tr = on.clone();
    let transcript_el = transcript.and_then(|t| {
        let on = on.clone();
        crate::transcript::view(
            &att.id,
            t,
            p.map_or(0, |p| p.position()),
            p.is_some_and(|p| p.playing),
            duration,
            select,
            voice_tr,
            transcripts.and_then(|t| t.translated_ats(&att.id)),
            if overlay { &t.over } else { &t.chat },
            Rc::new(move |ms, w, cx| on(Act::SeekTo(ms), w, cx)),
            {
                let on = on_tr.clone();
                Rc::new(move |a, w, cx| on(Act::Translate(a), w, cx))
            },
            {
                let on = on_tr.clone();
                Rc::new(move |w, cx| on(Act::Transcribe, w, cx))
            },
        )
    });
    let middle = if (att.name.is_empty() || art.is_some()) && chapters.is_none() {
        bars.into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(2.))
            .mx(px(8.))
            .child(
                div()
                    .id("audio-filename")
                    .tip(title.clone())
                    .text_size(px(12.))
                    .line_height(px(15.))
                    .text_color(white_a(0.92))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(title),
            )
            .child(div().flex().mx(px(-8.)).child(bars))
            .into_any_element()
    };
    let time = div()
        .min_w(px(72.))
        .flex()
        .justify_end()
        .whitespace_nowrap()
        .text_size(px(10.8))
        .line_height(px(15.12))
        .text_color(white_a(0.55))
        .child(
            div()
                .text_color(if pos > 0 { white_a(0.92) } else { white_a(0.34) })
                .font_features(crate::kit::tabular())
                .child(format_time(pos.saturating_sub(span.0))),
        )
        .child(div().mx(px(4.)).text_color(white_a(0.34)).child("/"))
        .font_features(crate::kit::tabular())
        .child(format_time(span.1.saturating_sub(span.0)));
    let skip = |dir: &'static str, icon: &'static str, act: AlbumAct| {
        let on = on_album.clone();
        div()
            .id(SharedString::from(format!("audio-{dir}-{}", att.id)))
            .aria_label(if dir == "prev" { t::audio_previous() } else { t::audio_next() })
            .size(px(30.))
            .mx(px(2.))
            .flex_shrink_0()
            .rounded(px(8.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.07)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(act, w, cx)
            })
            .child(svg().path(icon).size(px(20.)).text_color(white_a(0.92)))
    };
    let controls = div()
        .flex()
        .items_center()
        .keep_ltr()
        .when(chapters.is_some(), |d| d.child(skip("prev", "icons/skip-back.svg", AlbumAct::Prev)))
        .child(button)
        .when(chapters.is_some(), |d| d.child(skip("next", "icons/skip-forward.svg", AlbumAct::Next)))
        .child(middle)
        .child(time)
        .children(lyrics_btn)
        .children(transcribe_btn);
    let body = match (tags, art) {
        (Some(t), art) if chapters.is_some() => album_view(
            att,
            t,
            art,
            album,
            p.is_some_and(|p| p.playing),
            duration,
            accent,
            all_tracks,
            narrow,
            on_album.clone(),
        )
        .child(controls)
        .into_any_element(),
        (Some(t), Some(art)) => {
            let track = t.title.clone().unwrap_or_else(|| crate::kit::one_line(&att.name).into_owned());
            let byline = [
                t.artist.clone(),
                t.album.clone().filter(|a| Some(a) != t.title.as_ref()),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" \u{b7} ");
            let line = |d: gpui::Div| d.overflow_hidden().text_ellipsis().whitespace_nowrap();
            let words = div()
                .flex_1()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(2.))
                .child(
                    line(div())
                        .id("audio-track-title")
                        .tip(track.clone())
                        .text_size(px(15.75))
                        .line_height(px(19.7))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(white_a(0.92))
                        .child(track),
                )
                .when(!byline.is_empty(), |d| {
                    d.child(
                        line(div())
                            .id("audio-track-byline")
                            .tip(byline.clone())
                            .text_size(px(12.))
                            .line_height(px(15.))
                            .text_color(white_a(0.55))
                            .child(byline),
                    )
                });
            let art_px = if narrow { 64. } else { 128. };
            let (beside, under) = if narrow { (Some(words), None) } else { (None, Some(words)) };
            div()
                .relative()
                .flex()
                .when(narrow, |d| d.flex_col().gap(px(10.)))
                .when(!narrow, |d| d.gap(px(14.)))
                .child(
                    div()
                        .flex()
                        .gap(px(14.))
                        .child(
                    div()
                        .id(SharedString::from(format!("audio-art-{}", att.id)))
                        .aria_label(t::audio_cover_art())
                        .size(px(art_px))
                        .flex_shrink_0()
                        .rounded(px(10.))
                        .overflow_hidden()
                        .cursor(gpui::CursorStyle::PointingHand)
                        .on_click({
                            let on = on.clone();
                            move |_, w, cx| {
                                cx.stop_propagation();
                                on(Act::Art, w, cx)
                            }
                        })
                        .bg(c(0x262626))
                        .shadow(vec![gpui::BoxShadow {
                            color: ca(0, 0, 0, 0.35),
                            offset: point(px(0.), px(4.)),
                            blur_radius: px(14.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                        .child(crate::pic::img(art).size_full().rounded(px(10.))),
                        )
                        .children(beside.map(|w| div().flex_1().min_w_0().flex().child(w.min_w_0()))),
                )
                .map(|d| match under {
                    None => d.child(controls),
                    Some(w) => d.child(div().flex_1().min_w_0().flex().flex_col().child(w).child(controls)),
                })
                .into_any_element()
        }
        _ => controls.into_any_element(),
    };
    div()
        .id(SharedString::from(format!("audio-{id}")))
        .relative()
        .overflow_hidden()
        .w(px(500.))
        .max_w_full()
        .min_w(px(min_w))
        .px(px(12.))
        .py(px(10.))
        .bg(c(0x161616))
        .border_1()
        .border_color(c(0x262626))
        .rounded(px(12.))
        .hover(|s| s.bg(c(0x1d1d1d)).border_color(c(0x363636)))
        .child(probe)
        .children(glows(tags, sheet.map_or(0., |s| s.reveal())))
        .child(body)
        .children(sheet_el)
        .children(transcript_el)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_over_the_main_one_keeps_players_moving_when_it_stops() {
        let mut audio = Audio::default();
        let p = audio.player_mut("m", "a");
        (p.look, p.lift) = (Look::Settling, 100.);
        assert!(audio.tick());
        let lift = audio.players["a"].lift;
        assert!(audio.tick_over());
        assert_eq!(audio.players["a"].lift, lift, "the main window stepped this frame");
        audio.ticked = None;
        audio.players.get_mut("a").unwrap().lift = 100.;
        assert!(audio.tick_over());
        assert!(audio.players["a"].lift < 100.);
    }

    fn png(shade: u8) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(8, 8, image::Rgba([shade, 0, 0, 255])).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    fn read(audio: &mut Audio, att: &str, shade: u8) -> Vec<Arc<RenderImage>> {
        audio.read_file_tags(att.to_string(), Some(remote_tags("t".into(), "a".into(), Some(png(shade)))))
    }

    #[test]
    fn cover_art_is_shared_and_only_so_much_is_kept() {
        let mut audio = Audio::default();
        assert!(read(&mut audio, "a", 1).is_empty());
        assert!(read(&mut audio, "b", 1).is_empty());
        let cover = |audio: &Audio, att: &str| audio.tags(att).unwrap().cover.clone();
        assert!(Arc::ptr_eq(&cover(&audio, "a").unwrap(), &cover(&audio, "b").unwrap()));
        for i in 2..=ART_KEPT as u8 {
            assert!(read(&mut audio, &i.to_string(), i).is_empty());
        }
        // One past the cap: the oldest picture goes, once, from both files that carry it.
        assert_eq!(read(&mut audio, "new", 200).len(), 3);
        assert!(cover(&audio, "a").is_none() && cover(&audio, "b").is_none());
        assert_eq!(audio.tags("a").unwrap().title.as_deref(), Some("t"));
        let input = AudioInputSpec::File("x".into());
        audio.want_tags("a", &input);
        audio.want_tags("new", &input);
        assert_eq!(audio.queue.len(), 1);
    }
}

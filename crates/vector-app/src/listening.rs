//! What a music app is playing, for the Listening activity. Off until the user turns it on, and
//! read only from dedicated music apps, by the id the OS reports for the player: never a browser,
//! a generic video player or a file opened in a viewer.
//!
//! macOS hears Spotify and Apple Music through the notifications they broadcast; Linux reads MPRIS
//! over D-Bus; Windows reads the system's media sessions.

use std::sync::Mutex;

use vector_core::presence::Activity;

/// A track as a player reports it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// The player, as the OS names it: a bundle id, an MPRIS bus name, an AppUserModelId.
    pub player: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub playing: bool,
    /// Vector's own player: the file playing, by hash, so viewers holding it draw its cover.
    pub file: Option<String>,
    /// The track's page or URI as the player names it (`spotify:track:…`, MPRIS `xesam:url`).
    pub link: Option<String>,
    /// The player's cover URL, used only when it's on the service's CDN.
    pub art_url: Option<String>,
    /// Apple's catalogue id, when the player names it.
    pub store_id: Option<u64>,
}

/// Dedicated music apps, by a fragment of the id each OS reports. Browsers, video players and
/// viewers are never on it, and nothing a user removes can bring one back.
const MUSIC_APPS: &[&str] = &[
    "spotify",
    "com.apple.music",
    "applemusic",
    "tidal",
    "deezer",
    "youtube-music",
    "youtubemusic",
    "amazon.music",
    "amazonmusic",
    "qobuz",
    "plexamp",
    "foobar2000",
    "cider",
    "rhythmbox",
    "strawberry",
    "elisa",
    "lollypop",
    "audacious",
    "clementine",
    "amarok",
    "feishin",
    "supersonic",
    "spotube",
];

/// Never music, whatever else their id contains.
const NEVER: &[&str] = &[
    "chrome", "chromium", "firefox", "safari", "edge", "brave", "opera", "vivaldi", "webkit", "vlc", "mpv",
    "quicktime", "preview", "wmplayer", "zunemusic", "zunevideo", "totem", "celluloid", "kodi", "plex.media", "netflix",
];

pub fn is_music_app(player: &str) -> bool {
    let lower = player.to_ascii_lowercase();
    // MPRIS names every player under one prefix: judge the player's own part.
    let p = lower.strip_prefix("org.mpris.mediaplayer2.").unwrap_or(&lower);
    !NEVER.iter().any(|n| p.contains(n)) && MUSIC_APPS.iter().any(|m| p.contains(m))
}

/// The player id Vector's own music player reports under.
pub const OWN_PLAYER: &str = "vector";

/// What Vector's own player is on, and when it was read (ms); it wins over other apps while it plays.
static OWN: Mutex<Option<(Track, u64)>> = Mutex::new(None);

/// The same track, playing or paused alike, and where it stands within 2 s of where it should.
fn steady(a: &Track, at: u64, b: &Track, now: u64) -> bool {
    let predicted = if a.playing { a.position_ms + now.saturating_sub(at) } else { a.position_ms };
    a.player == b.player && a.title == b.title && a.artist == b.artist && a.playing == b.playing && predicted.abs_diff(b.position_ms) <= 2_000
}

/// Vector's own player, read on each redraw: only a change reaches [`report`].
pub fn own(track: Option<Track>) {
    let now = vector_core::clock::now_ms();
    let mut held = OWN.lock().unwrap_or_else(|e| e.into_inner());
    let same = match (&*held, &track) {
        (None, None) => true,
        (Some((a, at)), Some(b)) => steady(a, *at, b, now),
        _ => false,
    };
    if same {
        return;
    }
    *held = track.clone().map(|t| (t, now));
    drop(held);
    // Read on each redraw: whether Listening is on is the backend's to check.
    crate::presence::send("own_track", move || {
        if wanted() {
            send(track.filter(|t| t.playing || LAST.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|(l, _)| l.player == OWN_PLAYER)));
        }
    });
}

fn own_playing() -> bool {
    OWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|(t, _)| t.playing)
}

/// The last track reported, and when (ms), so a steady track sends nothing.
static LAST: Mutex<Option<(Track, u64)>> = Mutex::new(None);

/// Whether Listening is on for anyone: until it is, players aren't read at all.
pub fn wanted() -> bool {
    vector_core::presence::config::load().is_some_and(|c| c.act.listening.contacts || c.act.listening.communities)
}

/// A player's latest. Sends a change, a pause or resume, or a seek of over 2 s; a track that
/// simply plays on is drawn by viewers from where it started.
pub fn report(track: Option<Track>) {
    if own_playing() {
        return;
    }
    send(track.filter(|t| is_music_app(&t.player)));
}

fn send(track: Option<Track>) {
    let track = track.filter(|t| !t.title.trim().is_empty());
    let now = vector_core::clock::now_ms();
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let unchanged = match (&*last, &track) {
        (None, None) => true,
        (Some((a, at)), Some(b)) => steady(a, *at, b, now),
        _ => false,
    };
    if unchanged {
        return;
    }
    *last = track.clone().map(|t| (t, now));
    drop(last);
    let generation = GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    let Some(t) = track else {
        crate::presence::send("set_listening", || vector_core::presence::set_listening(None));
        return;
    };
    let query = crate::backend::musicrefs::Query {
        player: t.player.clone(),
        title: t.title.clone(),
        artist: t.artist.clone(),
        album: t.album.clone(),
        duration_ms: t.duration_ms,
        link: t.link.clone(),
        art: t.art_url.clone(),
        store_id: t.store_id,
    };
    let _ = crate::backend::run(async move {
        let refs = crate::backend::musicrefs::resolve(query).await;
        // A newer change went out while this one was looked up.
        if GENERATION.load(std::sync::atomic::Ordering::Relaxed) != generation {
            return;
        }
        let art = (t.file.is_some() || refs.art.is_some()).then(|| vector_core::presence::wire::Art { th: None, url: refs.art, file: t.file });
        let activity = Activity::Listening {
            title: t.title,
            artist: t.artist.filter(|a| !a.is_empty()),
            album: t.album.filter(|a| !a.is_empty()),
            dur: t.duration_ms,
            anchor: now,
            pos: t.position_ms.min(if t.duration_ms > 0 { t.duration_ms } else { u64::MAX }),
            paused: !t.playing,
            art,
            src: Some("system".into()),
            player: Some(t.player),
            link: refs.link,
        };
        crate::presence::send("set_listening", move || vector_core::presence::set_listening(Some(activity)));
    });
}

/// Apple's catalogue id in a store link Music reports (`…?i=123`, `…/id123`, `…/song/…/123`).
pub fn store_id_of(url: &str) -> Option<u64> {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let (head, query) = url.split_once('?').unwrap_or((url, ""));
    let from_query = query.split('&').find_map(|kv| kv.strip_prefix("i="));
    let tail = head.rsplit('/').next().unwrap_or("");
    let raw = from_query.or_else(|| tail.strip_prefix("id")).or(Some(tail))?;
    let n = digits(raw);
    (n > 0 && n == raw.len() && n <= 19).then(|| raw.parse().ok()).flatten()
}

/// Bumped per change sent, so a slow lookup never publishes over a newer state.
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Start listening to the platform's players. Idempotent.
pub fn start() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(platform::start);
    crate::presence::send("listening_catch_up", catch_up);
}

/// Whether Listening was on at the last look, so turning it on reads the players once.
static WAS_WANTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Players that announce only changes: read what they're on now, once, when Listening comes on
/// (at launch too, once the synced settings are in).
fn catch_up() {
    let now = wanted();
    if now && !WAS_WANTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        platform::read_now();
    } else if !now {
        WAS_WANTED.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// One line of a player's own script output: state, title, artist, album, duration ms,
/// position ms and track id, split by U+001F.
pub fn parse_scripted(player: &str, out: &str) -> Option<Track> {
    let f: Vec<&str> = out.trim_end_matches(['\n', '\r']).split('\u{1f}').collect();
    let [state, title, artist, album, dur, pos, id] = f.as_slice() else { return None };
    if !matches!(*state, "playing" | "paused") || title.is_empty() {
        return None;
    }
    let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
    Some(Track {
        player: player.to_string(),
        title: title.to_string(),
        artist: some(artist),
        album: some(album),
        duration_ms: dur.parse().unwrap_or(0),
        position_ms: pos.parse().unwrap_or(0),
        playing: *state == "playing",
        link: some(id),
        ..Default::default()
    })
}

#[cfg(target_os = "macos")]
mod platform {
    use super::Track;
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2_foundation::{NSDictionary, NSDistributedNotificationCenter, NSNotification, NSNumber, NSObject, NSString};
    use std::ptr::NonNull;

    /// (notification, the player's bundle id). Each app broadcasts its own state on every change.
    const SOURCES: [(&str, &str); 2] = [
        ("com.spotify.client.PlaybackStateChanged", "com.spotify.client"), // i18n-exempt: notification names
        ("com.apple.Music.playerInfo", "com.apple.Music"), // i18n-exempt: notification names
    ];

    fn text(info: &NSDictionary<NSString, NSObject>, key: &str) -> Option<String> {
        let v = info.objectForKey(&NSString::from_str(key))?;
        let s = v.downcast::<NSString>().ok()?;
        Some(s.to_string())
    }

    fn number(info: &NSDictionary<NSString, NSObject>, key: &str) -> Option<f64> {
        let v = info.objectForKey(&NSString::from_str(key))?;
        Some(v.downcast::<NSNumber>().ok()?.doubleValue())
    }

    fn track(player: &str, info: &NSDictionary<NSString, NSObject>) -> Option<Track> {
        let state = text(info, "Player State")?; // i18n-exempt: the player's own field names
        if state == "Stopped" { // i18n-exempt: the player's own field names
            return None;
        }
        // Spotify's Duration is in ms and its position in s; Music's Total Time is in ms.
        let duration_ms = number(info, "Duration").or_else(|| number(info, "Total Time")).unwrap_or(0.) as u64; // i18n-exempt: the player's own field names
        let position_ms = (number(info, "Playback Position").unwrap_or(0.) * 1000.) as u64; // i18n-exempt: the player's own field names
        Some(Track {
            player: player.to_string(),
            title: text(info, "Name")?, // i18n-exempt: the player's own field names
            artist: text(info, "Artist"), // i18n-exempt: the player's own field names
            album: text(info, "Album"), // i18n-exempt: the player's own field names
            duration_ms,
            position_ms,
            playing: state == "Playing", // i18n-exempt: the player's own field names
            link: text(info, "Track ID"), // i18n-exempt: the player's own field names
            store_id: text(info, "Store URL").as_deref().and_then(super::store_id_of), // i18n-exempt: the player's own field names
            ..Default::default()
        })
    }

    /// AppleScript for each player: nothing unless it's already running, so it's never launched.
    const SCRIPTS: [(&str, &str); 2] = [
        // i18n-exempt: AppleScript source
        ("com.spotify.client", r#"if application id "com.spotify.client" is running then
tell application id "com.spotify.client"
set d to ASCII character 31
set s to player state as text
if s is "stopped" then return ""
set t to current track
return s & d & (name of t) & d & (artist of t) & d & (album of t) & d & ((duration of t) as integer as text) & d & ((player position * 1000) as integer as text) & d & (id of t)
end tell
end if
return """#),
        // i18n-exempt: AppleScript source
        ("com.apple.Music", r#"if application id "com.apple.Music" is running then
tell application id "com.apple.Music"
set d to ASCII character 31
set s to player state as text
if s is "stopped" then return ""
try
set t to current track
return s & d & (name of t) & d & (artist of t) & d & (album of t) & d & ((duration of t * 1000) as integer as text) & d & ((player position * 1000) as integer as text) & d & ""
end try
end tell
end if
return """#),
    ];

    /// Asks each running player what it's on, off the UI thread: an Apple Event can block.
    pub fn read_now() {
        crate::thread::spawn(|| {
            let mut found = None;
            for (player, script) in SCRIPTS {
                let Ok(out) = std::process::Command::new("/usr/bin/osascript").arg("-e").arg(script).output() else { continue };
                if let Some(t) = super::parse_scripted(player, &String::from_utf8_lossy(&out.stdout)) {
                    let playing = t.playing;
                    found = Some(t);
                    if playing {
                        break;
                    }
                }
            }
            if found.is_some() {
                super::report(found);
            }
        });
    }

    pub fn start() {
        let center = NSDistributedNotificationCenter::defaultCenter();
        for (name, player) in SOURCES {
            let block = RcBlock::new(move |note: NonNull<NSNotification>| {
                if !super::wanted() {
                    return;
                }
                let note = unsafe { note.as_ref() };
                let info: Option<Retained<NSDictionary<NSString, NSObject>>> =
                    note.userInfo().map(|d| unsafe { Retained::cast_unchecked(d) });
                super::report(info.and_then(|i| track(player, &i)));
            });
            let observer = unsafe {
                center.addObserverForName_object_queue_usingBlock(Some(&NSString::from_str(name)), None, None, &block)
            };
            // Observers live as long as the app does.
            std::mem::forget(observer);
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::Track;
    use std::collections::HashMap;
    use zbus::blocking::{Connection, Proxy};
    use zvariant::OwnedValue;

    fn read(conn: &Connection, bus: &str) -> Option<Track> {
        let p = Proxy::new(conn, bus, "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player").ok()?;
        let status: String = p.get_property("PlaybackStatus").ok()?;
        if status == "Stopped" { // i18n-exempt: the player's own field names
            return None;
        }
        let meta: HashMap<String, OwnedValue> = p.get_property("Metadata").ok()?; // i18n-exempt: the player's own field names
        let s = |k: &str| meta.get(k).and_then(|v| String::try_from(v.clone()).ok());
        let artist = meta
            .get("xesam:artist")
            .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
            .map(|a| a.join(", "))
            .or_else(|| s("xesam:artist"));
        let length_us = meta
            .get("mpris:length")
            .and_then(|v| i64::try_from(v.clone()).ok().or_else(|| u64::try_from(v.clone()).ok().map(|n| n as i64)))
            .unwrap_or(0);
        let position_us: i64 = p.get_property("Position").unwrap_or(0); // i18n-exempt: the player's own field names
        Some(Track {
            player: bus.to_string(),
            title: s("xesam:title")?,
            artist,
            album: s("xesam:album"),
            duration_ms: (length_us.max(0) / 1000) as u64,
            position_ms: (position_us.max(0) / 1000) as u64,
            playing: status == "Playing", // i18n-exempt: the player's own field names
            link: s("xesam:url").or_else(|| meta.get("mpris:trackid").and_then(|v| zvariant::OwnedObjectPath::try_from(v.clone()).ok()).map(|p| p.to_string())),
            art_url: s("mpris:artUrl"),
            ..Default::default()
        })
    }

    /// The poll already reads the current state.
    pub fn read_now() {}

    fn poll(conn: &Connection) -> Option<Track> {
        let dbus = Proxy::new(conn, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus").ok()?;
        let names: Vec<String> = dbus.call("ListNames", &()).ok()?;
        let tracks: Vec<Track> = names
            .iter()
            .filter(|n| n.starts_with("org.mpris.MediaPlayer2.") && super::is_music_app(n))
            .filter_map(|n| read(conn, n))
            .collect();
        tracks.iter().find(|t| t.playing).or(tracks.first()).cloned()
    }

    pub fn start() {
        crate::thread::spawn(|| {
            let Ok(conn) = Connection::session() else { return };
            loop {
                if super::wanted() {
                    super::report(poll(&conn));
                } else {
                    super::report(None);
                }
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
        });
    }
}

#[cfg(windows)]
mod platform {
    use super::Track;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };

    /// The poll already reads the current state.
    pub fn read_now() {}

    fn poll() -> windows::core::Result<Option<Track>> {
        let manager = Manager::RequestAsync()?.join()?;
        let mut best: Option<Track> = None;
        for session in manager.GetSessions()? {
            let player = session.SourceAppUserModelId()?.to_string();
            if !super::is_music_app(&player) {
                continue;
            }
            let props = session.TryGetMediaPropertiesAsync()?.join()?;
            let status = session.GetPlaybackInfo()?.PlaybackStatus()?;
            if status != Status::Playing && status != Status::Paused {
                continue;
            }
            let timeline = session.GetTimelineProperties()?;
            // TimeSpans count 100 ns.
            let ms = |t: windows::Foundation::TimeSpan| (t.Duration.max(0) / 10_000) as u64;
            let t = Track {
                player,
                title: props.Title()?.to_string(),
                artist: Some(props.Artist()?.to_string()),
                album: Some(props.AlbumTitle()?.to_string()),
                duration_ms: ms(timeline.EndTime()?),
                position_ms: ms(timeline.Position()?),
                playing: status == Status::Playing,
                ..Default::default()
            };
            if t.playing || best.is_none() {
                best = Some(t);
            }
        }
        Ok(best)
    }

    pub fn start() {
        crate::thread::spawn(|| loop {
            if super::wanted() {
                super::report(poll().ok().flatten());
            } else {
                super::report(None);
            }
            std::thread::sleep(std::time::Duration::from_secs(3));
        });
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod platform {
    pub fn start() {}
    pub fn read_now() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_players_scripted_state_reads_as_a_track() {
        let t = parse_scripted("com.spotify.client", "playing\u{1f}Just Keep Watching\u{1f}Tate McRae\u{1f}F1 The Album\u{1f}142551\u{1f}119600\u{1f}spotify:track:2yWlGEgEfPot0lv3OAjuG3\n").unwrap();
        assert_eq!((t.title.as_str(), t.duration_ms, t.position_ms, t.playing), ("Just Keep Watching", 142_551, 119_600, true));
        assert_eq!(t.link.as_deref(), Some("spotify:track:2yWlGEgEfPot0lv3OAjuG3"));
        let music = parse_scripted("com.apple.Music", "paused\u{1f}Song\u{1f}\u{1f}\u{1f}200000\u{1f}0\u{1f}").unwrap();
        assert_eq!((music.artist, music.link, music.playing), (None, None, false));
        assert!(parse_scripted("com.spotify.client", "").is_none());
        assert!(parse_scripted("com.spotify.client", "stopped\u{1f}a\u{1f}b\u{1f}c\u{1f}1\u{1f}0\u{1f}x").is_none());
    }

    #[test]
    fn store_ids_from_music_links() {
        assert_eq!(store_id_of("itms://itunes.com/album?p=697194953&i=697195462"), Some(697195462));
        assert_eq!(store_id_of("https://music.apple.com/us/song/harder-better/697195787"), Some(697195787));
        assert_eq!(store_id_of("itms://itunes.apple.com/us/album/id697194953"), Some(697194953));
        assert_eq!(store_id_of("itms://itunes.com/link?n=Song&an=Artist"), None);
        assert_eq!(store_id_of(""), None);
    }

    #[test]
    fn only_dedicated_music_apps_count() {
        for yes in ["com.spotify.client", "com.apple.Music", "org.mpris.MediaPlayer2.spotify", "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "org.mpris.MediaPlayer2.tidal-hifi", "foobar2000.exe"] {
            assert!(is_music_app(yes), "{yes}");
        }
        for no in ["org.mpris.MediaPlayer2.firefox.instance_1_2", "com.google.Chrome", "org.mpris.MediaPlayer2.vlc", "com.apple.QuickTimePlayerX", "com.apple.Preview", "MSEdge", "org.mpris.MediaPlayer2.chromium.instance9", "org.mpris.MediaPlayer2.mpv"] {
            assert!(!is_music_app(no), "{no}");
        }
    }
}

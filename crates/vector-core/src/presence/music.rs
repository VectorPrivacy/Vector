//! Streaming services a Listening activity may point at: a canonical track link and a cover
//! hosted by the service. Only references travel; every receiver checks them against the
//! service's own hosts, so a slot can't make viewers fetch from anywhere else.

use url::Url;

/// The longest link or cover URL a slot carries.
pub const URL_MAX: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Spotify,
    AppleMusic,
    Tidal,
    Deezer,
    YouTubeMusic,
    AmazonMusic,
    Qobuz,
}

impl Service {
    /// The service's own name, shown as "Play on …": brand names are never translated.
    pub fn name(self) -> &'static str {
        match self {
            Service::Spotify => "Spotify", // i18n-exempt: brand names
            Service::AppleMusic => "Apple Music", // i18n-exempt: brand names
            Service::Tidal => "TIDAL", // i18n-exempt: brand names
            Service::Deezer => "Deezer", // i18n-exempt: brand names
            Service::YouTubeMusic => "YouTube Music", // i18n-exempt: brand names
            Service::AmazonMusic => "Amazon Music", // i18n-exempt: brand names
            Service::Qobuz => "Qobuz", // i18n-exempt: brand names
        }
    }

    /// Hosts its track pages live on.
    fn link_hosts(self) -> &'static [&'static str] {
        match self {
            Service::Spotify => &["open.spotify.com"],
            Service::AppleMusic => &["music.apple.com"],
            Service::Tidal => &["tidal.com", "listen.tidal.com"],
            Service::Deezer => &["www.deezer.com", "deezer.com"],
            Service::YouTubeMusic => &["music.youtube.com"],
            Service::AmazonMusic => &[
                "music.amazon.com",
                "music.amazon.co.uk",
                "music.amazon.de",
                "music.amazon.fr",
                "music.amazon.it",
                "music.amazon.es",
                "music.amazon.ca",
                "music.amazon.co.jp",
                "music.amazon.com.au",
                "music.amazon.com.br",
                "music.amazon.com.mx",
                "music.amazon.in",
            ],
            Service::Qobuz => &["open.qobuz.com", "play.qobuz.com"],
        }
    }

    const ALL: [Service; 7] =
        [Service::Spotify, Service::AppleMusic, Service::Tidal, Service::Deezer, Service::YouTubeMusic, Service::AmazonMusic, Service::Qobuz];
}

/// Cover CDNs: an exact host, or a suffix starting with a dot. Apple's covers stand in for any
/// service whose own art can't be reached, so they're allowed whatever the link.
const ART_HOSTS: &[&str] = &[
    "i.scdn.co",
    ".spotifycdn.com",
    ".mzstatic.com",
    "resources.tidal.com",
    ".dzcdn.net",
    "lh3.googleusercontent.com",
    ".ggpht.com",
    "i.ytimg.com",
    "m.media-amazon.com",
    "images-na.ssl-images-amazon.com",
    "static.qobuz.com",
];

/// The service a player app streams from, by the id its OS reports. Local players have none.
pub fn service_for_player(player: &str) -> Option<Service> {
    let p = player.to_ascii_lowercase();
    let p = p.strip_prefix("org.mpris.mediaplayer2.").unwrap_or(&p);
    if p.contains("spotify") || p.contains("spotube") {
        Some(Service::Spotify)
    } else if p.contains("com.apple.music") || p.contains("applemusic") || p.contains("cider") {
        Some(Service::AppleMusic)
    } else if p.contains("tidal") {
        Some(Service::Tidal)
    } else if p.contains("deezer") {
        Some(Service::Deezer)
    } else if p.contains("youtube-music") || p.contains("youtubemusic") {
        Some(Service::YouTubeMusic)
    } else if p.contains("amazon.music") || p.contains("amazonmusic") {
        Some(Service::AmazonMusic)
    } else if p.contains("qobuz") {
        Some(Service::Qobuz)
    } else {
        None
    }
}

fn plain_https(s: &str) -> Option<Url> {
    if s.len() > URL_MAX {
        return None;
    }
    let u = Url::parse(s).ok()?;
    (u.scheme() == "https" && u.username().is_empty() && u.password().is_none() && u.port().is_none()).then_some(u)
}

fn host_of(u: &Url) -> Option<String> {
    match u.host()? {
        url::Host::Domain(d) => Some(d.trim_end_matches('.').to_ascii_lowercase()),
        _ => None,
    }
}

/// Which service a track link is on, when it is on one.
pub fn service_of_link(link: &str) -> Option<Service> {
    let u = plain_https(link)?;
    let host = host_of(&u)?;
    Service::ALL.into_iter().find(|s| s.link_hosts().contains(&host.as_str()))
}

/// A cover URL viewers may fetch: https on a service's CDN, nothing else.
pub fn art_ok(url: &str) -> Option<String> {
    let u = plain_https(url)?;
    let host = host_of(&u)?;
    let ok = ART_HOSTS.iter().any(|h| match h.strip_prefix('.') {
        Some(suffix) => host.ends_with(h) && host.len() > h.len() || host == suffix,
        None => host == *h,
    });
    ok.then(|| u.to_string()).filter(|s| s.len() <= URL_MAX)
}

fn id_ok(id: &str, max: usize) -> bool {
    !id.is_empty() && id.len() <= max && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// The track's canonical page: tracking parameters and locale prefixes gone, so every viewer
/// gets the same link whatever the sender's app added. Accepts the services' own URIs too
/// (`spotify:track:…`, MPRIS's `/com/spotify/track/…`). None for anything that isn't a track
/// page on a known service.
pub fn canonical_link(raw: &str) -> Option<String> {
    let raw = raw.trim();
    for prefix in ["spotify:track:", "/com/spotify/track/"] {
        if let Some(id) = raw.strip_prefix(prefix) {
            return id_ok(id, 32).then(|| format!("https://open.spotify.com/track/{id}"));
        }
    }
    let u = plain_https(raw)?;
    let service = service_of_link(raw)?;
    let host = host_of(&u)?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    // The id after `kind` anywhere in the path: locale and slug segments vary.
    let after = |kind: &str| segs.windows(2).find(|w| w[0] == kind).map(|w| w[1]);
    let query = |k: &str| u.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());
    let out = match service {
        Service::Spotify => {
            let (kind, id) = ["track", "episode"].iter().find_map(|k| after(k).map(|id| (*k, id)))?;
            id_ok(id, 32).then(|| format!("https://open.spotify.com/{kind}/{id}"))
        }
        Service::AppleMusic => {
            let cc = segs.first().filter(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_lowercase())).copied().unwrap_or("us");
            let song = query("i").filter(|i| i.bytes().all(|b| b.is_ascii_digit()) && i.len() <= 20).or_else(|| {
                (segs.iter().any(|s| *s == "song")).then(|| segs.last().copied()).flatten().filter(|i| i.bytes().all(|b| b.is_ascii_digit()) && i.len() <= 20).map(str::to_string)
            })?;
            Some(format!("https://music.apple.com/{cc}/song/{song}"))
        }
        Service::Tidal => {
            let id = after("track")?;
            (id_ok(id, 20) && id.bytes().all(|b| b.is_ascii_digit())).then(|| format!("https://tidal.com/browse/track/{id}"))
        }
        Service::Deezer => {
            let id = after("track")?;
            (id_ok(id, 20) && id.bytes().all(|b| b.is_ascii_digit())).then(|| format!("https://www.deezer.com/track/{id}"))
        }
        Service::YouTubeMusic => {
            let v = query("v")?;
            (segs.first() == Some(&"watch") && id_ok(&v, 16)).then(|| format!("https://music.youtube.com/watch?v={v}"))
        }
        Service::AmazonMusic => {
            let album = after("albums")?;
            let track = query("trackAsin").filter(|t| id_ok(t, 16));
            id_ok(album, 16).then(|| match track {
                Some(t) => format!("https://{host}/albums/{album}?trackAsin={t}"),
                None => format!("https://{host}/albums/{album}"),
            })
        }
        Service::Qobuz => {
            let id = after("track")?;
            (id_ok(id, 20) && id.bytes().all(|b| b.is_ascii_digit())).then(|| format!("https://open.qobuz.com/track/{id}"))
        }
    }?;
    (out.len() <= URL_MAX).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_become_canonical_track_pages() {
        let cases = [
            ("spotify:track:4cOdK2wGLETKBW3PvgPWqT", "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT"),
            ("/com/spotify/track/4cOdK2wGLETKBW3PvgPWqT", "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT"),
            ("https://open.spotify.com/intl-de/track/4cOdK2wGLETKBW3PvgPWqT?si=abc123", "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT"),
            ("https://music.apple.com/gb/album/one-more-time/697194953?i=697195462&uo=4", "https://music.apple.com/gb/song/697195462"),
            ("https://music.apple.com/us/song/harder-better-faster-stronger/697195787", "https://music.apple.com/us/song/697195787"),
            ("https://tidal.com/browse/track/77646169?u", "https://tidal.com/browse/track/77646169"),
            ("https://listen.tidal.com/track/77646169", "https://tidal.com/browse/track/77646169"),
            ("https://www.deezer.com/fr/track/3135556", "https://www.deezer.com/track/3135556"),
            ("https://music.youtube.com/watch?v=dQw4w9WgXcQ&list=RDAMVM", "https://music.youtube.com/watch?v=dQw4w9WgXcQ"),
            ("https://music.amazon.co.uk/albums/B00ABC1234?trackAsin=B00XYZ9876&ref=x", "https://music.amazon.co.uk/albums/B00ABC1234?trackAsin=B00XYZ9876"),
            ("https://play.qobuz.com/track/12345678", "https://open.qobuz.com/track/12345678"),
        ];
        for (raw, want) in cases {
            assert_eq!(canonical_link(raw).as_deref(), Some(want), "{raw}");
        }
    }

    #[test]
    fn anything_else_is_no_link() {
        for raw in [
            "http://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT",
            "https://open.spotify.com.evil.example/track/4cOdK2wGLETKBW3PvgPWqT",
            "https://user@open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT",
            "https://open.spotify.com:8443/track/4cOdK2wGLETKBW3PvgPWqT",
            "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M",
            "https://open.spotify.com/track/../../etc",
            "https://music.apple.com/us/album/discovery/697194953",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "file:///home/me/song.flac",
            "spotify:track:",
            "spotify:track:abc/../x",
        ] {
            assert_eq!(canonical_link(raw), None, "{raw}");
        }
    }

    #[test]
    fn covers_only_from_service_cdns() {
        for ok in [
            "https://i.scdn.co/image/ab67616d0000b273",
            "https://image-cdn-fa.spotifycdn.com/image/ab67616d00001e02",
            "https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/x.jpg/256x256bb.jpg",
            "https://resources.tidal.com/images/a/b/c/640x640.jpg",
            "https://cdn-images.dzcdn.net/images/cover/5718/250x250-000000-80-0-0.jpg",
            "https://lh3.googleusercontent.com/abc=w544-h544",
            "https://m.media-amazon.com/images/I/51.jpg",
            "https://static.qobuz.com/images/covers/a.jpg",
        ] {
            assert!(art_ok(ok).is_some(), "{ok}");
        }
        for no in [
            "http://i.scdn.co/image/x",
            "https://i.scdn.co.evil.example/x",
            "https://evilmzstatic.com/x.jpg",
            "https://127.0.0.1/x.jpg",
            "https://i.scdn.co:444/x",
            "https://open.spotify.com/image/x",
            "file:///tmp/cover.jpg",
        ] {
            assert!(art_ok(no).is_none(), "{no}");
        }
    }

    #[test]
    fn players_map_to_their_service() {
        assert_eq!(service_for_player("com.spotify.client"), Some(Service::Spotify));
        assert_eq!(service_for_player("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), Some(Service::Spotify));
        assert_eq!(service_for_player("com.apple.Music"), Some(Service::AppleMusic));
        assert_eq!(service_for_player("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"), Some(Service::AppleMusic));
        assert_eq!(service_for_player("org.mpris.MediaPlayer2.tidal-hifi"), Some(Service::Tidal));
        assert_eq!(service_for_player("org.mpris.MediaPlayer2.youtube-music"), Some(Service::YouTubeMusic));
        assert_eq!(service_for_player("org.mpris.MediaPlayer2.rhythmbox"), None);
        assert_eq!(service_for_player("foobar2000.exe"), None);
        assert_eq!(service_of_link("https://music.apple.com/us/song/1"), Some(Service::AppleMusic));
    }
}

//! A streaming track's page and cover, found once per track and sent as references only.
//!
//! The player's own link or cover comes first. A missing cover is asked of the service's public
//! oEmbed/API, then of Apple's public catalogue by title and artist, which also gives Apple
//! Music tracks their page. Every lookup goes through [`vector_core::net::proxied_request`], so
//! the media proxy setting covers it. Local players get nothing.

use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::Value;
use vector_core::presence::music::{self, Service};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refs {
    pub link: Option<String>,
    pub art: Option<String>,
}

/// What the player itself said about the track.
#[derive(Clone, Debug, Default)]
pub struct Query {
    pub player: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: u64,
    pub link: Option<String>,
    pub art: Option<String>,
    /// Apple's catalogue id, when the player names it.
    pub store_id: Option<u64>,
}

impl Query {
    fn key(&self) -> String {
        format!("{}\u{1f}{}\u{1f}{}\u{1f}{}", self.player, self.title, self.artist.as_deref().unwrap_or(""), self.album.as_deref().unwrap_or(""))
    }
}

/// Answered tracks: a session plays a few hundred at most, and a pause, seek or resume asks again.
static KNOWN: Mutex<Option<HashMap<String, Refs>>> = Mutex::new(None);
const KNOWN_MAX: usize = 256;

/// The cached answer, without any lookup.
pub fn known(q: &Query) -> Option<Refs> {
    KNOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(&q.key()).cloned()
}

fn remember(q: &Query, refs: &Refs) {
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let map = known.get_or_insert_with(HashMap::new);
    if map.len() >= KNOWN_MAX {
        map.clear();
    }
    map.insert(q.key(), refs.clone());
}

/// The player's own references, checked; what a lookup can't improve on is final.
fn from_player(q: &Query, service: Service) -> Refs {
    Refs {
        link: q.link.as_deref().and_then(music::canonical_link).filter(|l| music::service_of_link(l) == Some(service)),
        art: q.art.as_deref().and_then(music::art_ok),
    }
}

pub async fn resolve(q: Query) -> Refs {
    let Some(service) = music::service_for_player(&q.player) else { return Refs::default() };
    if let Some(hit) = known(&q) {
        return hit;
    }
    let mut refs = from_player(&q, service);
    // A lookup that got no answer isn't remembered, so the next change tries again.
    let mut answered = true;
    if refs.art.is_none() {
        if let Some(link) = refs.link.clone() {
            match service_art(service, &link).await {
                Ok(art) => refs.art = art,
                Err(()) => answered = false,
            }
        }
    }
    let wants_link = service == Service::AppleMusic && refs.link.is_none();
    if refs.art.is_none() || wants_link {
        match catalogue(&q).await {
            Ok(Some(hit)) => {
                refs.art = refs.art.or(hit.art);
                if wants_link {
                    refs.link = hit.link;
                }
            }
            Ok(None) => {}
            Err(()) => answered = false,
        }
    }
    if answered {
        remember(&q, &refs);
    }
    refs
}

async fn get_json(url: &str) -> Result<Value, ()> {
    let client = vector_core::net::shared_http_client();
    let resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await.send().await.map_err(|_| ())?;
    if resp.status().as_u16() == 404 {
        return Ok(Value::Null);
    }
    if !resp.status().is_success() || resp.content_length().is_some_and(|n| n > 512 * 1024) {
        return Err(());
    }
    resp.json().await.map_err(|_| ())
}

/// The service's own cover for a track page it hosts.
async fn service_art(service: Service, link: &str) -> Result<Option<String>, ()> {
    let enc = |s: &str| url::form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>();
    match service {
        Service::Spotify => {
            let v = get_json(&format!("https://open.spotify.com/oembed?url={}", enc(link))).await?;
            Ok(v.get("thumbnail_url").and_then(Value::as_str).and_then(music::art_ok))
        }
        Service::Deezer => {
            let Some(id) = link.rsplit('/').next() else { return Ok(None) };
            let v = get_json(&format!("https://api.deezer.com/track/{id}")).await?;
            Ok(v.pointer("/album/cover_medium").and_then(Value::as_str).and_then(music::art_ok))
        }
        _ => Ok(None),
    }
}

/// A catalogue hit: its cover, and its Apple Music page.
#[derive(Debug, PartialEq)]
struct Hit {
    art: Option<String>,
    link: Option<String>,
}

async fn catalogue(q: &Query) -> Result<Option<Hit>, ()> {
    if let Some(id) = q.store_id {
        let v = get_json(&format!("https://itunes.apple.com/lookup?id={id}&entity=song")).await?;
        if let Some(hit) = v.get("results").and_then(Value::as_array).and_then(|r| r.iter().find(|t| t.get("kind").and_then(Value::as_str) == Some("song"))) {
            return Ok(Some(hit_of(hit)));
        }
    }
    let artist = q.artist.as_deref().unwrap_or("");
    if q.title.trim().is_empty() || artist.trim().is_empty() {
        return Ok(None);
    }
    let term: String = url::form_urlencoded::byte_serialize(format!("{artist} {}", q.title).as_bytes()).collect();
    let v = get_json(&format!("https://itunes.apple.com/search?term={term}&media=music&entity=song&limit=15")).await?;
    let results = v.get("results").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    Ok(best(q, results).map(hit_of))
}

fn hit_of(t: &Value) -> Hit {
    // The 100 px cover's URL names its size; the same path serves any size.
    let art = t.get("artworkUrl100").and_then(Value::as_str).map(|u| u.replace("/100x100bb.", "/256x256bb.")).and_then(|u| music::art_ok(&u));
    let link = t.get("trackViewUrl").and_then(Value::as_str).and_then(music::canonical_link);
    Hit { art, link }
}

/// Lowercased letters and digits only, with bracketed asides ("(Remastered 2011)", "[Live]")
/// and " - …" suffixes gone, so catalogue and player spellings meet.
fn norm(s: &str) -> String {
    let s = s.split(" - ").next().unwrap_or(s);
    let mut out = String::with_capacity(s.len());
    let mut depth = 0u32;
    for ch in s.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 && ch.is_alphanumeric() => out.extend(ch.to_lowercase()),
            _ => {}
        }
    }
    out
}

/// The catalogue entry that is this track: same title and artist, the album and length
/// breaking ties. None rather than a near miss: a wrong cover is worse than the headphones.
fn best<'a>(q: &Query, results: &'a [Value]) -> Option<&'a Value> {
    let title = norm(&q.title);
    let artist = norm(q.artist.as_deref()?);
    let album = q.album.as_deref().map(norm).filter(|a| !a.is_empty());
    if title.is_empty() || artist.is_empty() {
        return None;
    }
    results
        .iter()
        .filter_map(|t| {
            let t_title = norm(t.get("trackName")?.as_str()?);
            let t_artist = norm(t.get("artistName")?.as_str()?);
            if t_title != title || !(t_artist.contains(&artist) || artist.contains(&t_artist)) || t_artist.is_empty() {
                return None;
            }
            let mut score = 0;
            if album.as_deref().is_some_and(|a| t.get("collectionName").and_then(Value::as_str).map(norm).as_deref() == Some(a)) {
                score += 2;
            }
            let len = t.get("trackTimeMillis").and_then(Value::as_u64).unwrap_or(0);
            if q.duration_ms > 0 && len > 0 {
                if len.abs_diff(q.duration_ms) <= 3_000 {
                    score += 1;
                } else if len.abs_diff(q.duration_ms) > 20_000 {
                    return None;
                }
            }
            Some((score, t))
        })
        .max_by_key(|(s, _)| *s)
        .map(|(_, t)| t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn q(player: &str, title: &str, artist: &str, album: &str, dur: u64) -> Query {
        Query { player: player.into(), title: title.into(), artist: Some(artist.into()), album: Some(album.into()), duration_ms: dur, ..Default::default() }
    }

    /// Trimmed from a real `itunes.apple.com/search` answer.
    fn results() -> Vec<Value> {
        let row = |name: &str, artist: &str, album: &str, ms: u64, id: u64| {
            json!({
                "kind": "song", "trackName": name, "artistName": artist, "collectionName": album, "trackTimeMillis": ms,
                "trackViewUrl": format!("https://music.apple.com/us/album/x/697194953?i={id}&uo=4"),
                "artworkUrl100": format!("https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/{id}/dj.jpg/100x100bb.jpg"),
            })
        };
        vec![
            row("One More Time (Radio Edit)", "Daft Punk", "Singles", 233_000, 1),
            row("One More Time", "Daft Punk", "Alive 2007", 380_000, 2),
            row("One More Time", "Daft Punk", "Discovery", 320_357, 3),
            row("One More Time", "Some Cover Band", "Discovery", 320_357, 4),
        ]
    }

    #[test]
    fn the_catalogue_match_is_the_same_recording() {
        let r = results();
        let hit = best(&q("com.apple.Music", "One More Time", "Daft Punk", "Discovery", 320_000), &r).map(hit_of).unwrap();
        assert_eq!(hit.link.as_deref(), Some("https://music.apple.com/us/song/3"));
        assert_eq!(hit.art.as_deref(), Some("https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/3/dj.jpg/256x256bb.jpg"));
        // The live cut is too long to be a 5:20 track.
        let hit = best(&q("com.spotify.client", "One More Time - Remastered", "Daft Punk", "", 321_000), &r).map(hit_of).unwrap();
        assert_eq!(hit.link.as_deref(), Some("https://music.apple.com/us/song/3"));
        assert!(best(&q("com.spotify.client", "Around the World", "Daft Punk", "Homework", 0), &r).is_none());
        assert!(best(&q("com.spotify.client", "One More Time", "Muse", "", 0), &r).is_none());
    }

    #[test]
    fn players_own_references_are_checked_and_canonical() {
        let mut query = q("org.mpris.MediaPlayer2.spotify", "T", "A", "", 0);
        query.link = Some("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT?si=1".into());
        query.art = Some("https://i.scdn.co/image/ab67616d0000b273".into());
        assert_eq!(
            from_player(&query, Service::Spotify),
            Refs { link: Some("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT".into()), art: Some("https://i.scdn.co/image/ab67616d0000b273".into()) }
        );
        // A link to another service, or a local file's cover, is dropped.
        query.link = Some("https://music.youtube.com/watch?v=dQw4w9WgXcQ".into());
        query.art = Some("file:///tmp/cover.png".into());
        assert_eq!(from_player(&query, Service::Spotify), Refs::default());
    }

    #[test]
    fn asides_and_case_dont_split_a_title() {
        assert_eq!(norm("Hey Jude - Remastered 2015"), norm("hey jude"));
        assert_eq!(norm("Song (feat. Someone) [Live]"), "song");
        assert_eq!(norm("Ça plane pour moi"), "çaplanepourmoi");
    }
}

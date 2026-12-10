//! SoundCloud tracks in our own audio player: the official widget plays them in a hidden
//! webview, driven through its Widget API, and its news moves the player's clock. Nothing is
//! kept past the session: the art and the waveform live in memory only.

use std::sync::Mutex;

/// The audio player's key for the track at `path` (`artist/track`, or a set).
pub fn att_id(path: &str) -> String {
    format!("sc:{path}")
}

pub fn is_remote(att: &str) -> bool {
    att.starts_with("sc:")
}

fn path_of(att: &str) -> Option<&str> {
    att.strip_prefix("sc:")
}

struct Widget {
    /// The track the widget holds, if any.
    att: Option<String>,
    /// Where the next start resumes: a track brought back after its widget closed.
    resume: Option<u64>,
}

static WIDGET: Mutex<Widget> = Mutex::new(Widget { att: None, resume: None });

/// The track the widget holds now.
pub fn current() -> Option<String> {
    WIDGET.lock().ok()?.att.clone()
}

/// Plays `att` from where it was: the widget it is in, or a new one.
pub fn play(att: &str, from_ms: u64) {
    let Some(path) = path_of(att).map(str::to_string) else { return };
    let Ok(mut w) = WIDGET.lock() else { return };
    if w.att.as_deref() == Some(att) {
        crate::miniapp::sc_send("play", serde_json::Value::Null);
        return;
    }
    w.att = Some(att.to_string());
    w.resume = (from_ms > 0).then_some(from_ms);
    drop(w);
    #[cfg(not(target_family = "wasm"))]
    // spawn-detached: asks for the public widget page; owns no account state.
    tauri::async_runtime::spawn(async move {
        let opened = vector_media::players::player_url("soundcloud-headless".into(), path, None)
            .await
            .and_then(crate::miniapp::sc_open);
        if let Err(e) = opened {
            failed(e);
        }
    });
    #[cfg(target_family = "wasm")]
    if let Err(e) = crate::miniapp::sc_open(path) {
        failed(e);
    }
}

fn failed(why: String) {
    let att = WIDGET.lock().ok().and_then(|mut w| w.att.take());
    crate::backend::emit("sc_widget", serde_json::json!({ "ev": "error", "v": why, "att": att }));
}

pub fn pause(att: &str) {
    if current().as_deref() == Some(att) {
        crate::miniapp::sc_send("pause", serde_json::Value::Null);
    }
}

pub fn seek(ms: u64) {
    crate::miniapp::sc_send("seekTo", serde_json::Value::from(ms));
}

/// The widget started: a pending resume point, taken once.
pub fn started() -> Option<u64> {
    WIDGET.lock().ok()?.resume.take()
}

/// The widget's webview is gone: the next play opens a new one.
pub fn gone() {
    if let Ok(mut w) = WIDGET.lock() {
        w.att = None;
        w.resume = None;
    }
}

/// Stops whatever plays and closes the widget.
pub fn close() {
    gone();
    crate::miniapp::sc_close();
}

/// What `getCurrentSound` told us, trimmed by the widget page.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct Info {
    pub title: String,
    pub artist: String,
    pub link: String,
    pub art: String,
    pub wave: String,
    pub duration: u64,
    pub preview: bool,
}

/// SoundCloud's own image and waveform hosts: nothing else is fetched for a track.
fn cdn(url: &str) -> Option<url::Url> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?;
    (u.scheme() == "https" && (host == "sndcdn.com" || host.ends_with(".sndcdn.com"))).then_some(u)
}

/// The art at its 500px size: the widget hands out the 100px one.
pub fn art_url(art: &str) -> Option<String> {
    let u = cdn(art)?;
    Some(u.as_str().replacen("-large.", "-t500x500.", 1))
}

/// The waveform's samples: the widget names the PNG, its JSON sits beside it.
pub fn wave_url(wave: &str) -> Option<String> {
    let u = cdn(wave)?;
    let s = u.as_str();
    Some(match s.strip_suffix(".png") {
        Some(base) => format!("{base}.json"),
        None => s.to_string(),
    })
}

/// `{ width, height, samples }` as 0..1 heights.
pub fn parse_wave(json: &[u8]) -> Vec<f32> {
    #[derive(serde::Deserialize)]
    struct Wave {
        height: Option<f32>,
        samples: Vec<f32>,
    }
    let Ok(w) = serde_json::from_slice::<Wave>(json) else { return Vec::new() };
    let peak = w.height.filter(|h| *h > 0.).unwrap_or_else(|| w.samples.iter().copied().fold(1., f32::max));
    w.samples.into_iter().map(|v| (v / peak).clamp(0., 1.)).collect()
}

#[cfg(not(target_family = "wasm"))]
async fn get(url: &str, max: usize) -> Option<Vec<u8>> {
    let client = vector_core::net::build_http_client(std::time::Duration::from_secs(20)).ok()?;
    let resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await.send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let mut body = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = futures::StreamExt::next(&mut stream).await {
        let chunk = chunk.ok()?;
        if body.len() + chunk.len() > max {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    Some(body)
}

#[cfg(target_family = "wasm")]
async fn get(_url: &str, _max: usize) -> Option<Vec<u8>> {
    None
}

/// The track's art and waveform, fetched through the media proxy when it's on.
pub async fn fetch(info: Info) -> (Option<Vec<u8>>, Vec<f32>) {
    let art = match art_url(&info.art) {
        Some(u) => get(&u, 4 * 1024 * 1024).await,
        None => None,
    };
    let wave = match wave_url(&info.wave) {
        Some(u) => get(&u, 512 * 1024).await.map(|b| parse_wave(&b)).unwrap_or_default(),
        None => Vec::new(),
    };
    (art, wave)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_soundclouds_cdn_is_fetched() {
        assert_eq!(
            art_url("https://i1.sndcdn.com/artworks-000123-abc-large.jpg").as_deref(),
            Some("https://i1.sndcdn.com/artworks-000123-abc-t500x500.jpg")
        );
        assert_eq!(wave_url("https://wave.sndcdn.com/AbC_m.png").as_deref(), Some("https://wave.sndcdn.com/AbC_m.json"));
        assert!(art_url("http://i1.sndcdn.com/a-large.jpg").is_none());
        assert!(art_url("https://evil.example/a-large.jpg").is_none());
        assert!(art_url("https://sndcdn.com.evil.example/a-large.jpg").is_none());
    }

    #[test]
    fn a_waveform_reads_as_heights() {
        let w = parse_wave(br#"{"width":4,"height":140,"samples":[0,70,140,200]}"#);
        assert_eq!(w, vec![0., 0.5, 1., 1.]);
        assert!(parse_wave(b"nope").is_empty());
    }

    #[test]
    fn the_key_marks_a_remote_track() {
        let id = att_id("artist/track");
        assert!(is_remote(&id));
        assert_eq!(path_of(&id), Some("artist/track"));
        assert!(!is_remote("deadbeef"));
    }
}

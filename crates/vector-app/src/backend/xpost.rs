//! An X (Twitter) post with a video as the file behind it, played inside its link card.

use serde::Deserialize;

pub struct Found {
    pub mp4: String,
    pub poster: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub name: String,
    pub handle: String,
    pub text: String,
}

/// The post id an `x.com` / `twitter.com` link names: `/<user>/status/<id>`.
pub fn id(href: &str) -> Option<String> {
    let u = reqwest::Url::parse(href.trim_end_matches(['.', ',', ')', '!', '?'])).ok()?;
    if u.scheme() != "https" {
        return None;
    }
    let host = u.host_str()?.to_ascii_lowercase();
    let host = host.trim_start_matches("www.").trim_start_matches("mobile.");
    if !matches!(host, "x.com" | "twitter.com" | "fixupx.com" | "vxtwitter.com" | "fxtwitter.com") {
        return None;
    }
    let mut parts = u.path_segments()?.filter(|p| !p.is_empty());
    let _user = parts.next()?;
    if !matches!(parts.next()?, "status" | "statuses") {
        return None;
    }
    let id = parts.next()?;
    (id.len() >= 5 && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

#[derive(Deserialize)]
struct Variant {
    content_type: Option<String>,
    bitrate: Option<u64>,
    url: Option<String>,
}

#[derive(Deserialize)]
struct VideoInfo {
    #[serde(default)]
    variants: Vec<Variant>,
}

#[derive(Deserialize)]
struct Detail {
    #[serde(rename = "type")]
    kind: Option<String>,
    media_url_https: Option<String>,
    video_info: Option<VideoInfo>,
}

#[derive(Deserialize)]
struct User {
    name: Option<String>,
    screen_name: Option<String>,
}

#[derive(Deserialize)]
struct Post {
    text: Option<String>,
    user: Option<User>,
    #[serde(rename = "mediaDetails", default)]
    media: Vec<Detail>,
}

/// The syndication endpoint wants a token derived from the id; the digits are all it checks.
fn token(id: &str) -> String {
    let n: f64 = id.parse::<f64>().unwrap_or(0.) / 1e15 * std::f64::consts::PI;
    let mut whole = n.trunc() as u64;
    let mut out = Vec::new();
    while whole > 0 {
        out.push(char::from_digit((whole % 36) as u32, 36).unwrap_or('0'));
        whole /= 36;
    }
    out.reverse();
    let mut frac = n.fract();
    for _ in 0..10 {
        frac *= 36.;
        out.push(char::from_digit(frac.trunc() as u32, 36).unwrap_or('0'));
        frac = frac.fract();
    }
    out.into_iter().filter(|c| *c != '0').collect()
}

fn size_in(url: &str) -> Option<(u32, u32)> {
    url.split('/').find_map(|seg| {
        let (w, h) = seg.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?)).filter(|(w, h): &(u32, u32)| *w > 0 && *h > 0)
    })
}

fn twimg(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| u.scheme() == "https" && u.host_str().is_some_and(|h| h == "twimg.com" || h.ends_with(".twimg.com")))
}

/// The post's text without its trailing `t.co` links, entities decoded.
fn clean(text: &str) -> String {
    let kept: Vec<&str> = text.split(' ').filter(|w| !w.starts_with("https://t.co/")).collect();
    kept.join(" ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").trim().to_string()
}

/// A chat-sized rendition: the best under 3 Mbps, else the smallest.
pub fn parse(json: &str) -> Option<Found> {
    let post: Post = serde_json::from_str(json).ok()?;
    let media = post.media.into_iter().find(|d| matches!(d.kind.as_deref(), Some("video" | "animated_gif")) && d.video_info.is_some())?;
    let mut files: Vec<(u64, String)> = media
        .video_info?
        .variants
        .into_iter()
        .filter(|v| v.content_type.as_deref() == Some("video/mp4"))
        .filter_map(|v| Some((v.bitrate.unwrap_or(0), v.url.filter(|u| twimg(u))?)))
        .collect();
    files.sort();
    let mp4 = files.iter().rev().find(|(b, _)| *b <= 3_000_000).or(files.first())?.1.clone();
    let (width, height) = size_in(&mp4).map_or((None, None), |(w, h)| (Some(w), Some(h)));
    let user = post.user?;
    Some(Found {
        mp4,
        poster: media.media_url_https.filter(|u| twimg(u)),
        width,
        height,
        name: user.name.unwrap_or_default(),
        handle: user.screen_name.unwrap_or_default(),
        text: clean(&post.text.unwrap_or_default()),
    })
}

/// `Ok(None)` is a post with no playable video: its link stays an ordinary card.
pub async fn resolve(id: String) -> Result<Option<Found>, String> {
    let c = vector_core::net::build_http_client(std::time::Duration::from_secs(15))?;
    let url = format!("https://cdn.syndication.twimg.com/tweet-result?id={id}&lang=en&token={}", token(&id));
    let r = vector_core::net::proxied_request(&c, reqwest::Method::GET, &url).await.send().await.map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(format!("X: {}", r.status())); // i18n-exempt: developer error
    }
    let body = r.text().await.map_err(|e| e.to_string())?;
    Ok(parse(&body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_come_from_status_links() {
        assert_eq!(id("https://x.com/jack/status/20").as_deref(), None);
        assert_eq!(id("https://x.com/NASA/status/1585341984679469056?s=20").as_deref(), Some("1585341984679469056"));
        assert_eq!(id("https://twitter.com/a/status/1585341984679469056/video/1").as_deref(), Some("1585341984679469056"));
        assert_eq!(id("https://www.x.com/a/statuses/123456.").as_deref(), Some("123456"));
        assert_eq!(id("http://x.com/a/status/123456"), None);
        assert_eq!(id("https://x.com/a/likes"), None);
        assert_eq!(id("https://evilx.com/a/status/123456"), None);
    }

    #[test]
    fn token_is_base36_without_zeros() {
        let t = token("1585341984679469056");
        assert!(!t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric() && b != b'0'));
    }

    const POST: &str = r#"{"text":"Look at this &amp; that https://t.co/abc","user":{"name":"Ann","screen_name":"ann"},
      "mediaDetails":[{"type":"video","media_url_https":"https://pbs.twimg.com/p.jpg","video_info":{"variants":[
        {"content_type":"application/x-mpegURL","url":"https://video.twimg.com/a.m3u8"},
        {"content_type":"video/mp4","bitrate":256000,"url":"https://video.twimg.com/v/vid/avc1/480x270/lo.mp4"},
        {"content_type":"video/mp4","bitrate":2176000,"url":"https://video.twimg.com/v/vid/avc1/1280x720/mid.mp4"},
        {"content_type":"video/mp4","bitrate":8000000,"url":"https://video.twimg.com/v/vid/avc1/1920x1080/hi.mp4"}]}}]}"#;

    #[test]
    fn a_video_post_picks_a_chat_sized_file() {
        let f = parse(POST).unwrap();
        assert!(f.mp4.ends_with("mid.mp4"));
        assert_eq!((f.width, f.height), (Some(1280), Some(720)));
        assert_eq!((f.name.as_str(), f.handle.as_str(), f.text.as_str()), ("Ann", "ann", "Look at this & that"));
        assert!(f.poster.is_some());
    }

    #[test]
    fn posts_without_video_or_from_other_hosts_are_refused() {
        assert!(parse(r#"{"text":"hi","user":{"name":"A","screen_name":"a"},"mediaDetails":[{"type":"photo"}]}"#).is_none());
        assert!(parse(&POST.replace("video.twimg.com", "evil.example")).is_none());
        assert!(parse("{}").is_none());
    }
}

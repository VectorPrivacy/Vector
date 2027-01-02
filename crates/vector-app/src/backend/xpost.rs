//! An X (Twitter) post with a video as the file behind it, read through FxTwitter and played inside its link card.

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
struct Format {
    container: Option<String>,
    codec: Option<String>,
    bitrate: Option<f64>,
    url: Option<String>,
}

// The schema types sizes and bitrates as JSON numbers, so they are read as f64.
#[derive(Deserialize)]
struct Item {
    #[serde(rename = "type")]
    kind: Option<String>,
    url: Option<String>,
    thumbnail_url: Option<String>,
    width: Option<f64>,
    height: Option<f64>,
    #[serde(default)]
    formats: Vec<Format>,
}

/// An item's chat-sized H.264 MP4: the best under 3 Mbps, else the smallest; the item's own
/// URL when it lists no renditions.
fn rendition(item: &Item) -> Option<String> {
    let mut files: Vec<(u64, &str)> = item
        .formats
        .iter()
        .filter(|f| f.container.as_deref() == Some("mp4") && f.codec.as_deref().is_none_or(|c| c == "h264"))
        .filter_map(|f| Some((f.bitrate.unwrap_or(0.) as u64, f.url.as_deref().filter(|u| twimg(u))?)))
        .collect();
    files.sort();
    let best = files.iter().rev().find(|(b, _)| *b <= 3_000_000).or(files.first()).map(|(_, u)| u.to_string());
    best.or_else(|| item.formats.is_empty().then(|| item.url.clone()).flatten().filter(|u| twimg(u) && u.split('?').next().is_some_and(|p| p.ends_with(".mp4"))))
}

#[derive(Deserialize)]
struct Media {
    #[serde(default)]
    all: Vec<Item>,
}

#[derive(Deserialize)]
struct User {
    name: Option<String>,
    screen_name: Option<String>,
}

#[derive(Deserialize)]
struct Post {
    text: Option<String>,
    author: Option<User>,
    media: Option<Media>,
}

#[derive(Deserialize)]
struct Reply {
    tweet: Option<Post>,
}

fn twimg(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| u.scheme() == "https" && u.host_str().is_some_and(|h| h == "twimg.com" || h.ends_with(".twimg.com")))
}

/// The post's text without its trailing `t.co` links.
fn clean(text: &str) -> String {
    let kept: Vec<&str> = text.split(' ').filter(|w| !w.starts_with("https://t.co/")).collect();
    kept.join(" ").trim().to_string()
}

/// The post's first video or GIF that has a playable file.
pub fn parse(json: &str) -> Option<Found> {
    let post = serde_json::from_str::<Reply>(json).ok()?.tweet?;
    let (item, mp4) = post.media?.all.into_iter().filter(|i| matches!(i.kind.as_deref(), Some("video" | "gif"))).find_map(|i| {
        let mp4 = rendition(&i)?;
        Some((i, mp4))
    })?;
    let user = post.author?;
    let size = |v: Option<f64>| v.filter(|v| v.is_finite() && *v >= 1. && *v <= 16384.).map(|v| v as u32);
    Some(Found {
        mp4,
        poster: item.thumbnail_url.filter(|u| twimg(u)),
        width: size(item.width),
        height: size(item.height),
        name: user.name.unwrap_or_default(),
        handle: user.screen_name.unwrap_or_default(),
        text: clean(&post.text.unwrap_or_default()),
    })
}

/// FxTwitter API hosts, tried in order; a host that fails hands over to the next.
const INSTANCES: [&str; 2] = ["https://api.fxtwitter.com", "https://api.fixupx.com"];

/// `Ok(None)`: the post has no playable video, so its link stays an ordinary card.
pub async fn resolve(id: String) -> Result<Option<Found>, String> {
    let c = vector_core::net::build_http_client(std::time::Duration::from_secs(15))?;
    let mut last = String::new();
    for host in INSTANCES {
        let r = match vector_core::net::proxied_request(&c, reqwest::Method::GET, &format!("{host}/status/{id}")).await.send().await {
            Ok(r) => r,
            Err(e) => {
                last = e.to_string();
                continue;
            }
        };
        if r.status().as_u16() == 404 {
            return Ok(None);
        }
        if !r.status().is_success() {
            last = format!("X: {}", r.status()); // i18n-exempt: developer error
            continue;
        }
        return match r.text().await {
            Ok(body) => Ok(parse(&body)),
            Err(e) => Err(e.to_string()),
        };
    }
    Err(last)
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

    const POST: &str = r#"{"code":200,"tweet":{"text":"Look at this https://t.co/abc","author":{"name":"Ann","screen_name":"ann"},
      "media":{"all":[{"type":"video","thumbnail_url":"https://pbs.twimg.com/p.jpg","width":1920,"height":1080,"formats":[
        {"url":"https://video.twimg.com/a.m3u8","container":"m3u8"},
        {"url":"https://video.twimg.com/v/480x270/lo.mp4","bitrate":256000,"container":"mp4"},
        {"url":"https://video.twimg.com/v/1280x720/mid.mp4","bitrate":2176000,"container":"mp4"},
        {"url":"https://video.twimg.com/v/1920x1080/hi.mp4","bitrate":10368000,"container":"mp4"}]}]}}}"#;

    #[test]
    fn a_video_post_picks_a_chat_sized_file() {
        let f = parse(POST).unwrap();
        assert!(f.mp4.ends_with("mid.mp4"));
        assert_eq!((f.width, f.height), (Some(1920), Some(1080)));
        assert_eq!((f.name.as_str(), f.handle.as_str(), f.text.as_str()), ("Ann", "ann", "Look at this"));
        assert!(f.poster.is_some());
    }

    #[test]
    fn a_gif_or_a_later_video_is_found_and_other_codecs_are_skipped() {
        let gif = r#"{"tweet":{"text":"","author":{"name":"A","screen_name":"a"},"media":{"all":[
          {"type":"gif","url":"https://pbs.twimg.com/a.gif","width":200,"height":100},
          {"type":"gif","url":"https://video.twimg.com/tweet_video/b.mp4","width":498.0,"height":280.0,"formats":[]}]}}}"#;
        let f = parse(gif).unwrap();
        assert_eq!((f.mp4.as_str(), f.width, f.height), ("https://video.twimg.com/tweet_video/b.mp4", Some(498), Some(280)));
        let hevc = POST.replace(r#""bitrate":2176000,"container":"mp4""#, r#""bitrate":2176000,"container":"mp4","codec":"hevc""#);
        assert!(parse(&hevc).unwrap().mp4.ends_with("lo.mp4"));
    }

    #[test]
    fn a_text_post_has_no_media() {
        assert!(parse(r#"{"code":200,"tweet":{"text":"just setting up my twttr","author":{"name":"jack","screen_name":"jack"},"media":null}}"#).is_none());
    }

    #[test]
    fn posts_without_video_or_from_other_hosts_are_refused() {
        assert!(parse(r#"{"tweet":{"text":"hi","author":{"name":"A","screen_name":"a"},"media":{"all":[{"type":"photo"}]}}}"#).is_none());
        assert!(parse(&POST.replace("video.twimg.com", "evil.example")).is_none());
        assert!(parse("{}").is_none());
    }
}

//! A streamable.com link as the video file behind it, played like any linked video.

use serde::Deserialize;

pub struct Found {
    pub mp4: String,
    pub poster: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// The clip id a `streamable.com` link names: `/<id>`, or `/e/<id>`, `/o/<id>`, `/m/<id>`.
pub fn id(href: &str) -> Option<String> {
    let u = reqwest::Url::parse(href.trim_end_matches(['.', ',', ')', '!', '?'])).ok()?;
    if u.scheme() != "https" || !matches!(u.host_str()?.to_ascii_lowercase().as_str(), "streamable.com" | "www.streamable.com") {
        return None;
    }
    let mut parts = u.path_segments()?.filter(|p| !p.is_empty());
    let first = parts.next()?;
    let id = if matches!(first, "e" | "o" | "m" | "s") { parts.next()? } else { first };
    let ok = (3..=12).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric()) && parts.next().is_none();
    ok.then(|| id.to_ascii_lowercase())
}

#[derive(Deserialize)]
struct File {
    url: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Deserialize)]
struct Files {
    mp4: Option<File>,
    #[serde(rename = "mp4-mobile")]
    mobile: Option<File>,
}

#[derive(Deserialize)]
struct Api {
    files: Option<Files>,
    thumbnail_url: Option<String>,
}

/// The API hands back `https:https://…` and scheme-less hosts.
fn https(url: &str) -> Option<String> {
    let u = url.trim_start_matches("https:").trim_start_matches("http:");
    let u = u.trim_start_matches("//");
    (!u.is_empty()).then(|| format!("https://{u}"))
}

pub async fn resolve(id: String) -> Result<Found, String> {
    let c = vector_core::net::build_http_client(std::time::Duration::from_secs(15))?;
    let r = vector_core::net::proxied_request(&c, reqwest::Method::GET, &format!("https://api.streamable.com/videos/{id}")).await.send().await.map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(format!("Streamable: {}", r.status())); // i18n-exempt: developer error
    }
    let api: Api = r.json().await.map_err(|e| e.to_string())?;
    let files = api.files.ok_or("Streamable: no files")?; // i18n-exempt: developer error
    let f = files.mp4.filter(|f| f.url.is_some()).or(files.mobile).ok_or("Streamable: no video")?; // i18n-exempt: developer error
    Ok(Found {
        mp4: f.url.as_deref().and_then(https).ok_or("Streamable: no video")?, // i18n-exempt: developer error
        poster: api.thumbnail_url.as_deref().and_then(https),
        width: f.width,
        height: f.height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_come_from_watch_and_embed_links() {
        assert_eq!(id("https://streamable.com/moo").as_deref(), Some("moo"));
        assert_eq!(id("https://streamable.com/e/Moo?autoplay=1").as_deref(), Some("moo"));
        assert_eq!(id("https://www.streamable.com/o/abc12.").as_deref(), Some("abc12"));
        assert_eq!(id("http://streamable.com/moo"), None);
        assert_eq!(id("https://streamable.com/"), None);
        assert_eq!(id("https://streamable.com/a/b/c"), None);
        assert_eq!(id("https://evil.com/moo"), None);
    }

    #[test]
    fn api_urls_are_repaired() {
        assert_eq!(https("https:https://cdn.x/v.mp4?a=1").as_deref(), Some("https://cdn.x/v.mp4?a=1"));
        assert_eq!(https("//cdn.x/i.jpg").as_deref(), Some("https://cdn.x/i.jpg"));
    }
}

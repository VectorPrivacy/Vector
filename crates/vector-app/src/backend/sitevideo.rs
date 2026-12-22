//! A site's post link as the video file behind it, played inside its link-preview card.
//! Each source resolves through that site's public API to a plain MP4 the linked-video
//! player streams; requests go through the media proxy when it is on. The proxy relays files,
//! so a lookup it can't carry (Twitch's POST, Reddit's page) is asked of Magnitude instead.

use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Bluesky { actor: String, rkey: String },
    Mastodon { host: String, id: String },
    Imgur { kind: ImgurKind, id: String },
    Giphy { id: String, label: String },
    TwitchClip { slug: String },
    TwitchVod { id: String },
    /// A post by its path on reddit.com.
    Reddit { path: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImgurKind {
    Image,
    Album,
    Gallery,
}

#[derive(Clone, Debug, Default)]
pub struct Found {
    pub mp4: String,
    pub poster: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration: Option<f64>,
    /// What the card says when the page itself gave nothing to preview.
    pub title: Option<String>,
    pub description: Option<String>,
}

impl Source {
    /// The site's origin and its favicon.
    pub fn site(&self) -> (String, String) {
        let host = match self {
            Source::Bluesky { .. } => "bsky.app",
            Source::Mastodon { host, .. } => host,
            Source::Imgur { .. } => "imgur.com",
            Source::Giphy { .. } => "giphy.com",
            Source::TwitchClip { .. } | Source::TwitchVod { .. } => "www.twitch.tv",
            Source::Reddit { .. } => "www.reddit.com",
        };
        (format!("https://{host}/"), format!("https://{host}/favicon.ico"))
    }
}

const SEGMENT_CAP: usize = 8;

fn path_of(u: &reqwest::Url) -> Vec<&str> {
    u.path_segments().map(|s| s.filter(|p| !p.is_empty()).take(SEGMENT_CAP).collect()).unwrap_or_default()
}

fn clean(href: &str) -> &str {
    href.trim_end_matches(['.', ',', ')', '!', '?', ';', ':'])
}

fn alnum(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The video source `href` names, if it is a post link of a supported site.
pub fn detect(href: &str) -> Option<Source> {
    let u = reqwest::Url::parse(clean(href)).ok()?;
    if u.scheme() != "https" {
        return None;
    }
    let host = u.host_str()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let seg = path_of(&u);
    match host {
        "bsky.app" => match seg.as_slice() {
            ["profile", actor, "post", rkey] if alnum(rkey, 10, 20) && !actor.is_empty() => Some(Source::Bluesky { actor: actor.to_string(), rkey: rkey.to_string() }),
            _ => None,
        },
        "imgur.com" | "m.imgur.com" => match seg.as_slice() {
            ["a", id] => imgur(ImgurKind::Album, id),
            ["gallery", id] => imgur(ImgurKind::Gallery, id),
            [id] => imgur(ImgurKind::Image, id),
            _ => None,
        },
        "i.imgur.com" => match seg.as_slice() {
            [file] => {
                let (id, ext) = file.rsplit_once('.')?;
                matches!(ext.to_ascii_lowercase().as_str(), "gifv" | "mp4").then(|| imgur(ImgurKind::Image, id)).flatten()
            }
            _ => None,
        },
        // Only Clips carry sound; every other Giphy link is a GIF, shown bare (`giphy_gif`).
        "giphy.com" => match seg.as_slice() {
            ["clips", slug] => giphy_id(slug).map(|id| {
                let label = slug.strip_suffix(id.as_str()).unwrap_or_default().trim_end_matches('-').replace('-', " ");
                Source::Giphy { id, label }
            }),
            _ => None,
        },
        "reddit.com" | "old.reddit.com" | "new.reddit.com" => match seg.as_slice() {
            ["r" | "u" | "user", name, "comments", id, ..] if word(name) && alnum(id, 4, 12) => Some(Source::Reddit { path: format!("{}/{name}/comments/{id}", seg[0]) }),
            ["r", name, "s", share] if word(name) && alnum(share, 6, 16) => Some(Source::Reddit { path: format!("r/{name}/s/{share}") }),
            ["comments", id, ..] if alnum(id, 4, 12) => Some(Source::Reddit { path: format!("comments/{id}") }),
            _ => None,
        },
        "redd.it" => match seg.as_slice() {
            [id] if alnum(id, 4, 12) => Some(Source::Reddit { path: format!("comments/{id}") }),
            _ => None,
        },
        "clips.twitch.tv" => match seg.as_slice() {
            ["embed"] => u.query_pairs().find(|(k, _)| k == "clip").and_then(|(_, v)| twitch_slug(&v)),
            [slug] => twitch_slug(slug),
            _ => None,
        },
        "twitch.tv" | "m.twitch.tv" => match seg.as_slice() {
            [_, "clip", slug] | ["clip", slug] => twitch_slug(slug),
            // A VOD plays as HLS, which the page's own video element can't open.
            ["videos", id] if cfg!(not(target_family = "wasm")) && (6..=12).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()) => Some(Source::TwitchVod { id: id.to_string() }),
            _ => None,
        },
        // Any other host: a Mastodon-style status path (`/@user/<id>`, `/users/<user>/statuses/<id>`).
        _ => match seg.as_slice() {
            [user, id] if user.starts_with('@') && user.len() > 1 && id.len() >= 6 && id.bytes().all(|b| b.is_ascii_digit()) => Some(Source::Mastodon { host: host.to_string(), id: id.to_string() }),
            ["users", _, "statuses", id] if id.len() >= 6 && id.bytes().all(|b| b.is_ascii_digit()) => Some(Source::Mastodon { host: host.to_string(), id: id.to_string() }),
            _ => None,
        },
    }
}

/// The id ending a `giphy.com` slug.
fn giphy_id(slug: &str) -> Option<String> {
    let id = slug.rsplit('-').next()?;
    alnum(id, 6, 24).then(|| id.to_string())
}

/// The GIF behind a `giphy.com` page link, which shows as the picture itself.
pub fn giphy_gif(href: &str) -> Option<String> {
    let rest = clean(href).strip_prefix("https://")?;
    let rest = rest.strip_prefix("www.").unwrap_or(rest).strip_prefix("giphy.com/")?;
    let mut seg = rest.split(['?', '#']).next()?.split('/').filter(|p| !p.is_empty());
    if !matches!(seg.next()?, "gifs" | "stickers" | "embed") {
        return None;
    }
    let id = giphy_id(seg.next()?)?;
    Some(format!("https://media.giphy.com/media/{id}/giphy.gif"))
}

fn imgur(kind: ImgurKind, id: &str) -> Option<Source> {
    alnum(id, 5, 8).then(|| Source::Imgur { kind, id: id.to_string() })
}

fn word(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn twitch_slug(s: &str) -> Option<Source> {
    let ok = (8..=120).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    ok.then(|| Source::TwitchClip { slug: s.to_string() })
}

fn https(url: &str) -> Option<String> {
    url.strip_prefix("https://").map(|_| url.to_string()).or_else(|| url.strip_prefix("http://").map(|r| format!("https://{r}")))
}

async fn request(method: reqwest::Method, url: &str, headers: &[(&str, &str)], body: Option<Value>) -> Result<vector_core::net::Resp, String> {
    let client = vector_core::net::build_http_client(std::time::Duration::from_secs(15))?;
    let e = vector_core::net::egress(url).await;
    // The media proxy answers GET and HEAD only; a POST api fails closed rather than going direct.
    if e.proxied() && method != reqwest::Method::GET {
        return Err("the media proxy cannot carry this request".into()); // i18n-exempt: developer error
    }
    let mut req = vector_core::net::proxied_request(&client, method, url).await;
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    if let Some(b) = body {
        req = req.json(&b);
    }
    let r = req.send().await.map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(format!("{url}: {}", r.status())); // i18n-exempt: developer error
    }
    Ok(r)
}

async fn get_json(url: &str, headers: &[(&str, &str)]) -> Result<Value, String> {
    request(reqwest::Method::GET, url, headers, None).await?.json().await.map_err(|e| e.to_string())
}

/// Whether the media proxy carries requests for `url`.
async fn relayed(url: &str) -> bool {
    vector_core::proxy::proxied(url).await.is_some()
}

/// The answer to `path?key=value` from a server offering `extension`, asked as the account.
async fn magnitude(extension: &'static str, path: &str, key: &str, value: &str) -> Result<Value, String> {
    let server = vector_core::proxy::server_offering(extension).await.ok_or("no server offers this lookup")?; // i18n-exempt: developer error
    let endpoint = format!("{server}{path}?{key}={}", enc(value));
    let client = vector_core::net::build_http_client(std::time::Duration::from_secs(20))?;
    let req = match vector_core::proxy::proxy_authorization(&server).await {
        Some(v) => client.with_lane(vector_core::net::Lane::Account).get(&endpoint).header(reqwest::header::AUTHORIZATION, v),
        None => client.get(&endpoint),
    };
    let r = req.send().await.map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(format!("{server}{path}: {}", r.status())); // i18n-exempt: developer error
    }
    r.json().await.map_err(|e| e.to_string())
}

fn filled(v: &Value) -> Option<String> {
    v.as_str().filter(|s| !s.is_empty()).map(str::to_string)
}

pub async fn resolve(source: Source) -> Result<Found, String> {
    match source {
        Source::Bluesky { actor, rkey } => bluesky(&actor, &rkey).await,
        Source::Mastodon { host, id } => mastodon(&host, &id).await,
        Source::Imgur { kind, id } => imgur_found(kind, &id).await,
        Source::Giphy { id, label } => giphy(&id, label).await,
        Source::TwitchClip { slug } => twitch_clip(&slug).await,
        Source::TwitchVod { id } => twitch_vod(&id).await,
        Source::Reddit { path } => reddit(&path).await,
    }
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

// ---- Bluesky ---------------------------------------------------------------------------

/// The video record inside a post's embed, direct or beside a quoted record.
fn video_embed(embed: &Value) -> Option<&Value> {
    match embed.get("$type").and_then(Value::as_str)? {
        "app.bsky.embed.video" | "app.bsky.embed.video#view" => Some(embed),
        "app.bsky.embed.recordWithMedia" | "app.bsky.embed.recordWithMedia#view" => video_embed(embed.get("media")?),
        _ => None,
    }
}

/// Where an account's blobs live: its DID document's PDS.
async fn pds_of(did: &str) -> Result<String, String> {
    let doc_url = if let Some(host) = did.strip_prefix("did:web:") {
        format!("https://{}/.well-known/did.json", host.replace("%3A", ":"))
    } else {
        format!("https://plc.directory/{did}")
    };
    let doc = get_json(&doc_url, &[]).await?;
    doc["service"]
        .as_array()
        .and_then(|s| s.iter().find(|s| s["id"].as_str().is_some_and(|i| i.ends_with("#atproto_pds"))))
        .and_then(|s| s["serviceEndpoint"].as_str())
        .and_then(https)
        .ok_or_else(|| "no PDS in the DID document".to_string()) // i18n-exempt: developer error
}

async fn bluesky(actor: &str, rkey: &str) -> Result<Found, String> {
    let uri = format!("at://{actor}/app.bsky.feed.post/{rkey}");
    let thread = get_json(&format!("https://public.api.bsky.app/xrpc/app.bsky.feed.getPostThread?depth=0&parentHeight=0&uri={}", enc(&uri)), &[]).await?;
    let post = &thread["thread"]["post"];
    let did = post["author"]["did"].as_str().ok_or("Bluesky: no post")?; // i18n-exempt: developer error
    let view = video_embed(&post["embed"]).ok_or("Bluesky: no video")?; // i18n-exempt: developer error
    let record = video_embed(&post["record"]["embed"]).ok_or("Bluesky: no video record")?; // i18n-exempt: developer error
    let cid = record["video"]["ref"]["$link"].as_str().ok_or("Bluesky: no blob")?; // i18n-exempt: developer error
    if !alnum(cid, 10, 120) {
        return Err("Bluesky: bad blob id".into()); // i18n-exempt: developer error
    }
    let pds = pds_of(did).await?;
    let name = post["author"]["displayName"].as_str().filter(|n| !n.is_empty()).or(post["author"]["handle"].as_str());
    Ok(Found {
        mp4: format!("{pds}/xrpc/com.atproto.sync.getBlob?did={}&cid={cid}", enc(did)),
        poster: view["thumbnail"].as_str().and_then(https),
        width: view["aspectRatio"]["width"].as_u64().map(|v| v as u32),
        height: view["aspectRatio"]["height"].as_u64().map(|v| v as u32),
        title: name.map(str::to_string),
        description: post["record"]["text"].as_str().filter(|t| !t.is_empty()).map(str::to_string),
        ..Default::default()
    })
}

// ---- Mastodon and the Fediverse ----------------------------------------------------------

#[derive(Deserialize)]
struct MastoMeta {
    original: Option<MastoSize>,
}

#[derive(Deserialize)]
struct MastoSize {
    width: Option<u32>,
    height: Option<u32>,
    duration: Option<f64>,
}

#[derive(Deserialize)]
struct MastoMedia {
    #[serde(rename = "type")]
    kind: String,
    url: Option<String>,
    preview_url: Option<String>,
    meta: Option<MastoMeta>,
}

#[derive(Deserialize)]
struct MastoAccount {
    display_name: Option<String>,
    acct: Option<String>,
}

#[derive(Deserialize)]
struct MastoStatus {
    media_attachments: Vec<MastoMedia>,
    content: Option<String>,
    account: Option<MastoAccount>,
    reblog: Option<Box<MastoStatus>>,
}

/// HTML post text as plain lines.
fn plain(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut tag = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let t = tag.trim_start_matches('/').to_ascii_lowercase();
                if t.starts_with("br") {
                    out.push('\n');
                } else if tag.starts_with('/') && t.starts_with('p') {
                    out.push_str("\n\n");
                }
            }
            _ if in_tag => tag.push(c),
            _ => out.push(c),
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").trim().to_string()
}

async fn mastodon(host: &str, id: &str) -> Result<Found, String> {
    let status = request(reqwest::Method::GET, &format!("https://{host}/api/v1/statuses/{id}"), &[], None).await?;
    let mut s: MastoStatus = status.json().await.map_err(|e| e.to_string())?;
    if s.media_attachments.is_empty() && let Some(r) = s.reblog.take() {
        s = *r;
    }
    let m = s.media_attachments.iter().find(|m| matches!(m.kind.as_str(), "video" | "gifv")).ok_or("Mastodon: no video")?; // i18n-exempt: developer error
    let size = m.meta.as_ref().and_then(|m| m.original.as_ref());
    let name = s.account.as_ref().and_then(|a| a.display_name.clone().filter(|n| !n.is_empty()).or(a.acct.clone()));
    Ok(Found {
        mp4: m.url.as_deref().and_then(https).ok_or("Mastodon: no file")?, // i18n-exempt: developer error
        poster: m.preview_url.as_deref().and_then(https),
        width: size.and_then(|s| s.width),
        height: size.and_then(|s| s.height),
        duration: size.and_then(|s| s.duration),
        title: name,
        description: s.content.as_deref().map(plain).filter(|t| !t.is_empty()),
    })
}

// ---- Imgur ---------------------------------------------------------------------------------

/// Imgur's own web client id, which its public API accepts for reads.
const IMGUR_CLIENT: &str = "Client-ID 546c25a59c58ad7"; // i18n-exempt: HTTP header value

fn imgur_video(image: &Value) -> Option<Found> {
    if !image["type"].as_str()?.starts_with("video") && image["mp4"].is_null() {
        return None;
    }
    let id = image["id"].as_str().filter(|i| alnum(i, 5, 8))?;
    Some(Found {
        mp4: image["mp4"].as_str().and_then(https).unwrap_or_else(|| format!("https://i.imgur.com/{id}.mp4")),
        poster: Some(format!("https://i.imgur.com/{id}h.jpg")),
        width: image["width"].as_u64().map(|v| v as u32),
        height: image["height"].as_u64().map(|v| v as u32),
        ..Default::default()
    })
}

async fn imgur_found(kind: ImgurKind, id: &str) -> Result<Found, String> {
    let paths: &[&str] = match kind {
        ImgurKind::Image => &["image", "album"],
        ImgurKind::Album => &["album"],
        ImgurKind::Gallery => &["gallery/album", "gallery/image"],
    };
    let mut last = "Imgur: not found".to_string(); // i18n-exempt: developer error
    for p in paths {
        match get_json(&format!("https://api.imgur.com/3/{p}/{id}"), &[("Authorization", IMGUR_CLIENT)]).await { // i18n-exempt: HTTP header name
            Ok(body) => {
                let data = &body["data"];
                let first = data["images"].as_array().and_then(|a| a.first()).unwrap_or(data);
                let mut found = imgur_video(first).ok_or("Imgur: not a video")?; // i18n-exempt: developer error
                found.title = data["title"].as_str().filter(|t| !t.is_empty()).map(str::to_string);
                found.description = data["description"].as_str().filter(|t| !t.is_empty()).map(str::to_string);
                return Ok(found);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

// ---- Giphy ---------------------------------------------------------------------------------

async fn giphy(id: &str, label: String) -> Result<Found, String> {
    let client = vector_core::net::build_http_client(std::time::Duration::from_secs(10))?;
    // `giphy.mp4` is silent; the sized renditions carry a Clip's sound, and not every Clip has each.
    for name in ["giphy720p.mp4", "giphy480p.mp4", "giphy360p.mp4"] {
        let mp4 = format!("https://media.giphy.com/media/{id}/{name}");
        let r = vector_core::net::proxied_request(&client, reqwest::Method::GET, &mp4).await.header("Range", "bytes=0-15").send().await.map_err(|e| e.to_string())?; // i18n-exempt: HTTP header
        if r.status().is_success() {
            return Ok(Found {
                mp4,
                poster: Some(format!("https://media.giphy.com/media/{id}/giphy_s.gif")),
                title: Some("GIPHY Clip".into()), // i18n-exempt: brand name
                description: (!label.is_empty()).then_some(label),
                ..Default::default()
            });
        }
    }
    Err("Giphy: no Clip video".into()) // i18n-exempt: developer error
}

// ---- Twitch clips ----------------------------------------------------------------------------

const TWITCH_GQL: &str = "https://gql.twitch.tv/gql";

/// Twitch's public web client id, the one its own site sends.
const TWITCH_CLIENT: &str = "kimne78kx3ncx6brgo4mv6wki5h1ko";

async fn twitch(query: &str, variables: Value) -> Result<Value, String> {
    let body = json!({ "query": query, "variables": variables });
    let r = request(reqwest::Method::POST, TWITCH_GQL, &[("Client-ID", TWITCH_CLIENT)], Some(body)).await?; // i18n-exempt: HTTP header name
    r.json().await.map_err(|e| e.to_string())
}

/// The tallest source at 720 lines or below, else the shortest: the card is small, and a
/// clip's source is often 1080p60.
fn card_quality(mut sources: Vec<(u32, String)>) -> Option<String> {
    sources.sort_by_key(|(h, _)| *h);
    let i = sources.iter().rposition(|(h, _)| *h <= 720).unwrap_or(0);
    (i < sources.len()).then(|| sources.swap_remove(i).1)
}

/// Who streamed it and what, as the card's description.
fn byline(who: &Value, game: &Value) -> Option<String> {
    match (filled(who), filled(game)) {
        (Some(w), Some(g)) => Some(format!("{w} · {g}")),
        (Some(x), None) | (None, Some(x)) => Some(x),
        _ => None,
    }
}

async fn twitch_clip(slug: &str) -> Result<Found, String> {
    if relayed(TWITCH_GQL).await {
        let v = magnitude(vector_core::proxy::TWITCH_EXT, "/twitch", "clip", slug).await?;
        return clip_relayed(&v).ok_or_else(|| "Twitch: no video".into()); // i18n-exempt: developer error
    }
    let v = twitch(
        "query($s:ID!){clip(slug:$s){title durationSeconds thumbnailURL broadcaster{displayName} game{name} videoQualities{quality sourceURL} playbackAccessToken(params:{platform:\"web\",playerType:\"site\"}){signature value}}}", // i18n-exempt: GraphQL query
        json!({ "s": slug }),
    )
    .await?;
    let clip = &v["data"]["clip"];
    let token = &clip["playbackAccessToken"];
    let (sig, value) = (token["signature"].as_str().ok_or("Twitch: no clip")?, token["value"].as_str().ok_or("Twitch: no token")?); // i18n-exempt: developer error
    let sources = clip["videoQualities"]
        .as_array()
        .map(|a| a.iter().filter_map(|q| Some((q["quality"].as_str()?.parse().ok()?, q["sourceURL"].as_str()?.to_string()))).collect())
        .unwrap_or_default();
    let src = card_quality(sources).ok_or("Twitch: no video")?; // i18n-exempt: developer error
    Ok(Found {
        mp4: format!("{src}?sig={sig}&token={}", enc(value)),
        poster: clip["thumbnailURL"].as_str().and_then(https),
        duration: clip["durationSeconds"].as_f64(),
        title: filled(&clip["title"]),
        description: byline(&clip["broadcaster"]["displayName"], &clip["game"]["name"]),
        ..Default::default()
    })
}

/// Magnitude's `/twitch?clip=` answer, its source URLs already signed.
fn clip_relayed(v: &Value) -> Option<Found> {
    let sources = v["sources"].as_array()?.iter().filter_map(|s| Some((s["height"].as_u64()? as u32, https(s["url"].as_str()?)?))).collect();
    Some(Found {
        mp4: card_quality(sources)?,
        poster: v["thumbnail"].as_str().and_then(https),
        duration: v["duration"].as_f64(),
        title: filled(&v["title"]),
        description: byline(&v["channel"], &v["category"]),
        ..Default::default()
    })
}

// ---- Reddit ----------------------------------------------------------------------------------

/// vxReddit answers embed crawlers only and sends everyone else on to Reddit, which refuses
/// anonymous reads; the agent names Vector and the crawler it stands in for.
const EMBED_AGENT: &str = "Vector/1.0 (link preview; compatible; Discordbot/2.0)"; // i18n-exempt: HTTP user agent

/// The content of a page's `<meta property="name">`.
fn meta(html: &str, name: &str) -> Option<String> {
    let at = html.find(&format!("property=\"{name}\" content=\""))?; // i18n-exempt: HTML attribute pattern
    let value = html[at..].split('"').nth(3)?;
    let value = value.replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
    (!value.is_empty()).then_some(value)
}

/// Only Reddit's own video, which vxReddit serves with the sound joined on.
const REDDIT_VIDEO: &str = "https://vxreddit.com/redditvideo.mp4?";

/// A vxReddit page's video.
fn reddit_found(html: &str) -> Option<Found> {
    let mp4 = meta(html, "og:video").filter(|v| v.starts_with(REDDIT_VIDEO))?;
    Some(Found {
        mp4,
        poster: meta(html, "og:image").and_then(|u| https(&u)),
        width: meta(html, "og:video:width").and_then(|v| v.parse().ok()),
        height: meta(html, "og:video:height").and_then(|v| v.parse().ok()),
        duration: None,
        title: meta(html, "og:title"),
        description: meta(html, "og:site_name"),
    })
}

/// The same from Magnitude's `/unfurl` of that page.
fn reddit_relayed(preview: &Value) -> Option<Found> {
    let video = &preview["video"];
    Some(Found {
        mp4: video["url"].as_str().filter(|v| v.starts_with(REDDIT_VIDEO))?.to_string(),
        poster: preview["image"]["url"].as_str().and_then(https),
        width: video["width"].as_u64().map(|v| v as u32),
        height: video["height"].as_u64().map(|v| v as u32),
        duration: None,
        title: filled(&preview["title"]),
        description: filled(&preview["site_name"]),
    })
}

async fn reddit(path: &str) -> Result<Found, String> {
    let page = format!("https://vxreddit.com/{path}");
    let found = if relayed(&page).await {
        reddit_relayed(&magnitude(vector_core::proxy::UNFURL_EXT, "/unfurl", "url", &page).await?["preview"])
    } else {
        let r = request(reqwest::Method::GET, &page, &[("User-Agent", EMBED_AGENT)], None).await?; // i18n-exempt: HTTP header name
        reddit_found(&r.text().await.map_err(|e| e.to_string())?)
    };
    found.ok_or_else(|| "Reddit: no video".into()) // i18n-exempt: developer error
}

// ---- Twitch VODs -----------------------------------------------------------------------------

async fn twitch_vod(id: &str) -> Result<Found, String> {
    if relayed(TWITCH_GQL).await {
        let v = magnitude(vector_core::proxy::TWITCH_EXT, "/twitch", "vod", id).await?;
        return vod_relayed(&v).ok_or_else(|| "Twitch: no video".into()); // i18n-exempt: developer error
    }
    let v = twitch(
        "query($i:ID!){video(id:$i){title lengthSeconds previewThumbnailURL(width:640,height:360) owner{displayName} game{name}} videoPlaybackAccessToken(id:$i,params:{platform:\"web\",playerType:\"site\"}){signature value}}", // i18n-exempt: GraphQL query
        json!({ "i": id }),
    )
    .await?;
    let video = &v["data"]["video"];
    let token = &v["data"]["videoPlaybackAccessToken"];
    let (sig, value) = (token["signature"].as_str().ok_or("Twitch: no video")?, token["value"].as_str().ok_or("Twitch: no token")?); // i18n-exempt: developer error
    Ok(vod_card(
        format!("https://usher.ttvnw.net/vod/{id}.m3u8?allow_source=true&sig={sig}&token={}", enc(value)),
        video["previewThumbnailURL"].as_str(),
        video["lengthSeconds"].as_f64(),
        &video["title"],
        byline(&video["owner"]["displayName"], &video["game"]["name"]),
    ))
}

/// Magnitude's `/twitch?vod=` answer.
fn vod_relayed(v: &Value) -> Option<Found> {
    let playlist = https(v["playlist"].as_str()?)?;
    Some(vod_card(playlist, v["thumbnail"].as_str(), v["duration"].as_f64(), &v["title"], byline(&v["channel"], &v["category"])))
}

fn vod_card(playlist: String, poster: Option<&str>, duration: Option<f64>, title: &Value, description: Option<String>) -> Found {
    Found {
        mp4: playlist,
        poster: poster.and_then(https),
        width: Some(1280),
        height: Some(720),
        duration,
        title: filled(title),
        description,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bluesky_posts() {
        assert_eq!(
            detect("https://bsky.app/profile/bsky.app/post/3n4pwhcnzok2b"),
            Some(Source::Bluesky { actor: "bsky.app".into(), rkey: "3n4pwhcnzok2b".into() })
        );
        assert_eq!(detect("https://bsky.app/profile/bsky.app"), None);
        assert_eq!(detect("http://bsky.app/profile/a/post/3n4pwhcnzok2b"), None);
    }

    #[test]
    fn mastodon_statuses_on_any_host() {
        let m = |h: &str, i: &str| Some(Source::Mastodon { host: h.into(), id: i.into() });
        assert_eq!(detect("https://mastodon.social/@gargron/117825178859911717"), m("mastodon.social", "117825178859911717"));
        assert_eq!(detect("https://pixelfed.fr/users/x/statuses/1040609199966935468"), m("pixelfed.fr", "1040609199966935468"));
        assert_eq!(detect("https://mastodon.social/@gargron"), None);
        assert_eq!(detect("https://example.com/@a/short"), None);
    }

    #[test]
    fn imgur_forms() {
        let i = |k, id: &str| Some(Source::Imgur { kind: k, id: id.into() });
        assert_eq!(detect("https://i.imgur.com/ARneXGP.gifv"), i(ImgurKind::Image, "ARneXGP"));
        assert_eq!(detect("https://imgur.com/gallery/xlxb30q"), i(ImgurKind::Gallery, "xlxb30q"));
        assert_eq!(detect("https://imgur.com/a/AbCdE12"), None.or(i(ImgurKind::Album, "AbCdE12")));
        assert_eq!(detect("https://i.imgur.com/ARneXGP.png"), None);
    }

    #[test]
    fn giphy_gifs_are_pictures_and_clips_are_videos() {
        let gif = Some("https://media.giphy.com/media/3o7TKSjRrfIPjeiVyM/giphy.gif".to_string());
        assert_eq!(giphy_gif("https://giphy.com/gifs/cat-funny-3o7TKSjRrfIPjeiVyM"), gif);
        assert_eq!(giphy_gif("https://www.giphy.com/gifs/3o7TKSjRrfIPjeiVyM?x=1."), gif);
        assert_eq!(giphy_gif("https://giphy.com/clips/a-3o7TKSjRrfIPjeiVyM"), None);
        assert_eq!(detect("https://giphy.com/gifs/3o7TKSjRrfIPjeiVyM"), None);
        assert_eq!(detect("https://media.giphy.com/media/3o7TKSjRrfIPjeiVyM/giphy.gif"), None);
        assert_eq!(
            detect("https://giphy.com/clips/studio-hello-there-3o7TKSjRrfIPjeiVyM"),
            Some(Source::Giphy { id: "3o7TKSjRrfIPjeiVyM".into(), label: "studio hello there".into() })
        );
    }

    #[test]
    fn twitch_clips() {
        let t = |s: &str| Some(Source::TwitchClip { slug: s.into() });
        assert_eq!(detect("https://clips.twitch.tv/RoundOilyYogurt-M_nYuHSzMhd"), t("RoundOilyYogurt-M_nYuHSzMhd"));
        assert_eq!(detect("https://www.twitch.tv/yuuechka/clip/RoundOilyYogurt-M_nYuHSzMhd?filter=clips"), t("RoundOilyYogurt-M_nYuHSzMhd"));
        assert_eq!(detect("https://clips.twitch.tv/embed?clip=AbcDefGhij"), t("AbcDefGhij"));
        assert_eq!(detect("https://www.twitch.tv/yuuechka"), None);
        assert_eq!(detect("https://www.twitch.tv/videos/2960360634?t=1h2m"), Some(Source::TwitchVod { id: "2960360634".into() }));
    }

    #[test]
    fn reddit_posts() {
        let r = |p: &str| Some(Source::Reddit { path: p.into() });
        assert_eq!(detect("https://www.reddit.com/r/videos/comments/6rrwyj/that_small_heart_attack/"), r("r/videos/comments/6rrwyj"));
        assert_eq!(detect("https://old.reddit.com/r/aww/s/AbCdEf123"), r("r/aww/s/AbCdEf123"));
        assert_eq!(detect("https://redd.it/6rrwyj"), r("comments/6rrwyj"));
        assert_eq!(detect("https://www.reddit.com/r/videos/"), None);
    }

    #[test]
    fn a_reddit_video_is_read_from_the_embed_tags() {
        let page = r#"<meta property="og:title" content="A &amp; B" /><meta property="og:video" content="https://vxreddit.com/redditvideo.mp4?video_url=a&amp;audio_url=b" /><meta property="og:video:width" content="264" />"#;
        let f = reddit_found(page).unwrap();
        assert_eq!(f.mp4, "https://vxreddit.com/redditvideo.mp4?video_url=a&audio_url=b");
        assert_eq!((f.title.as_deref(), f.width), (Some("A & B"), Some(264)));
        assert!(reddit_found(r#"<meta property="og:video" content="https://youtube.com/embed/x" />"#).is_none());
    }

    #[test]
    fn a_clip_picks_720_or_the_nearest_below_it() {
        let q = |h: &[u32]| card_quality(h.iter().map(|h| (*h, h.to_string())).collect());
        assert_eq!(q(&[1080, 360, 720, 480]).as_deref(), Some("720"));
        assert_eq!(q(&[1080, 480]).as_deref(), Some("480"));
        assert_eq!(q(&[1440, 1080]).as_deref(), Some("1080"));
        assert_eq!(q(&[]), None);
    }

    #[test]
    fn magnitudes_twitch_answers_are_read() {
        let clip = json!({"type": "clip", "title": "T", "duration": 26, "thumbnail": "https://t.example/a.jpg", "channel": "who", "category": null,
            "sources": [{"height": 1080, "url": "https://c.example/1080.mp4?sig=a"}, {"height": 720, "url": "https://c.example/720.mp4?sig=a"}]});
        let f = clip_relayed(&clip).unwrap();
        assert_eq!(f.mp4, "https://c.example/720.mp4?sig=a");
        assert_eq!((f.duration, f.description.as_deref()), (Some(26.0), Some("who")));
        assert!(clip_relayed(&json!({"sources": []})).is_none());
        let vod = json!({"type": "vod", "duration": 18149, "channel": "who", "category": "Chat", "playlist": "https://usher.ttvnw.net/vod/1.m3u8?sig=a"});
        let f = vod_relayed(&vod).unwrap();
        assert_eq!(f.mp4, "https://usher.ttvnw.net/vod/1.m3u8?sig=a");
        assert_eq!((f.title, f.description.as_deref()), (None, Some("who · Chat")));
        assert!(vod_relayed(&json!({})).is_none());
    }

    #[test]
    fn magnitudes_preview_names_reddits_video() {
        let p = json!({"title": "A", "site_name": "u/x on r/y", "image": {"url": "https://i.example/a.png"},
            "video": {"url": "https://vxreddit.com/redditvideo.mp4?video_url=a", "type": "video/mp4", "width": 264, "height": 480}});
        let f = reddit_relayed(&p).unwrap();
        assert_eq!((f.width, f.height, f.description.as_deref()), (Some(264), Some(480), Some("u/x on r/y")));
        assert!(reddit_relayed(&json!({"title": "A"})).is_none());
        assert!(reddit_relayed(&json!({"video": {"url": "https://youtube.com/embed/x"}})).is_none());
    }

    #[test]
    fn post_html_reads_as_lines() {
        assert_eq!(plain("<p>Hi &amp; bye</p><p>two<br>lines</p>"), "Hi & bye\n\ntwo\nlines");
    }
}

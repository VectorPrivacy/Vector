//! Vector Hub: the public Community directory at vectorapp.io/hub.
//!
//! The list is a few KB with a weak ETag, so a revisit costs one empty 304. It is kept sealed on
//! disk, so Explore paints its last answer in the first frame, offline included. Every request is
//! a stranger's fetch: the shared lane, the chosen network, the media proxy when it is on, and
//! never a word about which Communities this account is in.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const SITE: &str = "https://vectorapp.io";
const MAX_LIST: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Hash)]
pub struct Listing {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub invite_url: String,
    /// `/api/hub/icon/<id>?v=<hash>`: square and display-sized; the hash changes with the image.
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub official: bool,
    #[serde(default)]
    pub member_count: Option<u64>,
    /// Matched on this device from the directory, so "Joined" never asks the Hub anything.
    #[serde(default)]
    pub community_id: Option<String>,
    /// The icon as a local file, once fetched.
    #[serde(skip)]
    pub icon: Option<PathBuf>,
}

impl Listing {
    pub fn members(&self) -> u64 {
        self.member_count.unwrap_or(0)
    }

    pub fn icon_href(&self) -> Option<String> {
        let u = self.icon_url.as_deref()?;
        Some(if u.starts_with('/') { format!("{SITE}{u}") } else { u.to_string() })
    }

    /// The listing's own page on the website.
    pub fn page_url(&self) -> String {
        format!("{SITE}/hub/c/{}-{}", self.id, slug(&self.name))
    }
}

fn slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            out.push(ch);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    etag: Option<String>,
    at: u64,
    listings: Vec<Listing>,
}

#[derive(Deserialize)]
struct DirEntry {
    community_id: String,
    invite_url: String,
}

fn dir() -> Option<PathBuf> {
    let d = vector_core::db::get_app_data_dir().ok()?.join("cache").join("hub");
    #[cfg(not(target_family = "wasm"))]
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

fn saved_path() -> Option<PathBuf> {
    Some(dir()?.join("list.bin"))
}

async fn read_saved() -> Saved {
    let Some(path) = saved_path() else { return Saved::default() };
    #[cfg(target_family = "wasm")]
    let plain = match vector_core::webfiles::read(&path).await {
        Ok(raw) => vector_core::vcache::unseal(raw),
        Err(e) => Err(e),
    };
    #[cfg(not(target_family = "wasm"))]
    let plain = vector_core::vcache::read(&path);
    plain.ok().and_then(|p| serde_json::from_slice(&p).ok()).unwrap_or_default()
}

async fn write_saved(s: &Saved) {
    let Some(path) = saved_path() else { return };
    let Ok(json) = serde_json::to_vec(s) else { return };
    #[cfg(target_family = "wasm")]
    if let Ok(sealed) = vector_core::vcache::seal(&json) {
        let _ = vector_core::webfiles::write(&path, &sealed).await;
    }
    #[cfg(not(target_family = "wasm"))]
    let _ = vector_core::vcache::write(&path, &json);
}

/// The last list this device saw, and when (unix seconds). Empty on a first visit.
pub async fn cached() -> (Vec<Listing>, u64) {
    let s = read_saved().await;
    let mut list = s.listings;
    attach_icons(&mut list);
    (list, s.at)
}

/// Asks the Hub whether its list changed. `None`: unchanged since the saved copy.
pub async fn refresh() -> Result<Option<Vec<Listing>>, String> {
    let saved = read_saved().await;
    let client = vector_core::net::shared_http_client();
    let url = format!("{SITE}/api/hub?icons=link");
    let mut req = vector_core::net::proxied_request(&client, reqwest::Method::GET, &url).await;
    if let Some(tag) = saved.etag.as_deref().filter(|_| !saved.listings.is_empty()) {
        req = req.header(reqwest::header::IF_NONE_MATCH, tag);
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    let now = vector_core::clock::now_secs();
    if resp.status() == reqwest::StatusCode::NOT_MODIFIED {
        write_saved(&Saved { at: now, ..saved }).await;
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(crate::t::hub_status(resp.status().as_u16()).to_string());
    }
    let etag = resp.headers().get(reqwest::header::ETAG).and_then(|v| v.to_str().ok()).map(str::to_string);
    let body = body_of(resp).await?;
    let mut listings: Vec<Listing> = serde_json::from_slice(&body).map_err(|_| crate::t::hub_invalid().to_string())?;
    for l in &mut listings {
        l.name = crate::kit::one_line(&l.name).into_owned();
    }
    match_communities(&mut listings, &saved.listings).await;
    write_saved(&Saved { etag, at: now, listings: listings.clone() }).await;
    prune_icons(&listings);
    attach_icons(&mut listings);
    Ok(Some(listings))
}

async fn body_of(resp: vector_core::net::Resp) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = futures::StreamExt::next(&mut stream).await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        if body.len() + chunk.len() > MAX_LIST {
            return Err(crate::t::hub_invalid().to_string());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Fills each listing's Community id from the directory, which lists every one by invite, so
/// which Communities this account is in stays on this device. Kept from the saved copy when the
/// directory can't be read.
async fn match_communities(listings: &mut [Listing], before: &[Listing]) {
    for l in listings.iter_mut() {
        l.community_id = before.iter().find(|b| b.invite_url == l.invite_url).and_then(|b| b.community_id.clone());
    }
    if listings.iter().all(|l| l.community_id.is_some()) {
        return;
    }
    let client = vector_core::net::shared_http_client();
    let url = format!("{SITE}/api/hub/directory");
    let Ok(resp) = vector_core::net::proxied_request(&client, reqwest::Method::GET, &url).await.send().await else { return };
    if !resp.status().is_success() {
        return;
    }
    let Ok(body) = body_of(resp).await else { return };
    let Ok(entries) = serde_json::from_slice::<Vec<DirEntry>>(&body) else { return };
    for l in listings.iter_mut() {
        if let Some(e) = entries.iter().find(|e| e.invite_url == l.invite_url) {
            l.community_id = Some(e.community_id.clone());
        }
    }
}

fn attach_icons(list: &mut [Listing]) {
    for l in list {
        l.icon = l.icon_href().and_then(|u| super::images::cached_hub_icon(&u)).map(PathBuf::from);
    }
}

/// Icons whose listing changed its picture, or left the Hub, are deleted with it.
fn prune_icons(list: &[Listing]) {
    let keep: Vec<String> = list.iter().filter_map(Listing::icon_href).collect();
    super::images::prune_hub_icons(&keep);
}

/// One listing's icon, fetched once and kept sealed.
pub async fn icon(url: String) -> Option<PathBuf> {
    super::images::cache_hub_icon(&url).await.map(PathBuf::from)
}

const WELCOMED: &str = "hub_welcomed";

/// Whether this account has been through Find your people (a cached settings read).
pub fn welcomed() -> bool {
    vector_core::db::get_sql_setting(WELCOMED.into()).ok().flatten().is_some()
}

pub fn set_welcomed() {
    let _ = vector_core::db::set_sql_setting(WELCOMED.into(), "1".into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listing_page_is_its_id_and_a_tidy_slug() {
        let l = Listing { id: 42, name: "Monero  <Community>!".into(), ..Default::default() };
        assert_eq!(l.page_url(), "https://vectorapp.io/hub/c/42-monero-community");
    }

    #[test]
    fn a_site_relative_icon_points_at_the_site() {
        let l = Listing { icon_url: Some("/api/hub/icon/7?v=ab".into()), ..Default::default() };
        assert_eq!(l.icon_href().as_deref(), Some("https://vectorapp.io/api/hub/icon/7?v=ab"));
    }

    #[test]
    fn the_api_list_reads_with_its_optional_fields_missing() {
        let raw = r#"[{"id":1,"name":"A","description":"d","category":"General","invite_url":"u","created_at":5,"official":false}]"#;
        let list: Vec<Listing> = serde_json::from_str(raw).unwrap();
        assert_eq!(list[0].members(), 0);
        assert!(list[0].icon_url.is_none());
    }
}

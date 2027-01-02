//! The Nexus on the web: listings from relays, installs verified against their Blossom hash and
//! kept in the origin's files, as v0.5.2 Vector Web keeps them.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use futures::StreamExt;
use nostr_sdk::prelude::*;
use vector_core::db;
use vector_core::webxdc::{MINIAPP_MARKETPLACE_KIND, TRUSTED_PUBLISHER, is_safe_app_id, parse_marketplace_event};

pub use vector_core::webxdc::MarketplaceApp;

const MAX_PACKAGE_BYTES: usize = 500 * 1024 * 1024;

#[derive(Default)]
struct Market {
    apps: HashMap<String, MarketplaceApp>,
    by_hash: HashMap<String, String>,
    /// Installed packages' hashes, read from each file once.
    on_disk: HashMap<String, String>,
    last_sync: u64,
}

impl Market {
    fn upsert(&mut self, app: MarketplaceApp) {
        if let Some(old) = self.apps.get(&app.id)
            && old.blossom_hash != app.blossom_hash
        {
            self.by_hash.remove(&old.blossom_hash);
        }
        if !app.blossom_hash.is_empty() {
            self.by_hash.insert(app.blossom_hash.clone(), app.id.clone());
        }
        self.apps.insert(app.id.clone(), app);
    }

    /// Take one listing learned outside a full fetch, unless the one held was signed later.
    fn merge(&mut self, mut app: MarketplaceApp) {
        if let Some(held) = self.apps.get(&app.id) {
            if held.signed_at > app.signed_at {
                return;
            }
            app.installed = held.installed;
            app.local_path = held.local_path.clone();
            app.installed_version = held.installed_version.clone();
            app.update_available = held.update_available;
            if held.icon_url == app.icon_url {
                app.icon_cached = held.icon_cached.clone();
            }
            app = app.over(held);
        }
        self.upsert(app);
    }

    fn set_installed(&mut self, id: &str, path: Option<String>, version: Option<String>, update: bool) {
        if let Some(a) = self.apps.get_mut(id) {
            a.installed = path.is_some();
            a.local_path = path;
            a.installed_version = version;
            a.update_available = update;
        }
    }
}

struct MarketKey;

fn market<R>(f: impl FnOnce(&mut Market) -> R) -> R {
    let m = db::current_session().scoped::<MarketKey, Mutex<Market>>();
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

fn now() -> u64 {
    vector_core::clock::now_secs()
}

fn install_path(id: &str) -> PathBuf {
    PathBuf::from(format!("/miniapps/marketplace/{id}.xdc"))
}

/// Tags are relay data: one spelling of each, so every page and count agrees. Names show on one line.
fn tidy(mut apps: Vec<MarketplaceApp>) -> Vec<MarketplaceApp> {
    for app in &mut apps {
        if let std::borrow::Cow::Owned(name) = crate::kit::one_line(&app.name) {
            app.name = name;
        }
        let mut seen = Vec::with_capacity(app.categories.len());
        for c in &app.categories {
            let c = c.trim().to_lowercase();
            if !c.is_empty() && !seen.contains(&c) {
                seen.push(c);
            }
        }
        app.categories = seen;
    }
    apps
}

pub fn find(id: &str) -> Option<MarketplaceApp> {
    market(|m| m.apps.get(id).cloned()).and_then(|a| tidy(vec![a]).pop())
}

/// The listing whose file is this package, by its SHA-256: an App Store game says which it is.
pub fn id_of_hash(hash: &str) -> Option<String> {
    market(|m| m.by_hash.get(&hash.to_ascii_lowercase()).or_else(|| m.by_hash.get(hash)).cloned())
}

pub fn ids() -> Vec<(String, String, bool)> {
    market(|m| m.apps.values().filter(|a| a.listed()).map(|a| (a.id.clone(), crate::kit::one_line(&a.name).into_owned(), a.installed || a.local_path.is_some())).collect())
}

pub async fn cached() -> Vec<MarketplaceApp> {
    tidy(market(|m| m.apps.values().filter(|a| a.listed()).cloned().collect()))
}

/// The listings from relays at most every 30 s; install state from the origin's files.
pub async fn refresh() -> Result<Vec<MarketplaceApp>, String> {
    let fresh = market(|m| m.last_sync > 0 && now().saturating_sub(m.last_sync) < 30);
    if !fresh {
        let client = vector_core::state::nostr_client().ok_or_else(|| crate::t::miniapp_store_not_ready().to_string())?;
        let mut filter = Filter::new().kind(Kind::from(MINIAPP_MARKETPLACE_KIND)).custom_tag(SingleLetterTag::from_char('t').expect("t is a tag letter"), "miniapp");
        if let Ok(pk) = PublicKey::from_bech32(TRUSTED_PUBLISHER) {
            filter = filter.author(pk);
        }
        let events = client.fetch_events(filter).timeout(std::time::Duration::from_secs(10)).await.map_err(|e| e.to_string())?;
        let fetched = market(|m| {
            let mut out = Vec::new();
            for event in events.iter() {
                let Some(mut app) = parse_marketplace_event(event) else { continue };
                if let Some(old) = m.apps.get(&app.id) {
                    // Of an app's copies the newest signed is the app, whichever relay answers last.
                    if old.signed_at > app.signed_at {
                        continue;
                    }
                    app.installed = old.installed;
                    app.local_path = old.local_path.clone();
                    if old.icon_url == app.icon_url {
                        app.icon_cached = app.icon_cached.or_else(|| old.icon_cached.clone());
                    }
                    app.installed_version = old.installed_version.clone();
                    app.update_available = old.update_available;
                    app = app.over(old);
                }
                m.upsert(app.clone());
                out.push(app);
            }
            m.last_sync = now();
            out
        });
        if !fetched.is_empty() {
            let _ = db::miniapps::save_marketplace_cache(&fetched);
        }
    }
    cache_icons().await;
    sync_installs().await;
    Ok(cached().await)
}

/// Icons not yet kept, a few at a time.
async fn cache_icons() {
    let wanted: Vec<(String, String)> = market(|m| m.apps.values().filter(|a| a.icon_cached.is_none()).filter_map(|a| Some((a.id.clone(), a.icon_url.clone()?))).collect());
    let got: Vec<(String, Option<String>)> = futures::stream::iter(wanted)
        .map(|(id, url)| async move { (id, super::images::cache_app_icon(&url).await) })
        .buffer_unordered(6)
        .collect()
        .await;
    market(|m| {
        for (id, path) in got {
            if let (Some(a), Some(p)) = (m.apps.get_mut(&id), path) {
                a.icon_cached = Some(p);
            }
        }
    });
}

/// Install state follows what the origin's files hold.
async fn sync_installs() {
    let listed: Vec<(String, String, String)> = market(|m| {
        m.apps.values().map(|a| (a.id.clone(), a.version.clone(), if a.delisted { String::new() } else { a.blossom_hash.clone() })).collect()
    });
    for (id, version, hash) in listed {
        let path = install_path(&id);
        if vector_core::webfiles::exists(&path).await {
            let held = match market(|m| m.on_disk.get(&id).cloned()) {
                Some(held) => Some(held),
                None => vector_core::webfiles::read(&path).await.ok().map(|b| vector_core::crypto::sha256_hex(&b)),
            };
            if let Some(held) = &held {
                market(|m| m.on_disk.insert(id.clone(), held.clone()));
            }
            let update = !hash.is_empty() && held.is_some_and(|h| !h.eq_ignore_ascii_case(&hash));
            let installed = db::miniapps::get_miniapp_installed_version(&id).unwrap_or(None).filter(|v| !update || v != &version);
            market(|m| m.set_installed(&id, Some(path.to_string_lossy().into()), installed, update));
        } else {
            market(|m| {
                m.on_disk.remove(&id);
                m.set_installed(&id, None, None, false);
            });
        }
    }
}

/// Installs are this origin's: clearing the Apps slice uninstalls them.
pub async fn sweep_installs() {
    let dir = PathBuf::from("/miniapps/marketplace");
    for name in vector_core::webfiles::list(&dir).await {
        if name.to_lowercase().ends_with(".xdc") {
            vector_core::webfiles::remove(&dir.join(name)).await;
        }
    }
    sync_installs().await;
}

async fn download_verified(url: &str, expected: &str) -> Result<Vec<u8>, String> {
    vector_core::net::validate_url_not_private(url).map_err(str::to_string)?;
    let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?;
    let resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(resp.status().to_string());
    }
    let mut bytes = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        bytes.extend_from_slice(&chunk.map_err(|e| e.to_string())?);
        if bytes.len() > MAX_PACKAGE_BYTES {
            return Err(crate::t::miniapp_too_large().into());
        }
    }
    if vector_core::crypto::sha256_hex(&bytes) != expected {
        return Err(crate::t::miniapp_hash_mismatch().into());
    }
    Ok(bytes)
}

fn listing(id: &str) -> Result<MarketplaceApp, String> {
    if !is_safe_app_id(id) {
        return Err(crate::t::miniapp_listing_not_found().into());
    }
    market(|m| m.apps.get(id).cloned()).ok_or_else(|| crate::t::miniapp_listing_not_found().to_string())
}

async fn put(id: &str, updating: bool) -> Result<String, String> {
    // A download takes what is listed now, not what was listed when the store was last read.
    if is_safe_app_id(id)
        && let Some(client) = vector_core::state::nostr_client()
        && let Some(app) = vector_core::webxdc::newest_listing(&client, id).await
    {
        market(|m| m.merge(app));
    }
    let app = listing(id)?;
    let path = install_path(id);
    let old_hash = if updating { vector_core::webfiles::read(&path).await.ok().map(|b| vector_core::crypto::sha256_hex(&b)) } else { None };
    let bytes = download_verified(&app.download_url, &app.blossom_hash).await?;
    vector_core::webfiles::write(&path, &bytes).await?;
    let path_str = path.to_string_lossy().to_string();
    if let Some(old) = old_hash.filter(|h| h != &app.blossom_hash) {
        let _ = db::miniapps::copy_miniapp_permissions(&old, &app.blossom_hash);
    }
    market(|m| {
        m.on_disk.insert(id.to_string(), app.blossom_hash.clone());
        m.set_installed(id, Some(path_str.clone()), Some(app.version.clone()), false);
    });
    if updating {
        let _ = db::miniapps::update_miniapp_version(id, &app.version);
    } else {
        let _ = db::miniapps::record_miniapp_opened_with_metadata(
            app.name.clone(),
            path_str.clone(),
            path_str.clone(),
            app.categories.join(","),
            Some(app.id.clone()),
            Some(app.version.clone()),
        );
    }
    Ok(path_str)
}

pub async fn install(id: String) -> Result<String, String> {
    put(&id, false).await
}

pub async fn update(id: String) -> Result<String, String> {
    put(&id, true).await
}

pub async fn uninstall(id: String, name: String) -> Result<(), String> {
    if !is_safe_app_id(&id) {
        return Err(crate::t::miniapp_listing_not_found().into());
    }
    vector_core::webfiles::remove(&install_path(&id)).await;
    let _ = db::miniapps::remove_miniapp_from_history(&name);
    market(|m| {
        m.on_disk.remove(&id);
        m.set_installed(&id, None, None, false);
    });
    Ok(())
}

pub async fn installed_path(id: String) -> Option<String> {
    if !is_safe_app_id(&id) {
        return None;
    }
    let path = install_path(&id);
    vector_core::webfiles::exists(&path).await.then(|| path.to_string_lossy().to_string())
}

/// `marketplace_open_app`: install when missing, then play it alone.
pub async fn open(id: String) -> Result<(), String> {
    let path = match installed_path(id.clone()).await {
        Some(p) => p,
        None => put(&id, false).await?,
    };
    crate::miniapp::open(path, String::new(), String::new(), None, None).await
}

/// One play-history entry per Nexus app: `(id, last played ms, opens)`, newest first.
pub fn plays() -> Vec<(String, i64, i64)> {
    let history = vector_core::db::miniapps::get_miniapps_history(None).unwrap_or_default();
    let mut seen: Vec<(String, i64, i64)> = Vec::new();
    for e in history {
        let Some(id) = e.marketplace_id else { continue };
        let at = e.last_opened_at * 1000;
        let count = e.open_count as i64;
        match seen.iter_mut().find(|s| s.0 == id) {
            Some(had) => {
                had.2 += count;
                had.1 = had.1.max(at);
            }
            None => seen.push((id, at, count)),
        }
    }
    seen.sort_by(|a, b| b.1.cmp(&a.1));
    seen
}

pub async fn preload() {
    if let Ok(cached) = db::miniapps::load_marketplace_cache()
        && !cached.is_empty()
    {
        market(|m| cached.into_iter().for_each(|a| m.upsert(a)));
        sync_installs().await;
    }
    let _ = refresh().await;
}

pub async fn reset() {
    market(|m| *m = Market::default());
}

/// What a launch asks the permission prompt about.
pub enum Ask {
    App(String),
    File(String),
}

/// A first launch's prompt: the bundle hash it's keyed by, and `(id, label, description)` rows.
pub struct Prompt {
    pub hash: String,
    pub name: String,
    pub items: Vec<(String, String, String)>,
}

/// `checkMiniAppPermissions` / `checkChatMiniAppPermissions`: a prompt only on an app's first
/// launch of this bundle, and only when it asks for anything.
pub async fn prompt_for(ask: Ask) -> Option<Prompt> {
    let app = match ask {
        Ask::App(id) => market(|m| m.apps.get(&id).cloned())?,
        Ask::File(path) => {
            let hash = crate::miniapp::info(path).await.ok()?.hash;
            if vector_core::db::miniapps::has_miniapp_permission_prompt(&hash).unwrap_or(true) {
                return None;
            }
            market(|m| m.by_hash.get(&hash).and_then(|id| m.apps.get(id)).cloned())?
        }
    };
    prompt_of(&app, |h| vector_core::db::miniapps::has_miniapp_permission_prompt(h).unwrap_or(true))
}

pub fn prompt_of(app: &MarketplaceApp, prompted: impl Fn(&str) -> bool) -> Option<Prompt> {
    if app.requested_permissions.trim().is_empty() || app.blossom_hash.is_empty() || prompted(&app.blossom_hash) {
        return None;
    }
    // Voice Chat is asked over the game, when it first wants it.
    let items: Vec<_> = permission_rows(&app.requested_permissions, "")
        .into_iter()
        .filter(|r| r.0 != "voice-chat")
        .map(|(id, label, sub, _)| (id, label, sub))
        .collect();
    if items.is_empty() {
        return None;
    }
    Some(Prompt { hash: app.blossom_hash.clone(), name: app.name.clone(), items })
}

/// The requested permissions this build knows, in request order: `(id, label, description, granted)`.
pub fn permission_rows(requested: &str, granted: &str) -> Vec<(String, String, String, bool)> {
    let known = vector_core::webxdc_permissions::get_all_permission_info();
    let granted: Vec<&str> = granted.split(',').filter(|s| !s.is_empty()).collect();
    requested
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|id| {
            let info = known.iter().find(|p| p.id == id)?;
            let say = |s: &str| crate::coretext::say(s).into_owned();
            Some((id.to_string(), say(&info.label), say(&info.description), granted.contains(&id)))
        })
        .collect()
}

pub fn granted(hash: &str) -> Result<String, String> {
    vector_core::db::miniapps::get_miniapp_granted_permissions(hash)
}

/// The listing's permissions, plus Voice Chat once a game has asked for it itself.
pub fn shown_permissions(requested: &str, hash: &str) -> String {
    const VOICE: &str = "voice-chat";
    let asked = vector_core::db::miniapps::get_miniapp_permission(hash, VOICE).ok().flatten().is_some();
    match requested.trim() {
        r if !asked || r.split(',').any(|p| p.trim() == VOICE) => r.to_string(),
        "" => VOICE.to_string(),
        r => format!("{r},{VOICE}"),
    }
}

pub fn set_permissions(hash: &str, perms: &[(String, bool)]) -> Result<(), String> {
    let refs: Vec<(&str, bool)> = perms.iter().map(|(p, g)| (p.as_str(), *g)).collect();
    vector_core::db::miniapps::set_miniapp_permissions(hash, &refs)
}

pub fn set_permission(hash: &str, perm: &str, granted: bool) -> Result<(), String> {
    vector_core::db::miniapps::set_miniapp_permission(hash, perm, granted)
}

pub fn revoke_permissions(hash: &str) -> Result<(), String> {
    vector_core::db::miniapps::revoke_all_miniapp_permissions(hash)
}

/// The publish form's fields, owned so they cross into the backend.
pub struct Listing {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub categories: Vec<String>,
    pub changelog: Option<String>,
    pub developer: Option<String>,
    pub source: Option<String>,
    pub permissions: Option<String>,
}

impl Listing {
    fn borrow<'a>(&'a self, version: &'a str) -> vector_core::webxdc::MarketplaceListing<'a> {
        vector_core::webxdc::MarketplaceListing {
            app_id: &self.id,
            name: &self.name,
            description: &self.description,
            version: if version.is_empty() { &self.version } else { version },
            categories: self.categories.iter().map(String::as_str).collect(),
            changelog: self.changelog.as_deref(),
            developer: self.developer.as_deref(),
            source_url: self.source.as_deref(),
            permissions: self.permissions.as_deref(),
            released_at: None,
        }
    }
}

pub fn trusted_publisher() -> &'static str {
    TRUSTED_PUBLISHER
}

/// Publishing needs the package uploaded from a file on disk; the web has none to name.
pub async fn publish(file: String, listing: Listing) -> Result<String, String> {
    let signer = vector_core::signer::active_signer()?;
    let (bytes, pkg) = vector_media::web_miniapps::read(&file).await?;
    let servers = vector_core::state::get_blossom_servers();
    let icon = match pkg.icon {
        Some((icon, mime)) => {
            let up = vector_core::blossom::upload_blob_with_failover(signer.clone(), servers.clone(), std::sync::Arc::new(icon), Some(mime), None).await;
            up.inspect_err(|e| vector_core::log_warn!("[Market] icon upload failed, listing without one: {e}")).ok().map(|url| (url, mime))
        }
        None => None,
    };
    let size = bytes.len() as u64;
    let hash = vector_core::crypto::sha256_hex(&bytes);
    let url = vector_core::blossom::upload_blob_with_failover(signer.clone(), servers, std::sync::Arc::new(bytes), Some("application/octet-stream"), None).await?;
    let icon = icon.as_ref().map(|(u, m)| (u.as_str(), *m));
    let event = vector_core::webxdc::build_marketplace_event(&signer, &listing.borrow(""), &hash, &url, size, icon).await?;
    let client = vector_core::state::nostr_client().ok_or_else(|| crate::t::miniapp_store_not_ready().to_string())?;
    vector_core::inbox_relays::send_event_pool_first_ok(&client, &event).await.map_err(|e| e.to_string())?;
    if let Some(app) = parse_marketplace_event(&event).filter(|a| a.publisher == TRUSTED_PUBLISHER) {
        market(|m| m.merge(app));
    }
    Ok(event.id.to_hex())
}

/// `marketplace_edit_listing`: a new listing over the package it already names.
pub async fn edit_listing(listing: Listing) -> Result<Vec<MarketplaceApp>, String> {
    let session = db::current_session();
    let current = market(|m| m.apps.get(&listing.id).cloned()).ok_or_else(|| crate::t::miniapp_listing_not_found().to_string())?;
    let edited = vector_core::webxdc::edit_marketplace_listing(&current, &listing.borrow(&current.version)).await?;
    if !session.is_live() {
        return Err(crate::t::miniapp_edit_account_changed().into());
    }
    Ok(keep(edited))
}

/// One changed listing into the catalogue and its cache; the list as it now stands.
fn keep(app: MarketplaceApp) -> Vec<MarketplaceApp> {
    let mut apps = market(|m| {
        m.upsert(app);
        m.apps.values().cloned().collect::<Vec<_>>()
    });
    let _ = db::miniapps::save_marketplace_cache(&apps);
    apps.retain(MarketplaceApp::listed);
    tidy(apps)
}

/// Take your own listing out of the store.
pub async fn delist(id: String) -> Result<Vec<MarketplaceApp>, String> {
    let session = db::current_session();
    let current = market(|m| m.apps.get(&id).cloned()).ok_or_else(|| crate::t::miniapp_listing_not_found().to_string())?;
    let delisted = vector_core::webxdc::delist_marketplace_app(&current).await?;
    if !session.is_live() {
        return Err(crate::t::miniapp_edit_account_changed().into());
    }
    Ok(keep(delisted))
}

//! The Nexus over the desktop's marketplace core: the catalogue, installs, updates and plays.

use vector_media::miniapps::marketplace::{self as mk, MARKETPLACE_STATE};

pub use vector_core::webxdc::MarketplaceApp;

fn handle() -> Result<tauri::AppHandle, String> {
    vector_media::TAURI_APP.get().copied().ok_or_else(|| crate::t::miniapp_store_not_ready().to_string())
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

/// One listing as the catalogue holds it now, for a caller that can't wait on it.
pub fn find(id: &str) -> Option<MarketplaceApp> {
    let app = MARKETPLACE_STATE.try_read().ok()?.get_app(id).cloned()?;
    tidy(vec![app]).pop()
}

/// The listing whose file is this package, by its SHA-256: an App Store game says which it is.
pub fn id_of_hash(hash: &str) -> Option<String> {
    let s = MARKETPLACE_STATE.try_read().ok()?;
    s.get_apps().into_iter().find(|a| a.blossom_hash.eq_ignore_ascii_case(hash)).map(|a| a.id)
}

/// Every listing's id and whether it's installed, for the start menu's search.
pub fn ids() -> Vec<(String, String, bool)> {
    MARKETPLACE_STATE
        .try_read()
        .map(|s| s.get_apps().into_iter().filter(|a| a.listed()).map(|a| (a.id, crate::kit::one_line(&a.name).into_owned(), a.installed || a.local_path.is_some())).collect())
        .unwrap_or_default()
}

pub async fn cached() -> Vec<MarketplaceApp> {
    let mut apps = MARKETPLACE_STATE.read().await.get_apps();
    apps.retain(MarketplaceApp::listed);
    tidy(apps)
}

/// `initMarketplace`'s network leg: fetch, read install status off disk, then the merged list.
pub async fn refresh() -> Result<Vec<MarketplaceApp>, String> {
    mk::fetch_marketplace_apps(true).await?;
    mk::sync_install_status_from_disk(&handle()?).await;
    Ok(cached().await)
}

/// Installs are shared by every account: clearing the Apps slice uninstalls them, unless saved.
pub async fn sweep_installs() {
    use tauri::Manager;
    let Ok(h) = handle() else { return };
    if let Ok(root) = h.path().app_data_dir() {
        for e in std::fs::read_dir(root.join("miniapps").join("marketplace")).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let file = e.metadata().is_ok_and(|m| m.is_file());
            if file && !name.starts_with('.') && name.to_lowercase().ends_with(".xdc") && !vector_core::db::saved::is_saved(&e.path().to_string_lossy()).unwrap_or(true) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    mk::sync_install_status_from_disk(&h).await;
}

pub async fn install(id: String) -> Result<String, String> {
    mk::install_marketplace_app(&handle()?, &id).await
}

pub async fn update(id: String) -> Result<String, String> {
    mk::update_marketplace_app(&handle()?, &id).await
}

pub async fn uninstall(id: String, name: String) -> Result<(), String> {
    mk::uninstall_marketplace_app(&handle()?, &id, &name).await
}

/// `marketplace_open_app`: install when missing, then play it alone.
pub async fn open(id: String) -> Result<(), String> {
    let h = handle()?;
    let path = match mk::check_app_installed(&h, &id).await {
        Some(p) => p,
        None => mk::install_marketplace_app(&h, &id).await?,
    };
    crate::miniapp::open(path, String::new(), String::new(), None, None).await
}

pub async fn installed_path(id: String) -> Option<String> {
    mk::check_app_installed(&handle().ok()?, &id).await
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
    mk::preload_marketplace_cache().await;
}

pub async fn reset() {
    MARKETPLACE_STATE.write().await.clear_for_session_reset();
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
        Ask::App(id) => MARKETPLACE_STATE.read().await.get_app(&id).cloned()?,
        Ask::File(path) => {
            let hash = crate::miniapp::info(path).await.ok()?.hash;
            if vector_core::db::miniapps::has_miniapp_permission_prompt(&hash).unwrap_or(true) {
                return None;
            }
            MARKETPLACE_STATE.read().await.get_app_by_hash(&hash).cloned()?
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
    mk::TRUSTED_PUBLISHER
}

/// `marketplace_publish_app`: upload the package, then sign its listing.
pub async fn publish(file: String, listing: Listing) -> Result<String, String> {
    let signer = vector_core::signer::active_signer().map_err(|e| format!("Failed to get signer: {e}"))?; // i18n-exempt: developer error
    let servers = vector_core::state::get_blossom_servers();
    mk::publish_to_marketplace(signer, &file, &listing.borrow(""), servers).await
}

/// `marketplace_edit_listing`: a new listing over the package it already names.
pub async fn edit_listing(listing: Listing) -> Result<Vec<MarketplaceApp>, String> {
    let session = vector_core::db::current_session();
    let current = MARKETPLACE_STATE.read().await.get_app(&listing.id).cloned().ok_or_else(|| crate::t::miniapp_listing_not_found().to_string())?;
    let edited = vector_core::webxdc::edit_marketplace_listing(&current, &listing.borrow(&current.version)).await?;
    if !session.is_live() {
        return Err(crate::t::miniapp_edit_account_changed().into());
    }
    Ok(keep(edited).await)
}

/// One changed listing into the catalogue and its cache; the list as it now stands.
async fn keep(app: MarketplaceApp) -> Vec<MarketplaceApp> {
    let mut apps = {
        let mut state = MARKETPLACE_STATE.write().await;
        state.upsert_app(app);
        state.get_apps()
    };
    if let Err(e) = vector_core::db::miniapps::save_marketplace_cache(&apps) {
        log::warn!("[Marketplace] Failed to cache the changed listing: {e}");
    }
    apps.retain(MarketplaceApp::listed);
    tidy(apps)
}

/// Take your own listing out of the store.
pub async fn delist(id: String) -> Result<Vec<MarketplaceApp>, String> {
    let session = vector_core::db::current_session();
    let current = MARKETPLACE_STATE.read().await.get_app(&id).cloned().ok_or_else(|| crate::t::miniapp_listing_not_found().to_string())?;
    let delisted = mk::delist_marketplace_app(&current).await?;
    if !session.is_live() {
        return Err(crate::t::miniapp_edit_account_changed().into());
    }
    Ok(keep(delisted).await)
}

#[cfg(test)]
mod prompt_tests {
    use super::{MarketplaceApp, prompt_of};

    #[test]
    fn a_first_launch_never_asks_for_voice_chat() {
        let asks = |requested: &str| {
            let app = MarketplaceApp { blossom_hash: "ab".into(), requested_permissions: requested.into(), ..Default::default() };
            prompt_of(&app, |_| false).map(|p| p.items.into_iter().map(|i| i.0).collect::<Vec<_>>())
        };
        assert_eq!(asks("voice-chat"), None);
        assert_eq!(asks("microphone,voice-chat"), Some(vec!["microphone".to_string()]));
    }
}

#[cfg(test)]
mod stale_file_tests {
    use super::*;
    use nostr_sdk::prelude::ToBech32;

    #[test]
    fn an_installed_file_that_is_not_the_listed_one_offers_an_update() {
        crate::bakes::test_data_dir();
        let account = nostr_sdk::prelude::Keys::generate().public_key().to_bech32().unwrap();
        vector_core::db::set_current_account(account.clone()).unwrap();
        vector_core::db::init_database(&account).unwrap();
        let root = tempfile::tempdir().unwrap();
        tauri::set_data_dir(root.path().to_path_buf());
        let handle = tauri::AppHandle::new(|_, _| {});

        use tauri::Manager;
        let dir = handle.path().app_data_dir().unwrap().join("miniapps").join("marketplace");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("stale-file-test.xdc");
        let listed = |bytes: &[u8]| MarketplaceApp {
            id: "stale-file-test".into(),
            version: "0.24.7".into(),
            blossom_hash: vector_core::crypto::sha256_hex(bytes),
            ..Default::default()
        };
        let update_offered = || async {
            mk::sync_install_status_from_disk(&handle).await;
            MARKETPLACE_STATE.read().await.get_app("stale-file-test").map(|a| a.update_available)
        };

        tokio::runtime::Runtime::new().unwrap().block_on(async {
            MARKETPLACE_STATE.write().await.merge(MarketplaceApp { signed_at: 2, ..listed(b"new build") });

            // No version was ever recorded for it: the bytes alone say it is old.
            std::fs::write(&file, b"old build").unwrap();
            assert_eq!(update_offered().await, Some(true));

            std::fs::write(&file, b"new build").unwrap();
            assert_eq!(update_offered().await, Some(false));

            MARKETPLACE_STATE.write().await.merge(MarketplaceApp { signed_at: 1, ..listed(b"old build") });
            assert_eq!(update_offered().await, Some(false), "an older copy from a relay replaces nothing");
        });
    }
}

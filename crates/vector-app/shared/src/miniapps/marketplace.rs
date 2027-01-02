//! Mini Apps Marketplace Module
//!
//! This module handles the decentralized marketplace for Mini Apps (WebXDC games/apps).
//! Games are stored on Blossom (decentralized storage) and metadata is published via Nostr
//! using Application-Specific Data events (NIP-78) with replaceable event semantics.
//!
//! ## Event Structure (Kind 30078 - Parameterized Replaceable)
//!
//! ```json
//! {
//!   "kind": 30078,
//!   "tags": [
//!     ["d", "<app-identifier>"],           // Unique app ID (for replaceability)
//!     ["name", "<app-name>"],              // Display name
//!     ["description", "<description>"],    // App description
//!     ["version", "<version>"],            // Version string
//!     ["x", "<blossom-hash>"],             // Blossom SHA-256 hash of .xdc file
//!     ["url", "<blossom-url>"],            // Full Blossom download URL
//!     ["size", "<file-size>"],             // File size in bytes
//!     ["icon", "<url>", "<mime-type>"],    // Optional: App icon URL + MIME type
//!     ["dev", "<developer-name>"],         // Optional: Developer/creator name
//!     ["src", "<source-url>"],             // Optional: Source code or website URL
//!     ["t", "miniapp"],                    // Tag for filtering
//!     ["t", "webxdc"],                     // Additional tag
//!     ["t", "<category>"],                 // Optional: Category tag (game, tool, etc.)
//!     ["permissions", "microphone,camera"] // Optional: Requested permissions (comma-separated)
//!   ],
//!   "content": "<optional-extended-description-or-changelog>"
//! }
//! ```
//!
//! The `icon` tag includes both the Blossom URL and the MIME type (e.g., "image/png",
//! "image/svg+xml") so clients can properly display the icon without downloading it first.
//!
//! The `dev` tag contains the name of the original developer/creator of the app.
//! The `src` tag contains a URL to the source code repository or website.
//!
//! Using Kind 30078 (Parameterized Replaceable Application-Specific Data) allows:
//! - Updates to overwrite previous versions (same pubkey + d-tag = replacement)
//! - Application-specific data that won't conflict with other clients
//! - Easy filtering by the "miniapp" tag

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use crate::net::ProgressReporter;
use crate::blossom;
use crate::nostr_client;
use crate::image_cache::{self, CacheResult, ImageType};
use crate::util::bytes_to_hex_string;

pub use vector_core::webxdc::{
    MarketplaceApp, MarketplaceListing, MINIAPP_MARKETPLACE_KIND, TRUSTED_PUBLISHER,
    build_marketplace_event, delist_marketplace_app, is_safe_app_id, parse_marketplace_event,
};

/// Progress reporter for marketplace downloads
/// Emits "marketplace_install_progress" events to the frontend
pub struct MarketplaceProgressReporter<'a, R: Runtime> {
    handle: &'a AppHandle<R>,
    app_id: &'a str,
}

impl<'a, R: Runtime> MarketplaceProgressReporter<'a, R> {
    pub fn new(handle: &'a AppHandle<R>, app_id: &'a str) -> Self {
        Self { handle, app_id }
    }
}

impl<'a, R: Runtime> ProgressReporter for MarketplaceProgressReporter<'a, R> {
    fn report_progress(&self, percentage: Option<u8>, _bytes_downloaded: Option<u64>, _bytes_per_sec: Option<f64>) -> Result<(), &'static str> {
        let progress = percentage.unwrap_or(0);
        let _ = self.handle.emit("marketplace_install_progress", serde_json::json!({
            "app_id": self.app_id,
            "progress": progress
        }));
        Ok(())
    }

    fn report_complete(&self) -> Result<(), &'static str> {
        let _ = self.handle.emit("marketplace_install_progress", serde_json::json!({
            "app_id": self.app_id,
            "progress": 100,
            "complete": true
        }));
        Ok(())
    }
}

/// Installation status of a marketplace app
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InstallStatus {
    /// Not installed
    NotInstalled,
    /// Currently downloading
    Downloading { progress: u8 },
    /// Installed and ready
    Installed { path: String },
    /// Installation failed
    Failed { error: String },
}

/// Marketplace state
pub struct MarketplaceState {
    /// Cached marketplace apps (keyed by app id)
    apps: HashMap<String, MarketplaceApp>,
    /// Reverse index: blossom_hash → app id (for O(1) hash lookups)
    hash_index: HashMap<String, String>,
    /// Installation status for each app
    install_status: HashMap<String, InstallStatus>,
    /// Last sync timestamp
    last_sync: u64,
    /// Trusted publishers (npubs that are allowed to publish apps)
    trusted_publishers: Vec<String>,
}

impl MarketplaceState {
    pub fn new() -> Self {
        Self {
            apps: HashMap::new(),
            hash_index: HashMap::new(),
            install_status: HashMap::new(),
            last_sync: 0,
            trusted_publishers: vec![TRUSTED_PUBLISHER.to_string()],
        }
    }

    /// Reset to a fresh state — called by `reset_session()`. Install
    /// status and version info live in the per-account DB, so the previous
    /// account's view would otherwise paint stale "installed" indicators
    /// on the new account's marketplace UI until something refreshes.
    pub fn clear_for_session_reset(&mut self) {
        *self = Self::new();
    }

    /// Take one listing learned outside a full fetch, unless the one held was signed later.
    pub fn merge(&mut self, mut app: MarketplaceApp) {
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
        self.upsert_app(app);
    }

    /// Add or update an app in the cache
    pub fn upsert_app(&mut self, app: MarketplaceApp) {
        // If the app already exists with a different hash, remove the stale index entry
        if let Some(existing) = self.apps.get(&app.id) {
            if existing.blossom_hash != app.blossom_hash {
                self.hash_index.remove(&existing.blossom_hash);
            }
        }
        if !app.blossom_hash.is_empty() {
            self.hash_index.insert(app.blossom_hash.clone(), app.id.clone());
        }
        self.apps.insert(app.id.clone(), app);
    }

    /// Get all cached apps
    /// By id, so the same apps always list the same way.
    pub fn get_apps(&self) -> Vec<MarketplaceApp> {
        let mut apps: Vec<MarketplaceApp> = self.apps.values().cloned().collect();
        apps.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        apps
    }

    /// Get a specific app by ID
    pub fn get_app(&self, id: &str) -> Option<&MarketplaceApp> {
        self.apps.get(id)
    }

    /// Get a specific app by its blossom hash (O(1) via index)
    pub fn get_app_by_hash(&self, hash: &str) -> Option<&MarketplaceApp> {
        self.hash_index.get(hash).and_then(|id| self.apps.get(id))
    }

    /// Get installation status for an app
    pub fn get_install_status(&self, id: &str) -> InstallStatus {
        self.install_status.get(id).cloned().unwrap_or(InstallStatus::NotInstalled)
    }

    /// Set installation status for an app
    pub fn set_install_status(&mut self, id: &str, status: InstallStatus) {
        // Update the app's installed flag based on status
        if let Some(app) = self.apps.get_mut(id) {
            match &status {
                InstallStatus::Installed { ref path } => {
                    app.installed = true;
                    app.local_path = Some(path.clone());
                }
                InstallStatus::NotInstalled => {
                    app.installed = false;
                    app.local_path = None;
                }
                _ => {}
            }
        }
        
        self.install_status.insert(id.to_string(), status);
    }

    /// Check if a publisher is trusted
    #[allow(dead_code)]
    pub fn is_trusted_publisher(&self, npub: &str) -> bool {
        self.trusted_publishers.iter().any(|p| p == npub)
    }

    /// Add a trusted publisher
    pub fn add_trusted_publisher(&mut self, npub: String) {
        if !self.trusted_publishers.contains(&npub) {
            self.trusted_publishers.push(npub);
        }
    }

    /// Update the installed version and update_available flag for an app
    pub fn set_app_version_info(&mut self, id: &str, installed_version: Option<String>, update_available: bool) {
        if let Some(app) = self.apps.get_mut(id) {
            app.installed_version = installed_version;
            app.update_available = update_available;
        }
    }
}

// Global marketplace state
pub static MARKETPLACE_STATE: std::sync::LazyLock<Arc<RwLock<MarketplaceState>>> = std::sync::LazyLock::new(|| Arc::new(RwLock::new(MarketplaceState::new())));

/// Serializes fetch_marketplace_apps calls to prevent concurrent relay storms.
/// Second caller waits, then checks last_sync to skip redundant fetches.
static FETCH_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Fetch marketplace apps from Nostr relays.
///
/// Serialized via FETCH_LOCK to prevent concurrent relay storms. If another
/// fetch completed within the last 30 seconds, returns the cached result
/// immediately (dedup).
pub async fn fetch_marketplace_apps(trusted_only: bool) -> Result<Vec<MarketplaceApp>, String> {
    // Serialize fetches — second caller waits, then checks last_sync
    let _guard = FETCH_LOCK.lock().await;

    // If a recent fetch already succeeded, return cached data (dedup)
    {
        let state = MARKETPLACE_STATE.read().await;
        let now = vector_core::clock::now_secs();
        if state.last_sync > 0 && now.saturating_sub(state.last_sync) < 30 {
            log_info!("[Marketplace] Skipping fetch — last sync {}s ago", now - state.last_sync);
            return Ok(state.get_apps());
        }
    }

    let client = nostr_client().ok_or("Nostr client not initialized")?;

    // Build filter for marketplace events
    let mut filter = Filter::new()
        .kind(Kind::from(MINIAPP_MARKETPLACE_KIND))
        .custom_tag(SingleLetterTag::LOWERCASE_T, "miniapp");

    // If trusted_only, filter by trusted publishers
    if trusted_only {
        let state = MARKETPLACE_STATE.read().await;
        let trusted_pubkeys: Vec<PublicKey> = state.trusted_publishers
            .iter()
            .filter_map(|npub| PublicKey::from_bech32(npub).ok())
            .collect();

        if !trusted_pubkeys.is_empty() {
            filter = filter.authors(trusted_pubkeys);
        }
    }

    // Fetch events from relays
    let events = client
        .fetch_events(filter).timeout(vector_core::relay_request_timeout(std::time::Duration::from_secs(10)))
        .await
        .map_err(|e| format!("Failed to fetch marketplace events: {}", e))?;

    // Relays can hold several copies of one app: only the newest signed is the app (an edit
    // keeps its release date, so that can't tell them apart).
    let mut releases: Vec<MarketplaceApp> = events.iter().filter_map(parse_marketplace_event).collect();
    releases.sort_unstable_by(|a, b| a.id.cmp(&b.id).then(b.signed_at.cmp(&a.signed_at)));
    releases.dedup_by(|older, newest| older.id == newest.id);
    // Looked up by URL, so a changed icon never keeps the old picture.
    for app in &mut releases {
        app.icon_cached = icon_on_disk(app.icon_url.as_deref());
    }

    let mut apps = Vec::new();

    // Scope the write lock to just the state updates
    {
        let mut state = MARKETPLACE_STATE.write().await;

        for mut app in releases {
            if let Some(existing) = state.get_app(&app.id) {
                // A relay behind on an edit made here doesn't undo it.
                if existing.signed_at > app.signed_at {
                    apps.push(existing.clone());
                    continue;
                }
                app.installed = existing.installed;
                app.local_path = existing.local_path.clone();
                app = app.over(existing);
            }

            state.upsert_app(app.clone());
            apps.push(app);
        }

        state.last_sync = vector_core::clock::now_secs();
    } // Write lock dropped — readers unblocked before I/O

    log_info!("Fetched {} marketplace apps", apps.len());

    // Persist to SQLite cache (fire-and-forget — outside the write lock)
    if !apps.is_empty() {
        if let Err(e) = crate::db::save_marketplace_cache(&apps) {
            log_warn!("[Marketplace] Failed to save cache to SQLite: {}", e);
        }
    }

    // Spawn background icon caching (no lock needed — uses owned values)
    if let Some(handle) = crate::TAURI_APP.get() {
        for app in &apps {
            if app.icon_url.is_some() && app.icon_cached.is_none() {
                let handle = handle.clone();
                let app_id = app.id.clone();
                let icon_url = app.icon_url.clone().unwrap();

                // spawn-detached: the marketplace icon cache is app-wide, not per-account.
                tokio::spawn(async move {
                    cache_miniapp_icon(&handle, &app_id, &icon_url).await;
                });
            }
        }
    }

    Ok(apps)
}

/// The icon's file, if this URL has been fetched before.
fn icon_on_disk(icon_url: Option<&str>) -> Option<String> {
    image_cache::get_cached_path(crate::TAURI_APP.get()?, icon_url?, ImageType::MiniAppIcon)
}

/// Cache a Mini App icon in the background and update the marketplace state
/// Cache is stored globally (not per-account) for deduplication across accounts.
async fn cache_miniapp_icon<R: Runtime>(
    handle: &AppHandle<R>,
    app_id: &str,
    icon_url: &str,
) {
    // A second fetch can start before the first one's icons have landed.
    static IN_FLIGHT: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
    if !IN_FLIGHT.lock().unwrap_or_else(|e| e.into_inner()).insert(icon_url.to_string()) {
        return;
    }
    let result = image_cache::cache_image(handle, icon_url, ImageType::MiniAppIcon).await;
    IN_FLIGHT.lock().unwrap_or_else(|e| e.into_inner()).remove(icon_url);
    match result {
        CacheResult::Cached(path) | CacheResult::AlreadyCached(path) => {
            // Update the marketplace state with the cached path
            let mut state = MARKETPLACE_STATE.write().await;
            if let Some(app) = state.apps.get_mut(app_id) {
                app.icon_cached = Some(path.clone());
                log_info!("[Marketplace] Cached icon for app {}: {}", app_id, path);
                // The list was handed out before this download finished.
                vector_core::traits::emit_event("marketplace_icon_cached", &serde_json::json!({ "id": app_id, "path": path }));
            }
        }
        CacheResult::Failed(e) => {
            log_warn!("[Marketplace] Failed to cache icon for {}: {}", app_id, e);
        }
    }
}

/// Force re-cache a Mini App icon (removes old cache first, then downloads fresh)
/// Used during install/update when the icon may have changed
async fn recache_miniapp_icon<R: Runtime>(
    handle: &AppHandle<R>,
    app_id: &str,
    icon_url: &str,
) {
    // Remove old cached icon first to force re-download
    if let Err(_e) = image_cache::remove_cached_image(handle, icon_url, ImageType::MiniAppIcon) {
        // Log but don't fail - the old cache might not exist
        log_info!("[Marketplace] Could not remove old icon cache for {}: {}", app_id, _e);
    }

    // Now cache the (potentially new) icon
    cache_miniapp_icon(handle, app_id, icon_url).await;
}

/// A download takes what is listed now, not what was listed when the store was last read.
async fn refresh_listing(app_id: &str) {
    let Some(client) = nostr_client() else { return };
    if let Some(app) = vector_core::webxdc::newest_listing(&client, app_id).await {
        MARKETPLACE_STATE.write().await.merge(app);
    }
}

/// Download and install a marketplace app
pub async fn install_marketplace_app<R: tauri::Runtime>(
    handle: &tauri::AppHandle<R>,
    app_id: &str,
) -> Result<String, String> {
    // Defense-in-depth: the id becomes a filesystem path below; never trust it raw.
    if !is_safe_app_id(app_id) {
        return Err("Invalid app id".to_string());
    }
    // Update status to downloading
    {
        let mut state = MARKETPLACE_STATE.write().await;
        state.set_install_status(app_id, InstallStatus::Downloading { progress: 0 });
    }
    refresh_listing(app_id).await;

    // Get app info from cache
    let app = {
        let state = MARKETPLACE_STATE.read().await;
        state.get_app(app_id).cloned()
    };

    let app = app.ok_or_else(|| format!("App not found: {}", app_id))?;

    // Get the miniapps directory
    let app_data_dir = handle.path().app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    let miniapps_dir = app_data_dir.join("miniapps").join("marketplace");
    
    // Create directory if it doesn't exist
    std::fs::create_dir_all(&miniapps_dir)
        .map_err(|e| format!("Failed to create miniapps directory: {}", e))?;

    // Download the .xdc file from Blossom
    let file_name = format!("{}.xdc", app.id);
    let file_path = miniapps_dir.join(&file_name);

    log_info!("Downloading marketplace app {} from {}", app_id, app.download_url);

    // Use the same download system as attachments for consistent progress reporting
    let reporter = MarketplaceProgressReporter::new(handle, app_id);
    let bytes = match crate::net::download_with_reporter(&app.download_url, &reporter, None).await {
        Ok(data) => data,
        Err(e) => {
            let mut state = MARKETPLACE_STATE.write().await;
            state.set_install_status(app_id, InstallStatus::Failed {
                error: e.to_string()
            });
            return Err(e.to_string());
        }
    };

    // Verify the hash matches
    let hash = bytes_to_hex_string(&vector_core::crypto::sha256::digest(&bytes));

    if hash != app.blossom_hash {
        let mut state = MARKETPLACE_STATE.write().await;
        state.set_install_status(app_id, InstallStatus::Failed { 
            error: "Hash mismatch - file may be corrupted".to_string() 
        });
        return Err("Hash mismatch - file may be corrupted".to_string());
    }

    // Through a rename: a running copy holds the old file open and must keep reading it whole.
    let temp_path = file_path.with_extension("xdc.tmp");
    std::fs::write(&temp_path, &bytes)
        .and_then(|_| std::fs::rename(&temp_path, &file_path))
        .map_err(|e| {
            let _ = std::fs::remove_file(&temp_path);
            format!("Failed to write app file: {}", e)
        })?;

    let path_str = file_path.to_string_lossy().to_string();

    // Update status to installed and emit completion event
    {
        let mut state = MARKETPLACE_STATE.write().await;
        state.set_install_status(app_id, InstallStatus::Installed { path: path_str.clone() });
    }

    // Emit 100% completion event
    let _ = handle.emit("marketplace_install_progress", serde_json::json!({
        "app_id": app_id,
        "progress": 100,
        "complete": true
    }));

    // Record to Mini Apps history so it appears in the Mini Apps panel
    // Include categories, marketplace_id, and version for proper linking
    let categories_str = app.categories.join(",");
    if let Err(e) = crate::db::record_miniapp_opened_with_metadata(
        app.name.clone(),
        path_str.clone(),
        path_str.clone(), // attachment_ref
        categories_str,
        Some(app.id.clone()),
        Some(app.version.clone()),
    ) {
        log_warn!("Failed to record installed app to history: {}", e);
        // Don't fail the install if history recording fails
    }

    // Re-cache the app icon (it may have changed or this is a fresh install)
    if let Some(ref icon_url) = app.icon_url {
        let handle_clone = handle.clone();
        let app_id_clone = app_id.to_string();
        let icon_url_clone = icon_url.clone();
        // spawn-detached: same.
        tokio::spawn(async move {
            recache_miniapp_icon(&handle_clone, &app_id_clone, &icon_url_clone).await;
        });
    }

    log_info!("Successfully installed marketplace app {} to {}", app_id, path_str);
    Ok(path_str)
}

/// Check if an app is already installed locally
pub async fn check_app_installed<R: tauri::Runtime>(
    handle: &tauri::AppHandle<R>,
    app_id: &str,
) -> Option<String> {
    // Defense-in-depth: app_id is joined into a path whose result can be opened; never trust it raw
    // (a traversal id could resolve to a planted .xdc outside the marketplace dir).
    if !is_safe_app_id(app_id) {
        return None;
    }
    let app_data_dir = handle.path().app_data_dir().ok()?;
    let file_path = app_data_dir
        .join("miniapps")
        .join("marketplace")
        .join(format!("{}.xdc", app_id));

    if file_path.exists() {
        Some(file_path.to_string_lossy().to_string())
    } else {
        None
    }
}

/// Re-derive every cached app's install status from what's actually on disk.
/// Convergent by construction: safe to run after a storage clear even if an
/// install was in flight, since disk is the single source of truth.
pub async fn sync_install_status_from_disk<R: tauri::Runtime>(handle: &tauri::AppHandle<R>) {
    let apps_info: Vec<(String, String, String)> = {
        let state = MARKETPLACE_STATE.read().await;
        // A delisted app offers no updates: an empty hash says so.
        state.get_apps().into_iter().map(|a| {
            let listed = if a.delisted { String::new() } else { a.blossom_hash };
            (a.id, a.version, listed)
        }).collect()
    };

    for (app_id, marketplace_version, listed_hash) in apps_info {
        if let Some(path) = check_app_installed(handle, &app_id).await {
            // The file says what is installed: a recorded version can be missing or wrong.
            let file = std::path::PathBuf::from(&path);
            let held = tokio::task::spawn_blocking(move || super::state::MiniAppPackage::hash_of(&file)).await.ok().flatten();
            let update_available = !listed_hash.is_empty() && held.is_some_and(|h| !h.eq_ignore_ascii_case(&listed_hash));
            let installed_version = crate::db::get_miniapp_installed_version(&app_id)
                .unwrap_or(None)
                .filter(|v| !update_available || v != &marketplace_version);

            let mut state = MARKETPLACE_STATE.write().await;
            state.set_install_status(&app_id, InstallStatus::Installed { path });
            state.set_app_version_info(&app_id, installed_version, update_available);
        } else {
            // File doesn't exist, mark as not installed
            let mut state = MARKETPLACE_STATE.write().await;
            state.set_install_status(&app_id, InstallStatus::NotInstalled);
            state.set_app_version_info(&app_id, None, false);
        }
    }
}

/// Uninstall a marketplace app by deleting the file and removing from history
pub async fn uninstall_marketplace_app<R: tauri::Runtime>(
    handle: &tauri::AppHandle<R>,
    app_id: &str,
    app_name: &str,
) -> Result<(), String> {
    // Defense-in-depth: app_id is joined straight into the delete path; never trust it raw.
    if !is_safe_app_id(app_id) {
        return Err("Invalid app id".to_string());
    }
    // Get the file path
    let app_data_dir = handle.path().app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    let file_path = app_data_dir
        .join("miniapps")
        .join("marketplace")
        .join(format!("{}.xdc", app_id));

    // Delete the file if it exists
    if file_path.exists() {
        std::fs::remove_file(&file_path)
            .map_err(|e| format!("Failed to delete app file: {}", e))?;
        log_info!("Deleted marketplace app file: {}", file_path.display());
    }

    // Remove from miniapps_history in the database
    // We need to find the entry by name (which is unique)
    if let Err(e) = crate::db::remove_miniapp_from_history(app_name) {
        log_warn!("Failed to remove app from history: {}", e);
        // Don't fail the uninstall if history removal fails
    }

    // Update the install status
    {
        let mut state = MARKETPLACE_STATE.write().await;
        state.set_install_status(app_id, InstallStatus::NotInstalled);
    }

    log_info!("Successfully uninstalled marketplace app: {}", app_id);
    Ok(())
}

/// Update a marketplace app to a new version
/// Downloads to a temp file first, verifies hash, then replaces the old file
/// This ensures the old version is only deleted after the new version is successfully downloaded
/// Also migrates permissions from the old file hash to the new file hash
pub async fn update_marketplace_app<R: tauri::Runtime>(
    handle: &tauri::AppHandle<R>,
    app_id: &str,
) -> Result<String, String> {
    // Defense-in-depth: the id becomes a filesystem path below; never trust it raw.
    if !is_safe_app_id(app_id) {
        return Err("Invalid app id".to_string());
    }
    // Update status to downloading
    {
        let mut state = MARKETPLACE_STATE.write().await;
        state.set_install_status(app_id, InstallStatus::Downloading { progress: 0 });
    }
    refresh_listing(app_id).await;

    // Get app info from cache
    let app = {
        let state = MARKETPLACE_STATE.read().await;
        state.get_app(app_id).cloned()
    };

    let app = app.ok_or_else(|| format!("App not found: {}", app_id))?;

    // Get the miniapps directory
    let app_data_dir = handle.path().app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    let miniapps_dir = app_data_dir.join("miniapps").join("marketplace");

    // Ensure directory exists
    std::fs::create_dir_all(&miniapps_dir)
        .map_err(|e| format!("Failed to create miniapps directory: {}", e))?;

    let file_name = format!("{}.xdc", app.id);
    let file_path = miniapps_dir.join(&file_name);

    // Compute the old file's hash before we replace it (for permission migration)
    let old_file_hash = if file_path.exists() {
        match super::state::hash_file(&file_path) {
            Ok(hash) => Some(bytes_to_hex_string(&hash)),
            Err(e) => {
                log_warn!("Failed to read old app file for hash: {}", e);
                None
            }
        }
    } else {
        None
    };

    // Create a temp file path for the new download
    let temp_file_name = format!("{}.xdc.tmp", app.id);
    let temp_file_path = miniapps_dir.join(&temp_file_name);

    // Use the same download system as attachments for consistent progress reporting
    let reporter = MarketplaceProgressReporter::new(handle, app_id);
    let bytes_vec = match crate::net::download_with_reporter(&app.download_url, &reporter, None).await {
        Ok(data) => data,
        Err(e) => {
            let mut state = MARKETPLACE_STATE.write().await;
            state.set_install_status(app_id, InstallStatus::Failed {
                error: e.to_string()
            });
            return Err(e.to_string());
        }
    };

    // Verify the hash matches (this is also the new file's permission hash)
    let new_file_hash = bytes_to_hex_string(&vector_core::crypto::sha256::digest(&bytes_vec));

    if new_file_hash != app.blossom_hash {
        // Clean up temp file if it exists
        let _ = std::fs::remove_file(&temp_file_path);

        let mut state = MARKETPLACE_STATE.write().await;
        state.set_install_status(app_id, InstallStatus::Failed {
            error: "Hash mismatch - file may be corrupted".to_string()
        });
        return Err("Hash mismatch - file may be corrupted".to_string());
    }

    // Write to temp file first
    std::fs::write(&temp_file_path, &bytes_vec)
        .map_err(|e| {
            let _ = std::fs::remove_file(&temp_file_path);
            format!("Failed to write temp file: {}", e)
        })?;

    // Now that we have verified the new file, we can safely replace the old one
    // Remove the old file (if it exists)
    if file_path.exists() {
        if let Err(e) = std::fs::remove_file(&file_path) {
            log_warn!("Failed to remove old app file: {}. Attempting to overwrite.", e);
        }
    }

    // Rename temp file to final location
    std::fs::rename(&temp_file_path, &file_path)
        .map_err(|e| {
            // If rename fails, try copy + delete as fallback (for cross-filesystem moves)
            if let Err(copy_err) = std::fs::copy(&temp_file_path, &file_path) {
                let _ = std::fs::remove_file(&temp_file_path);
                return format!("Failed to move temp file to final location: {} (copy also failed: {})", e, copy_err);
            }
            let _ = std::fs::remove_file(&temp_file_path);
            String::new() // Success via copy+delete
        })
        .or_else(|e| if e.is_empty() { Ok(()) } else { Err(e) })?;

    let path_str = file_path.to_string_lossy().to_string();

    // Migrate permissions from old hash to new hash
    if let Some(ref old_hash) = old_file_hash {
        if old_hash != &new_file_hash {
            log_info!("Migrating permissions from {} to {}", old_hash, new_file_hash);
            if let Err(e) = crate::db::copy_miniapp_permissions(old_hash, &new_file_hash) {
                log_warn!("Failed to migrate permissions: {}", e);
                // Don't fail the update if permission migration fails
            }
        }
    }

    // Update status to installed
    {
        let mut state = MARKETPLACE_STATE.write().await;
        state.set_install_status(app_id, InstallStatus::Installed { path: path_str.clone() });

        // Update the app's installed_version in the cache
        state.set_app_version_info(app_id, Some(app.version.clone()), false);
    }

    // Emit 100% completion event
    let _ = handle.emit("marketplace_install_progress", serde_json::json!({
        "app_id": app_id,
        "progress": 100,
        "complete": true
    }));

    // Update the version in the database
    if let Err(e) = crate::db::update_miniapp_version(app_id, &app.version) {
        log_warn!("Failed to update app version in history: {}", e);
        // Don't fail the update if version recording fails
    }

    // Re-cache the app icon (icons can change with updates)
    if let Some(ref icon_url) = app.icon_url {
        let handle_clone = handle.clone();
        let app_id_clone = app_id.to_string();
        let icon_url_clone = icon_url.clone();
        // spawn-detached: same.
        tokio::spawn(async move {
            recache_miniapp_icon(&handle_clone, &app_id_clone, &icon_url_clone).await;
        });
    }

    log_info!("Successfully updated marketplace app {} to version {} at {}", app_id, app.version, path_str);
    Ok(path_str)
}

/// Publish a Mini App to the marketplace (upload to Blossom + publish Nostr event)
#[allow(dead_code)]
pub async fn publish_to_marketplace<T: vector_core::signer::VectorSigner + Clone>(
    signer: T,
    xdc_path: &str,
    listing: &MarketplaceListing<'_>,
    blossom_servers: Vec<String>,
) -> Result<String, String> {
    // Read the .xdc file into memory
    let file_data = std::fs::read(xdc_path)
        .map_err(|e| format!("Failed to read .xdc file: {}", e))?;

    let file_size = file_data.len() as u64;

    // Calculate hash
    let blossom_hash = bytes_to_hex_string(&vector_core::crypto::sha256::digest(&file_data));

    // Extract icon from the .xdc file
    let icon_bytes = extract_icon_from_xdc(&file_data);
    
    // Upload icon to Blossom if available, tracking both URL and MIME type
    let icon_info: Option<(String, &'static str)> = if let Some(icon_data) = icon_bytes {
        log_info!("Uploading app icon to Blossom...");
        
        // Detect MIME type from icon bytes
        let mime_type = crate::util::mime_from_magic_bytes(&icon_data);
        
        match blossom::upload_blob_with_failover(
            signer.clone(),
            blossom_servers.clone(),
            Arc::new(icon_data),
            Some(mime_type),
            None,
        )
        .await
        {
            Ok(url) => {
                log_info!("Uploaded icon to Blossom: {} ({})", url, mime_type);
                Some((url, mime_type))
            }
            Err(_e) => {
                // Log warning but continue without icon
                log_info!("Warning: Failed to upload icon: {}. Continuing without icon.", _e);
                None
            }
        }
    } else {
        log_info!("No icon found in .xdc file");
        None
    };

    // Upload .xdc file to Blossom
    log_info!("Uploading {} to Blossom...", xdc_path);
    
    let download_url = blossom::upload_blob_with_failover(
        signer.clone(),
        blossom_servers,
        Arc::new(file_data),
        Some("application/octet-stream"),
        None,
    )
    .await?;

    log_info!("Uploaded to Blossom: {}", download_url);

    // Build and publish the marketplace event
    let event = build_marketplace_event(
        &signer,
        listing,
        &blossom_hash,
        &download_url,
        file_size,
        icon_info.as_ref().map(|(url, mime)| (url.as_str(), *mime)),
    )
    .await?;

    // Publish to relays
    let client = nostr_client().ok_or("Nostr client not initialized")?;
    
    crate::inbox_relays::send_event_pool_first_ok(&client, &event)
        .await
        .map_err(|e| format!("Failed to publish marketplace event: {}", e))?;

    // The publisher's own store must not go on offering the file this replaces.
    if let Some(app) = parse_marketplace_event(&event).filter(|a| a.publisher == TRUSTED_PUBLISHER) {
        MARKETPLACE_STATE.write().await.merge(app);
    }

    log_info!("Published marketplace event for app: {}", listing.app_id);
    Ok(event.id.to_hex())
}

/// Extract icon from .xdc file bytes
fn extract_icon_from_xdc(xdc_bytes: &[u8]) -> Option<Vec<u8>> {
    use std::io::{Cursor, Read};
    use vector_core::zip::ZipArchive;
    
    let cursor = Cursor::new(xdc_bytes);
    let mut archive = ZipArchive::new(cursor).ok()?;
    
    // First, try to read manifest.toml to get the icon path
    let icon_path = if let Ok(mut manifest_file) = archive.by_name("manifest.toml") {
        let mut manifest_content = String::new();
        if manifest_file.read_to_string(&mut manifest_content).is_ok() {
            // Parse manifest to get icon path
            if let Ok(manifest) = toml::from_str::<super::state::MiniAppManifest>(&manifest_content) {
                if !manifest.icon.is_empty() {
                    Some(manifest.icon)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };
    
    // Re-open archive since we consumed it
    let cursor = Cursor::new(xdc_bytes);
    let mut archive = ZipArchive::new(cursor).ok()?;
    
    // Try to get icon from manifest path or common icon names
    let icon_names = if let Some(path) = icon_path {
        vec![path]
    } else {
        vec![
            "icon.png".to_string(),
            "icon.jpg".to_string(),
            "icon.jpeg".to_string(),
            "icon.svg".to_string(),
            "icon.webp".to_string(),
        ]
    };
    
    for icon_name in icon_names {
        if let Ok(mut file) = archive.by_name(&icon_name) {
            let mut data = Vec::new();
            if file.read_to_end(&mut data).is_ok() && !data.is_empty() {
                return Some(data);
            }
        }
    }
    
    None
}

/// Preload marketplace cache from SQLite into MARKETPLACE_STATE, then refresh from network.
///
/// Called at login (after init_finished) inside a spawned task. Populates the in-memory
/// state instantly from the persistent DB cache so that permission checks
/// (marketplace_get_app_by_hash) work immediately — even before the user visits the
/// Nexus tab. Then runs a network fetch to refresh the data (sequential, not nested
/// spawn — the caller already spawned this).
pub async fn preload_marketplace_cache() {
    let t = std::time::Instant::now();
    let mut shown = None;

    // Step 1: Load from SQLite into MARKETPLACE_STATE (fast — sub-ms for ~30 apps)
    match crate::db::load_marketplace_cache() {
        Ok(apps) if !apps.is_empty() => {
            let count = apps.len();
            let mut state = MARKETPLACE_STATE.write().await;
            for mut app in apps {
                app.icon_cached = icon_on_disk(app.icon_url.as_deref());
                state.upsert_app(app);
            }
            println!("[Marketplace] Preloaded {} apps from SQLite cache ({:?})", count, t.elapsed());

            // Backfill history entries that predate marketplace_id tracking
            let apps_for_backfill = state.get_apps();
            drop(state); // Release write lock before DB I/O
            match crate::db::backfill_marketplace_ids(&apps_for_backfill) {
                Ok(n) if n > 0 => println!("[Marketplace] Backfilled marketplace_id for {} history entries", n),
                Err(e) => log_warn!("[Marketplace] Backfill failed: {}", e),
                _ => {}
            }

            // Emit cached apps to frontend immediately
            shown = emit_marketplace_apps(&apps_for_backfill, None);
        }
        Ok(_) => {
            println!("[Marketplace] No cached apps in SQLite");
        }
        Err(e) => {
            log_warn!("[Marketplace] Failed to load cache from SQLite: {}", e);
        }
    }

    // Step 2: Network refresh (sequential — caller already spawned us)
    match fetch_marketplace_apps(true).await {
        Ok(apps) => {
            emit_marketplace_apps(&apps, shown.as_deref());
        }
        Err(e) => log_warn!("[Marketplace] Background refresh failed: {}", e),
    }
}

/// Emit the marketplace apps list to the frontend, unless it is the list `shown` already.
/// Returns what it compared, for the next call.
fn emit_marketplace_apps(apps: &[MarketplaceApp], shown: Option<&str>) -> Option<String> {
    let json = serde_json::to_string(apps).ok()?;
    if shown != Some(json.as_str()) {
        vector_core::traits::emit_event("marketplace_apps_updated", &apps);
    }
    Some(json)
}


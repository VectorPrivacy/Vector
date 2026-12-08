//! Relay management Tauri commands.
//!
//! This module handles all relay-related operations:
//! - Default relay configuration
//! - Custom relay management (add/remove/toggle)
//! - Relay metrics and logging
//! - Connection monitoring and health checks

use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::sync::RwLock;
use std::sync::Arc;
use nostr_sdk::prelude::*;
use tauri::{AppHandle, Emitter, Runtime};

use crate::{nostr_client, TAURI_APP, get_blossom_servers};
use vector_core::ClientRelayExt;

// ============================================================================
// Constants
// ============================================================================

/// Default relays that come pre-configured. Re-exported from vector-core's
/// TRUSTED_RELAYS — this was a hand-maintained copy of that list, which is
/// exactly how a new default relay ended up invisible to the settings screen.
pub use vector_core::state::TRUSTED_RELAYS as DEFAULT_RELAYS;

// ============================================================================
// Types
// ============================================================================

/// Metrics tracked per relay
#[derive(serde::Serialize, Clone, Debug)]
#[derive(Default)]
pub struct RelayMetrics {
    pub ping_ms: Option<u64>,
    pub bytes_up: u64,
    pub bytes_down: u64,
    pub last_check: Option<u64>,
    pub events_received: u64,
    pub events_sent: u64,
}


/// A single log entry for a relay
#[derive(serde::Serialize, Clone, Debug)]
pub struct RelayLog {
    pub timestamp: u64,
    pub level: &'static str,
    pub message: Cow<'static, str>,
}

/// Lines kept per relay, newest first.
const RELAY_LOG_LINES: usize = 10;

/// Relay information for frontend display
#[derive(serde::Serialize)]
pub struct RelayInfo {
    pub url: String,
    pub status: String,
    pub is_default: bool,
    pub is_custom: bool,
    pub enabled: bool,
    pub mode: String,
}

/// Saved custom relay entry with optional metadata
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct CustomRelay {
    pub url: String,
    pub enabled: bool,
    #[serde(default = "default_relay_mode")]
    pub mode: String,
}

fn default_relay_mode() -> String {
    "both".to_string()
}

// ============================================================================
// Global State
// ============================================================================

// Metrics and logs for THIS account's relays: the relay list is per-account, so
// carrying A's connection history into B's Relays tab shows numbers for sockets
// B never opened.
struct RelayMetricsKey;
struct RelayLogsKey;

fn relay_metrics() -> Arc<RwLock<HashMap<String, RelayMetrics>>> {
    vector_core::db::current_session().scoped::<RelayMetricsKey, _>()
}

fn relay_logs() -> Arc<RwLock<HashMap<String, VecDeque<RelayLog>>>> {
    vector_core::db::current_session().scoped::<RelayLogsKey, _>()
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Check if a URL is a default relay
pub fn is_default_relay(url: &str) -> bool {
    let normalized = url.trim().trim_end_matches('/');
    DEFAULT_RELAYS.iter().any(|r| r.eq_ignore_ascii_case(normalized))
}

/// Validate a relay URL: `wss://`, or `ws://` for an `.i2p` host.
pub fn validate_relay_url(url: &str) -> Result<String, String> {
    vector_core::transport::validate_relay_url(url)
}

/// Is `url` on the user's own relay list (a built-in default or one they added)? Lookups that a
/// stranger could otherwise steer stay limited to these.
pub async fn is_own_relay(url: &str) -> bool {
    use vector_core::transport::aliases::normalize_host;
    let Ok(host) = normalize_host(url) else { return false };
    let same = |u: &str| normalize_host(u).is_ok_and(|h| h == host);
    if DEFAULT_RELAYS.iter().any(|d| same(d)) {
        return true;
    }
    let Some(handle) = crate::TAURI_APP.get() else { return false };
    load_custom_relays(handle).await.unwrap_or_default().iter().any(|c| same(&c.url))
}

/// Add a relay to the pool and connect it. Every connect asks the transport at that moment: one
/// made while the network is still coming up is refused in process (no socket, no DNS) and lands
/// in Terminated, which the Ready listener's Kick and the reconcile pass revive.
async fn add_relay_failsafe<F>(
    client: &nostr_sdk::prelude::Client,
    url: &str,
    mut make_caps: F,
) -> Result<(), nostr_sdk::prelude::Error>
where
    F: FnMut() -> nostr_sdk::prelude::RelayCapabilities,
{
    let newly_added = client
        .add_managed_relay(url)
        .capabilities(make_caps())
        .await?;

    // Promotion: the relay was already pooled — possibly a GOSSIP Community relay
    // (`community_relay_capabilities`). The user is now adding it as their OWN relay, so grant
    // READ+WRITE on the existing handle. Additive + in-place: keeps the single live connection and any
    // Community subscription intact (no disconnect), and lets pool-wide DM/profile ops use it.
    if !newly_added {
        // relays().all(): a pre-existing GOSSIP-only community relay isn't in `relays()` (READ/WRITE only).
        if let Ok(parsed) = nostr_sdk::prelude::RelayUrl::parse(url) {
            if let Some(relay) = client.relays().all().await.get(&parsed) {
                relay.capabilities().add(
                    nostr_sdk::prelude::RelayCapabilities::READ
                        | nostr_sdk::prelude::RelayCapabilities::WRITE,
                );
            }
        }
    }

    if let Err(e) = client.connect_relay(url).await {
        eprintln!("[Relay] connect_relay({}) failed: {}", url, e);
    }
    Ok(())
}

/// Add a log entry for a relay
/// Log `message` unless it is already this relay's newest line: a relay the network refuses
/// says so once, not on every refused connect.
fn add_relay_log_once(url: &str, level: &'static str, message: String) {
    let normalized = url.trim().trim_end_matches('/').to_lowercase();
    let repeated = relay_logs()
        .read()
        .ok()
        .and_then(|logs| logs.get(&normalized).and_then(|l| l.front()).map(|l| l.message == message))
        .unwrap_or(false);
    if !repeated {
        add_relay_log(url, level, message);
    }
}

pub fn add_relay_log(url: &str, level: &'static str, message: impl Into<Cow<'static, str>>) {
    let normalized = url.trim().trim_end_matches('/').to_lowercase();
    let timestamp = vector_core::clock::now_secs();

    let log = RelayLog {
        timestamp,
        level,
        message: message.into(),
    };

    let logs_owner = relay_logs();
    let locked = logs_owner.write();
    if let Ok(mut logs) = locked {
        let relay_logs = logs.entry(normalized).or_insert_with(|| VecDeque::with_capacity(RELAY_LOG_LINES));
        // Popped first, so the ring never grows past its lines.
        relay_logs.truncate(RELAY_LOG_LINES - 1);
        relay_logs.push_front(log);
    }
}

/// Update metrics for a relay
pub fn update_relay_metrics(url: &str, update_fn: impl FnOnce(&mut RelayMetrics)) {
    let normalized = url.trim().trim_end_matches('/').to_lowercase();
    let metrics_owner = relay_metrics();
    let locked = metrics_owner.write();
    if let Ok(mut metrics) = locked {
        let relay_metrics = metrics.entry(normalized).or_insert_with(RelayMetrics::default);
        update_fn(relay_metrics);
    }
}

/// Helper to build RelayOptions based on mode. Tor-aware: when the embedded
/// Tor service is active, the returned options carry `ConnectionMode::proxy`
/// so the new relay socket comes up through Tor immediately.
pub fn relay_capabilities_for_mode(mode: &str) -> nostr_sdk::prelude::RelayCapabilities {
    use nostr_sdk::prelude::RelayCapabilities;
    // read/write were RelayOptions in 0.44; 0.45 models them as capabilities.
    match mode {
        "read" => RelayCapabilities::READ,
        "write" => RelayCapabilities::WRITE,
        _ => RelayCapabilities::READ | RelayCapabilities::WRITE,
    }
}

/// Resolve the desired *enabled* relay set — the "north star" the reconcile
/// loop drives the live pool toward. Precedence is already baked into the DB:
/// the user's Nostr-synced relay list and manual edits persist into the
/// custom-relay and disabled-default tables, so this returns the hardcoded
/// defaults (minus any the user disabled) plus every enabled custom relay.
/// Never empty — the defaults are the floor, so there is always somewhere to
/// connect. Returns (url, mode) pairs.
async fn desired_enabled_relays<R: Runtime>(handle: &AppHandle<R>) -> Vec<(String, String)> {
    let disabled = get_disabled_default_relays(handle).await.unwrap_or_default();
    let customs = load_custom_relays(handle).await.unwrap_or_default();
    let mut out: Vec<(String, String)> = Vec::new();
    for d in DEFAULT_RELAYS {
        if disabled.iter().any(|x| x.eq_ignore_ascii_case(d)) { continue; }
        out.push(((*d).to_string(), "both".to_string()));
    }
    for c in customs {
        if c.enabled {
            out.push((c.url, c.mode));
        }
    }
    out
}

// ============================================================================
// Database Helpers
// ============================================================================

/// Get the list of custom relays from settings
async fn load_custom_relays<R: Runtime>(handle: &AppHandle<R>) -> Result<Vec<CustomRelay>, String> {
    if crate::account_manager::get_current_account().is_err() {
        return Ok(vec![]);
    }

    let conn = crate::account_manager::get_db_connection_guard(handle)?;

    let result: Option<String> = conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        rusqlite::params!["custom_relays"],
        |row| row.get(0)
    ).ok();



    match result {
        Some(json_str) => {
            serde_json::from_str(&json_str)
                .map_err(|e| format!("Failed to parse custom relays: {}", e))
        }
        None => Ok(vec![])
    }
}

/// Save the list of custom relays to settings
async fn save_custom_relays<R: Runtime>(handle: &AppHandle<R>, relays: &[CustomRelay]) -> Result<(), String> {
    if crate::account_manager::get_current_account().is_err() {
        return Err("No account selected".to_string());
    }

    let json_str = serde_json::to_string(relays)
        .map_err(|e| format!("Failed to serialize relays: {}", e))?;

    let conn = crate::account_manager::get_write_connection_guard(handle)?;

    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        rusqlite::params!["custom_relays", json_str],
    ).map_err(|e| format!("Failed to save custom relays: {}", e))?;


    Ok(())
}

/// Get the list of disabled default relays from settings
pub async fn get_disabled_default_relays<R: Runtime>(handle: &AppHandle<R>) -> Result<Vec<String>, String> {
    if crate::account_manager::get_current_account().is_err() {
        return Ok(vec![]);
    }

    let conn = crate::account_manager::get_db_connection_guard(handle)?;

    let result: Option<String> = conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        rusqlite::params!["disabled_default_relays"],
        |row| row.get(0)
    ).ok();



    match result {
        Some(json_str) => {
            serde_json::from_str(&json_str)
                .map_err(|e| format!("Failed to parse disabled default relays: {}", e))
        }
        None => Ok(vec![])
    }
}

/// Save the list of disabled default relays to settings
async fn save_disabled_default_relays<R: Runtime>(handle: &AppHandle<R>, relays: &[String]) -> Result<(), String> {
    if crate::account_manager::get_current_account().is_err() {
        return Err("No account selected".to_string());
    }

    let json_str = serde_json::to_string(relays)
        .map_err(|e| format!("Failed to serialize disabled relays: {}", e))?;

    let conn = crate::account_manager::get_write_connection_guard(handle)?;

    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        rusqlite::params!["disabled_default_relays", json_str],
    ).map_err(|e| format!("Failed to save disabled default relays: {}", e))?;


    Ok(())
}

// ============================================================================
// Tauri Commands
// ============================================================================

/// Get metrics for a relay
#[tauri::command]
pub async fn get_relay_metrics(url: String) -> Result<RelayMetrics, String> {
    let normalized = url.trim().trim_end_matches('/').to_lowercase();
    let metrics_owner = relay_metrics();
    let metrics = metrics_owner.read()
        .map_err(|_| "Failed to read metrics")?
        .get(&normalized)
        .cloned()
        .unwrap_or_default();
    Ok(metrics)
}

/// Flip vector-core's runtime log threshold (trace|debug|info|warn|error|off) —
/// the live counterpart of the VECTOR_LOG launch env, for in-session diagnostics.
#[tauri::command]
pub async fn set_log_level(level: String) -> Result<(), String> {
    if vector_core::logging::set_log_level_str(&level) {
        Ok(())
    } else {
        Err(format!("unknown log level: {level}"))
    }
}

/// Get logs for a relay
#[tauri::command]
pub async fn get_relay_logs(url: String) -> Result<Vec<RelayLog>, String> {
    let normalized = url.trim().trim_end_matches('/').to_lowercase();
    let logs_owner = relay_logs();
    let logs = logs_owner.read()
        .map_err(|_| "Failed to read logs")?
        .get(&normalized)
        .map(|l| l.iter().cloned().collect())
        .unwrap_or_default();
    Ok(logs)
}

/// A relay's NIP-11 name and icon, and whether it uses AUTH.
#[tauri::command]
pub async fn get_relay_info(url: String) -> Result<vector_core::relay_info::RelayInfo, String> {
    vector_core::relay_info::relay_info(&url).await
}

/// Get all relays with their current status
#[tauri::command]
pub async fn get_relays<R: Runtime>(handle: AppHandle<R>) -> Result<Vec<RelayInfo>, String> {
    let client = nostr_client().ok_or("Nostr client not initialized")?;

    let custom_relays = get_custom_relays(handle.clone()).await.unwrap_or_default();
    let disabled_defaults = get_disabled_default_relays(&handle).await.unwrap_or_default();

    let pool_relays = client.relays().await;

    let mut relay_infos: Vec<RelayInfo> = Vec::new();

    // Add all default relays
    for default_url in DEFAULT_RELAYS {
        let url_str = *default_url;
        let is_disabled = disabled_defaults.iter().any(|d| d.eq_ignore_ascii_case(url_str));

        // A disabled relay can still be pooled for a moment (a transient inbox send): its row
        // reads Disabled, never that socket's state.
        let (status, mode) = if is_disabled {
            ("disabled".to_string(), "both".to_string())
        } else if let Some((_, relay)) = pool_relays.iter().find(|(u, _)| u.as_str().eq_ignore_ascii_case(url_str)) {
            let status = match relay.status() {
                RelayStatus::Initialized => "initialized",
                RelayStatus::Pending => "pending",
                RelayStatus::Connecting => "connecting",
                RelayStatus::Connected => "connected",
                RelayStatus::Disconnected => "disconnected",
                RelayStatus::Terminated => "terminated",
                RelayStatus::Shutdown => "shutdown",
                RelayStatus::Banned => "banned",
                RelayStatus::Sleeping => "sleeping",
            };
            (status.to_string(), "both".to_string())
        } else {
            ("disabled".to_string(), "both".to_string())
        };

        relay_infos.push(RelayInfo {
            url: url_str.to_string(),
            status,
            is_default: true,
            is_custom: false,
            enabled: !is_disabled,
            mode,
        });
    }

    // Add custom relays
    for custom in &custom_relays {
        let status = if !custom.enabled {
            "disabled".to_string()
        } else if let Some((_, relay)) = pool_relays.iter().find(|(u, _)| u.as_str().eq_ignore_ascii_case(&custom.url)) {
            match relay.status() {
                RelayStatus::Initialized => "initialized",
                RelayStatus::Pending => "pending",
                RelayStatus::Connecting => "connecting",
                RelayStatus::Connected => "connected",
                RelayStatus::Disconnected => "disconnected",
                RelayStatus::Terminated => "terminated",
                RelayStatus::Shutdown => "shutdown",
                RelayStatus::Banned => "banned",
                RelayStatus::Sleeping => "sleeping",
            }.to_string()
        } else {
            "disabled".to_string()
        };

        relay_infos.push(RelayInfo {
            url: custom.url.clone(),
            status,
            is_default: false,
            is_custom: true,
            enabled: custom.enabled,
            mode: custom.mode.clone(),
        });
    }

    Ok(relay_infos)
}

/// Get the list of Blossom media servers
#[tauri::command]
pub async fn get_media_servers() -> Vec<String> {
    get_blossom_servers()
}

// ============================================================================
// Blossom (BUD-03) server CRUD
// ============================================================================

/// Look up a DM partner's inbox relays ahead of the first send, at most hourly per person.
#[tauri::command]
pub async fn warm_inbox_relays(npub: String) {
    if let Ok(pk) = PublicKey::parse(&npub) {
        crate::inbox_relays::refresh_in_background(pk);
    }
}

#[tauri::command]
pub async fn get_blossom_servers_config() -> Vec<vector_core::blossom_servers::BlossomServerInfo> {
    vector_core::blossom_servers::list_all_servers()
}

/// Fire-and-forget probe of a single server. No-op when a fresh
/// capability row already exists.
fn spawn_probe_for_server(server_url: String) {
    vector_core::db::spawn_bound(async move {
        // Route through the active client signer — local accounts get the
        // local GuardedSigner, bunker accounts get NostrConnect (so the
        // probe auth event is signed by the user identity, not the client
        // device key).
        let _client = match crate::nostr_client() { Some(c) => c, None => return };
        let signer = match vector_core::signer::active_signer() { Ok(s) => s, Err(_) => return };
        if vector_core::blossom_info::refresh_all(
            signer.clone(), vec![server_url.clone()], std::time::Duration::from_secs(60),
        ).await > 0 {
            vector_core::traits::emit_event("blossom_info_updated", &());
        }
        match vector_core::blossom::probe_servers_for_octet_stream(
            signer, vec![server_url],
        ).await {
            Ok(0) => {}
            Ok(_) => {
                vector_core::traits::emit_event("blossom_capabilities_updated", &());
            }
            Err(e) => vector_core::log_warn!("[Blossom Probe] Single-server probe failed: {}", e),
        }
    });
}

#[tauri::command]
pub async fn add_custom_blossom_server(url: String) -> Result<(), String> {
    vector_core::db::scoped(async move {
        let normalized = vector_core::blossom_servers::validate_url(&url)?;
        if vector_core::blossom_servers::is_default_server(&normalized) {
            return Err("Cannot add a default server as custom".to_string());
        }
        let key = normalized.to_lowercase();
        let mut customs = vector_core::blossom_servers::load_custom_blossom_servers()?;
        if customs.iter().any(|c| c.url.trim_end_matches('/').to_lowercase() == key) {
            return Err("Server already exists".to_string());
        }
        let probe_url = normalized.clone();
        customs.push(vector_core::blossom_servers::CustomBlossomServer {
            url: normalized,
            enabled: true,
        });
        vector_core::blossom_servers::save_custom_blossom_servers(&customs)?;
        vector_core::blossom_servers::refresh_cache();
        vector_core::blossom_servers::republish_blossom_servers_debounced();
        spawn_probe_for_server(probe_url);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn remove_custom_blossom_server(url: String) -> Result<bool, String> {
    vector_core::db::scoped(async move {
        let target = url.trim().trim_end_matches('/').to_lowercase();
        let mut customs = vector_core::blossom_servers::load_custom_blossom_servers()?;
        let before = customs.len();
        customs.retain(|c| c.url.trim_end_matches('/').to_lowercase() != target);
        if customs.len() == before {
            return Ok(false);
        }
        vector_core::blossom_servers::save_custom_blossom_servers(&customs)?;
        // Clean slate on re-add.
        let _ = vector_core::blossom_capabilities::purge_server(&url);
        vector_core::blossom_servers::refresh_cache();
        vector_core::blossom_servers::republish_blossom_servers_debounced();
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn toggle_custom_blossom_server(url: String, enabled: bool) -> Result<bool, String> {
    vector_core::db::scoped(async move {
        let target = url.trim().trim_end_matches('/').to_lowercase();
        let mut customs = vector_core::blossom_servers::load_custom_blossom_servers()?;
        let mut found = false;
        let mut stored_url: Option<String> = None;
        for c in customs.iter_mut() {
            if c.url.trim_end_matches('/').to_lowercase() == target {
                c.enabled = enabled;
                found = true;
                stored_url = Some(c.url.clone());
                break;
            }
        }
        if !found { return Err("Server not found".to_string()); }
        vector_core::blossom_servers::save_custom_blossom_servers(&customs)?;
        vector_core::blossom_servers::refresh_cache();
        vector_core::blossom_servers::republish_blossom_servers_debounced();
        if enabled {
            if let Some(u) = stored_url { spawn_probe_for_server(u); }
        } else {
            // Disable wipes cached capabilities so re-enable starts fresh.
            if let Some(u) = stored_url { let _ = vector_core::blossom_capabilities::purge_server(&u); }
        }
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn toggle_default_blossom_server(url: String, enabled: bool) -> Result<bool, String> {
    vector_core::db::scoped(async move {
        if !vector_core::blossom_servers::is_default_server(&url) {
            return Err("Not a default server".to_string());
        }
        let key = url.trim().trim_end_matches('/').to_lowercase();
        let mut disabled = vector_core::blossom_servers::load_disabled_default_blossom_servers()?;
        if enabled {
            disabled.retain(|d| d.trim_end_matches('/').to_lowercase() != key);
        } else if !disabled.iter().any(|d| d.trim_end_matches('/').to_lowercase() == key) {
            disabled.push(key);
        }
        vector_core::blossom_servers::save_disabled_default_blossom_servers(&disabled)?;
        vector_core::blossom_servers::refresh_cache();
        vector_core::blossom_servers::republish_blossom_servers_debounced();
        if enabled {
            spawn_probe_for_server(url);
        } else {
            let _ = vector_core::blossom_capabilities::purge_server(&url);
        }
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn get_blossom_server_capabilities(url: String) -> Result<Vec<vector_core::blossom_capabilities::CapabilityEntry>, String> {
    vector_core::blossom_capabilities::list_for_server(&url)
}

/// Pre-flight: whether any enabled server would take this file, and if not,
/// why each one refuses. MIME is resolved server-side via the same
/// `mime_from_extension` table the upload uses, so the pre-flight key
/// matches the upload's cache row.
#[tauri::command]
pub async fn blossom_upload_verdict(
    extension: String,
    size_bytes: u64,
    is_encrypted: bool,
) -> vector_core::blossom_capabilities::UploadVerdict {
    let mime = vector_core::crypto::mime_from_extension(&extension);
    let servers = vector_core::state::get_blossom_servers();
    // Asked as a file is picked, before the user has chosen to send it: the moment to
    // have the connection ready.
    let warm = servers.clone();
    vector_core::db::spawn_bound(async move {
        vector_core::blossom::warm_upload_connection(warm, mime, is_encrypted, size_bytes).await;
    });
    vector_core::blossom_capabilities::upload_verdict(&servers, mime, is_encrypted, size_bytes)
}

/// A media server's information document, personalised for this account:
/// tier, per-file limit, storage and daily allowances. `None` when the server
/// publishes none. Refetched when the held copy is older than half a minute,
/// which is what the dialog wants; ranking reads the cache directly.
/// This device's history with a media server — latency, speed, reachability —
/// and the status the list shows for it.
#[derive(serde::Serialize)]
pub struct BlossomServerStats {
    pub stats: Option<vector_core::blossom_stats::ServerStats>,
    pub status: vector_core::blossom_stats::ServerStatus,
}

#[tauri::command]
pub async fn get_blossom_server_stats(url: String, enabled: bool) -> BlossomServerStats {
    BlossomServerStats {
        stats: vector_core::blossom_stats::stats_for(&url),
        status: vector_core::blossom_stats::status_for(&url, enabled),
    }
}

/// Everything the dialog can paint without asking the network: the last
/// document held for this account, this device's history, and the status
/// they imply. The dialog opens on this so its first frame is its final
/// shape; a refresh then changes numbers in place.
#[derive(serde::Serialize)]
pub struct BlossomServerSnapshot {
    pub info: Option<vector_core::blossom_info::ServerInfo>,
    pub stats: Option<vector_core::blossom_stats::ServerStats>,
    pub status: vector_core::blossom_stats::ServerStatus,
}

#[tauri::command]
pub async fn get_blossom_server_snapshot(url: String, enabled: bool) -> BlossomServerSnapshot {
    BlossomServerSnapshot {
        info: vector_core::blossom_info::cached(&url),
        stats: vector_core::blossom_stats::stats_for(&url),
        status: vector_core::blossom_stats::status_for(&url, enabled),
    }
}

#[tauri::command]
pub async fn get_blossom_server_info(url: String) -> Result<Option<vector_core::blossom_info::ServerInfo>, String> {
    let signer = vector_core::signer::active_signer()?;
    vector_core::blossom_info::refresh(&signer, &url, std::time::Duration::from_secs(30)).await
}

/// Get the list of custom relays from settings (Tauri command)
#[tauri::command]
pub async fn get_custom_relays<R: Runtime>(handle: AppHandle<R>) -> Result<Vec<CustomRelay>, String> {
    load_custom_relays(&handle).await
}

/// Toggle a default relay's enabled state
#[tauri::command]
pub async fn toggle_default_relay<R: Runtime>(handle: AppHandle<R>, url: String, enabled: bool) -> Result<bool, String> {
    if !is_default_relay(&url) {
        return Err("Not a default relay".to_string());
    }

    let normalized_url = url.trim().trim_end_matches('/').to_string();
    let mut disabled = get_disabled_default_relays(&handle).await?;

    if enabled {
        disabled.retain(|d| !d.eq_ignore_ascii_case(&normalized_url));
    } else {
        if !disabled.iter().any(|d| d.eq_ignore_ascii_case(&normalized_url)) {
            disabled.push(normalized_url.clone());
        }
    }

    save_disabled_default_relays(&handle, &disabled).await?;

    if let Some(client) = nostr_client() {
        if enabled {
            // Wrap with tor_aware_relay_options so a re-enabled default relay
            // doesn't come up Direct when Tor is on (or pre-bootstrap). The
            // failsafe helper handles the boot-completes-mid-call race.
            match add_relay_failsafe(&client, &normalized_url, || {
                relay_capabilities_for_mode("both")
            }).await {
                Ok(_) => println!("[Relay] Enabled default relay: {}", normalized_url),
                Err(e) => eprintln!("[Relay] Failed to enable default relay: {}", e),
            }
        } else {
            if let Err(e) = client.remove_relay(&normalized_url).await {
                eprintln!("[Relay] Note: Could not disable default relay in pool: {}", e);
            } else {
                println!("[Relay] Disabled default relay: {}", normalized_url);
                restore_discovery_role(&client, &normalized_url).await;
            }
        }
        crate::inbox_relays::republish_inbox_relays_debounced();
    }

    Ok(true)
}

/// Add a custom relay URL
#[tauri::command]
pub async fn add_custom_relay<R: Runtime>(handle: AppHandle<R>, url: String, mode: Option<String>) -> Result<CustomRelay, String> {
    let normalized_url = validate_relay_url(&url)?;

    let relay_mode = mode.unwrap_or_else(|| "both".to_string());
    if !["read", "write", "both"].contains(&relay_mode.as_str()) {
        return Err("Invalid mode. Must be 'read', 'write', or 'both'".to_string());
    }

    let mut relays = load_custom_relays(&handle).await?;

    if relays.iter().any(|r| r.url.eq_ignore_ascii_case(&normalized_url)) {
        return Err("Relay already exists".to_string());
    }

    if is_default_relay(&normalized_url) {
        return Err("Cannot add default relay as custom relay".to_string());
    }

    let new_relay = CustomRelay {
        url: normalized_url,
        enabled: true,
        mode: relay_mode.clone(),
    };

    relays.push(new_relay.clone());
    save_custom_relays(&handle, &relays).await?;

    if let Some(client) = nostr_client() {
        if !client.relays().await.is_empty() {
            match add_relay_failsafe(&client, &new_relay.url, || {
                relay_capabilities_for_mode(&relay_mode)
            }).await {
                Ok(_) => {
                    println!("[Relay] Added custom relay to pool: {} (mode: {})", new_relay.url, relay_mode);
                    crate::inbox_relays::republish_inbox_relays_debounced();
                }
                Err(e) => eprintln!("[Relay] Failed to add relay to pool: {}", e),
            }
        }
    }

    Ok(new_relay)
}

/// Remove a custom relay URL
#[tauri::command]
pub async fn remove_custom_relay<R: Runtime>(handle: AppHandle<R>, url: String) -> Result<bool, String> {
    let mut relays = load_custom_relays(&handle).await?;

    let original_len = relays.len();
    relays.retain(|r| !r.url.eq_ignore_ascii_case(&url));

    if relays.len() == original_len {
        return Ok(false);
    }

    save_custom_relays(&handle, &relays).await?;

    if let Some(client) = nostr_client() {
        if let Err(e) = client.remove_relay(&url).await {
            eprintln!("[Relay] Note: Could not remove relay from pool: {}", e);
        } else {
            println!("[Relay] Removed custom relay from pool: {}", url);
            restore_discovery_role(&client, &url).await;
        }
    }

    // Republish regardless of pool removal result — config changed either way
    crate::inbox_relays::republish_inbox_relays_debounced();

    Ok(true)
}

/// Toggle a custom relay's enabled state
#[tauri::command]
pub async fn toggle_custom_relay<R: Runtime>(handle: AppHandle<R>, url: String, enabled: bool) -> Result<bool, String> {
    let mut relays = load_custom_relays(&handle).await?;

    let mut found = false;
    let mut relay_mode = "both".to_string();

    for relay in relays.iter_mut() {
        if relay.url.eq_ignore_ascii_case(&url) {
            relay.enabled = enabled;
            relay_mode = relay.mode.clone();
            found = true;
            break;
        }
    }

    if !found {
        return Err("Relay not found".to_string());
    }

    save_custom_relays(&handle, &relays).await?;

    if let Some(client) = nostr_client() {
        if enabled {
            match add_relay_failsafe(&client, &url, || relay_capabilities_for_mode(&relay_mode)).await {
                Ok(_) => println!("[Relay] Enabled custom relay: {} (mode: {})", url, relay_mode),
                Err(e) => eprintln!("[Relay] Failed to enable relay: {}", e),
            }
        } else {
            if let Err(e) = client.remove_relay(&url).await {
                eprintln!("[Relay] Note: Could not disable relay in pool: {}", e);
            } else {
                println!("[Relay] Disabled custom relay: {}", url);
                restore_discovery_role(&client, &url).await;
            }
        }
        crate::inbox_relays::republish_inbox_relays_debounced();
    }

    Ok(true)
}

/// Update a custom relay's mode (read/write/both)
#[tauri::command]
pub async fn update_relay_mode<R: Runtime>(handle: AppHandle<R>, url: String, mode: String) -> Result<bool, String> {
    if !["read", "write", "both"].contains(&mode.as_str()) {
        return Err("Invalid mode. Must be 'read', 'write', or 'both'".to_string());
    }

    let mut relays = load_custom_relays(&handle).await?;

    let mut found = false;
    let mut is_enabled = false;

    for relay in relays.iter_mut() {
        if relay.url.eq_ignore_ascii_case(&url) {
            relay.mode = mode.clone();
            is_enabled = relay.enabled;
            found = true;
            break;
        }
    }

    if !found {
        return Err("Relay not found".to_string());
    }

    save_custom_relays(&handle, &relays).await?;

    if is_enabled {
        if let Some(client) = nostr_client() {
            let _ = client.remove_relay(&url).await;
            match add_relay_failsafe(&client, &url, || relay_capabilities_for_mode(&mode)).await {
                Ok(_) => println!("[Relay] Updated relay mode: {} -> {}", url, mode),
                Err(e) => {
                    eprintln!("[Relay] Failed to update relay mode: {}", e);
                    restore_discovery_role(&client, &url).await;
                }
            }
        }
        // Republish regardless — relay was removed and mode config changed either way
        crate::inbox_relays::republish_inbox_relays_debounced();
    }

    Ok(true)
}

/// Boot-time DM Relay List sync. The Relays tab IS the kind 10050 list:
/// fetch the newest published copy, apply inbound changes locally (adopt new
/// entries, revive re-listed ones, retire ones a newer list dropped), then
/// run the merge-publish for any outbound diff.
pub async fn reconcile_dm_relay_list<R: Runtime>(handle: AppHandle<R>) {
    let Some(client) = nostr_client() else { return };

    let fetched = match vector_core::inbox_relays::fetch_own_inbox_list(&client).await {
        Ok(f) => f,
        Err(e) => {
            eprintln!("[Relay] DM relay list sync skipped: {}", e);
            return;
        }
    };


    if let Some((remote, remote_ts)) = fetched.clone() {
        let (ours, declined) = local_relay_view(&handle).await;

        // The tab IS the list: entries both published and enabled locally are
        // co-owned, whoever first listed them — else a disable on this device
        // could never propagate (and would be reverted by other devices).
        let shared: Vec<String> = ours
            .iter()
            .filter(|u| {
                let n = vector_core::inbox_relays::normalize_relay_url(u);
                remote
                    .iter()
                    .any(|r| vector_core::inbox_relays::normalize_relay_url(r) == n)
            })
            .cloned()
            .collect();
        vector_core::inbox_relays::note_contributed(&shared);

        let plan =
            vector_core::inbox_relays::plan_inbound_reconcile(&remote, remote_ts, &ours, &declined);
        if plan.adopt.is_empty() && plan.revive.is_empty() && plan.retire.is_empty() {
            vector_core::inbox_relays::note_list_seen(remote_ts);
        } else {
            apply_inbound_reconcile(&handle, &client, plan, remote_ts).await;
        }
    }

    // Publish against the store-derived list, not pool state (the pool can
    // transiently hold a DM recipient's relays and miss a failed-connect
    // adoptee).
    let (ours_now, _) = local_relay_view(&handle).await;
    if let Err(e) =
        vector_core::inbox_relays::publish_inbox_relays_synced(&client, fetched, Some(ours_now))
            .await
    {
        eprintln!("[Relay] Failed to publish inbox relays: {}", e);
    }
}

/// (enabled, disabled) relay urls from the same per-account stores the
/// Relays tab edits.
async fn local_relay_view<R: Runtime>(handle: &AppHandle<R>) -> (Vec<String>, Vec<String>) {
    let customs = load_custom_relays(handle).await.unwrap_or_default();
    let disabled_defaults = get_disabled_default_relays(handle).await.unwrap_or_default();
    let mut ours: Vec<String> = DEFAULT_RELAYS
        .iter()
        .filter(|d| !disabled_defaults.iter().any(|x| x.eq_ignore_ascii_case(d)))
        .map(|s| s.to_string())
        .collect();
    let mut declined: Vec<String> = disabled_defaults;
    for c in customs {
        if c.enabled {
            ours.push(c.url);
        } else {
            declined.push(c.url);
        }
    }
    (ours, declined)
}

/// Apply an inbound reconcile plan: mutate the persisted relay stores in one
/// tight load-mutate-save pass (bounding the race window against concurrent
/// relay commands), then reconcile the live pool, then record ONLY the
/// entries actually applied as our contribution (retire fires solely for
/// contributed entries; without this a merge would resurrect a relay a newer
/// remote list deliberately dropped).
async fn apply_inbound_reconcile<R: Runtime>(
    handle: &AppHandle<R>,
    client: &nostr_sdk::prelude::Client,
    plan: vector_core::inbox_relays::InboundReconcile,
    remote_ts: u64,
) {
    vector_core::db::scoped(async move {
        use vector_core::inbox_relays::normalize_relay_url as norm;

        let adopts: Vec<String> = plan
            .adopt
            .iter()
            .filter_map(|u| validate_relay_url(u).ok())
            .collect();

        // Store mutation: no awaits between load and save beyond the loads
        // themselves, so a user relay edit landing mid-apply isn't clobbered.
        let mut customs = load_custom_relays(handle).await.unwrap_or_default();
        let mut disabled_defaults = get_disabled_default_relays(handle).await.unwrap_or_default();
        let mut customs_dirty = false;
        let mut defaults_dirty = false;
        let mut applied_adopts: Vec<String> = Vec::new();
        let mut applied_revives: Vec<String> = Vec::new();
        let mut applied_retires: Vec<String> = Vec::new();

        for url in &adopts {
            if customs.iter().any(|c| norm(&c.url) == norm(url)) {
                continue;
            }
            customs.push(CustomRelay { url: url.clone(), enabled: true, mode: "both".to_string() });
            customs_dirty = true;
            applied_adopts.push(url.clone());
        }
        for url in &plan.revive {
            let n = norm(url);
            if let Some(pos) = disabled_defaults.iter().position(|d| norm(d) == n) {
                applied_revives.push(disabled_defaults.remove(pos));
                defaults_dirty = true;
            } else if let Some(c) = customs.iter_mut().find(|c| norm(&c.url) == n) {
                if !c.enabled {
                    c.enabled = true;
                    customs_dirty = true;
                    applied_revives.push(c.url.clone());
                }
            }
        }
        for url in &plan.retire {
            let n = norm(url);
            if let Some(d) = DEFAULT_RELAYS.iter().find(|d| norm(d) == n) {
                if !disabled_defaults.iter().any(|x| norm(x) == n) {
                    disabled_defaults.push(d.to_string());
                    defaults_dirty = true;
                    applied_retires.push(url.clone());
                }
            } else if let Some(c) = customs.iter_mut().find(|c| norm(&c.url) == n) {
                if c.enabled {
                    c.enabled = false;
                    customs_dirty = true;
                    applied_retires.push(url.clone());
                }
            }
        }

        // The loads above await; a swap could have landed since the caller's
        // check. Nothing before this line has side effects.
        if customs_dirty {
            let _ = save_custom_relays(handle, &customs).await;
        }
        if defaults_dirty {
            let _ = save_disabled_default_relays(handle, &disabled_defaults).await;
        }

        // Pool reconciliation for what was actually applied.
        for url in &applied_adopts {
            if let Err(e) = add_relay_failsafe(client, url, || relay_capabilities_for_mode("both")).await {
                eprintln!("[Relay] Adopted relay add failed for {}: {}", url, e);
            }
            println!("[Relay] Adopted from DM relay list: {}", url);
            add_relay_log(url, "info", "Adopted from your DM relay list");
        }
        for url in &applied_revives {
            let mode = customs
                .iter()
                .find(|c| norm(&c.url) == norm(url))
                .map(|c| c.mode.clone())
                .unwrap_or_else(|| "both".to_string());
            let _ = add_relay_failsafe(client, url, || relay_capabilities_for_mode(&mode)).await;
            println!("[Relay] Re-enabled from DM relay list: {}", url);
        }
        for url in &applied_retires {
            let _ = client.remove_relay(url.as_str()).await;
            restore_discovery_role(client, url).await;
            println!("[Relay] Retired (removed on another device): {}", url);
            add_relay_log(url, "info", "Disabled (removed from your DM relay list elsewhere)");
        }

        let mut contributed = applied_adopts;
        contributed.extend(applied_revives);
        vector_core::inbox_relays::note_contributed(&contributed);
        vector_core::inbox_relays::note_list_seen(remote_ts);

        // The Relays panel may be open; let it re-pull.
        let _ = handle.emit("relay_list_updated", ());
    })
    .await
}

/// A user remove/disable of a url that doubles as a Discovery Relay must
/// demote it back to its discovery role, not evict it: nothing re-adds a
/// lost Discovery Relay until the next full connect().
async fn restore_discovery_role(client: &Client, url: &str) {
    let norm = vector_core::inbox_relays::normalize_relay_url(url);
    let is_discovery = vector_core::state::discovery_relay_iter()
        .any(|d| vector_core::inbox_relays::normalize_relay_url(d) == norm);
    if !is_discovery {
        return;
    }
    let pool = client.clone();
    if pool.add_managed_relay(url).capabilities(vector_core::discovery_relay_capabilities()).await.is_ok() {
        let _ = pool.connect_relay(url).await;
        println!("[Relay] Restored Discovery Relay role: {}", url);
    }
}

/// Validate a relay URL without saving it
#[tauri::command]
pub async fn validate_relay_url_cmd(url: String) -> Result<String, String> {
    validate_relay_url(&url)
}

/// Tracks whether the relay-monitor task is live for the current session.
/// Whether THIS account's relay monitor is running. Per-account because the
/// monitor task exits with its channel when the account's client drops; a
/// process-wide flag would stay true and the next account's relay-status UI
/// would freeze with no monitor ever spawning.
struct MonitorStarted;

fn monitor_started() -> Arc<std::sync::atomic::AtomicBool> {
    vector_core::db::current_session().scoped::<MonitorStarted, _>()
}

struct CatchupAfterSync;
struct SeenConnected;

/// Relays that reconnected during the boot sync, each waiting for one catch-up once it ends.
fn catchup_after_sync() -> Arc<std::sync::Mutex<std::collections::HashSet<String>>> {
    vector_core::db::current_session().scoped::<CatchupAfterSync, _>()
}

/// Relays that have connected at least once this session: only a REconnect can drop events.
fn seen_connected() -> Arc<std::sync::Mutex<std::collections::HashSet<String>>> {
    vector_core::db::current_session().scoped::<SeenConnected, _>()
}

/// Catch up what a dropped live subscription or a stretch away missed, for the live account.
fn catch_up(what: vector_core::live_subs::CatchUp) {
    use vector_core::live_subs::CatchUp;
    vector_core::db::spawn_bound(async move {
        let Some(client) = nostr_client() else { return };
        match what {
            CatchUp::Relay(url) => {
                let has_read = matches!(client.relay(&url).await, Ok(Some(r)) if r.capabilities().has_read());
                if has_read {
                    if let Some(handle) = TAURI_APP.get().cloned() {
                        crate::commands::sync::fetch_messages(handle, false, Some(url.clone())).await;
                    }
                }
                crate::commands::community::trigger_community_reconnect_resync(url, has_read);
            }
            CatchUp::All { .. } => {
                // The boot sync is already fetching everything.
                if crate::STATE.lock().await.is_syncing {
                    return;
                }
                for (url, relay) in client.relays().all().await {
                    crate::commands::community::trigger_community_reconnect_resync(url.to_string(), relay.capabilities().has_read());
                }
                crate::commands::sync::dm_catch_up_retrying(vector_core::dm_catchup::Opts { is_new: true, only: None, bootstrap: false }).await;
            }
        }
    });
}

/// The window is back after `away_ms` hidden, or the network came back (`network`): relays are
/// proven or redialled, live subscriptions re-armed, and the gap caught up where needed.
#[tauri::command]
pub async fn resume_after_away(away_ms: u64, network: Option<bool>) -> Result<(), String> {
    let client = nostr_client().ok_or("no session")?;
    let suspended = network.unwrap_or(false);
    vector_core::db::spawn_bound(async move { vector_core::live_subs::revive(&client, away_ms, suspended).await });
    Ok(())
}

#[tauri::command]
pub async fn monitor_relay_connections() -> Result<bool, String> {
    if monitor_started().swap(true, std::sync::atomic::Ordering::SeqCst) {
        return Ok(false);
    }

    // Wait for client/app to be available — monitor is started fire-and-forget from
    // frontend, so returning Err would silently kill it forever (MONITOR_STARTED stays true).
    let (client, handle) = loop {
        if let (Some(c), Some(h)) = (nostr_client(), TAURI_APP.get()) {
            break (c, h.clone());
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    };

    let monitor = match client.monitor() {
        Some(m) => m,
        None => {
            monitor_started().store(false, std::sync::atomic::Ordering::SeqCst);
            return Err("Failed to get monitor".to_string());
        }
    };
    vector_core::live_subs::set_catch_up(catch_up);
    vector_core::live_subs::watch(&client);
    vector_core::live_subs::start_wake_watch();
    let mut receiver = monitor.subscribe();

    // Spawn task for real-time relay status notifications
    let handle_clone = handle.clone();
    let monitored = client.clone();
    // spawn-detached: relay status notifications — pool health, which is the live pool by definition.
    tokio::spawn(async move {
        loop {
            // A lagged receiver skips ahead; only a closed channel ends the monitor.
            let notification = match receiver.recv().await {
                Ok(n) => n,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            };
            match notification {
                MonitorNotification::StatusChanged { relay_url, status } => {
                    let url_str = relay_url.to_string();
                    let status_str = match status {
                        RelayStatus::Initialized => "initialized",
                        RelayStatus::Pending => "pending",
                        RelayStatus::Connecting => "connecting",
                        RelayStatus::Connected => "connected",
                        RelayStatus::Disconnected => "disconnected",
                        RelayStatus::Terminated => "terminated",
                RelayStatus::Shutdown => "shutdown",
                        RelayStatus::Banned => "banned",
                        RelayStatus::Sleeping => "sleeping",
                    };

                    let log_level = match status {
                        RelayStatus::Connected => "info",
                        RelayStatus::Disconnected | RelayStatus::Terminated => "warn",
                        RelayStatus::Banned => "error",
                        _ => "info",
                    };
                    match vector_core::transport::refuses(&url_str).filter(|_| status != RelayStatus::Connected) {
                        Some(why) => add_relay_log_once(&url_str, "info", why),
                        None => add_relay_log(&url_str, log_level, format!("Status changed to {}", status_str)),
                    }

                    let _ = handle_clone.emit("relay_status_change", serde_json::json!({
                        "url": url_str,
                        "status": status_str
                    }));

                    if status == RelayStatus::Connected {
                        // Vector owns reconnects (`reconnect(false)`), so a fresh socket carries no
                        // live sub. Boot included: under Tor and I2P relays come up mid-sync.
                        // The client this monitor belongs to: on Android, bg-sync swaps another in
                        // as the global while this one's relays keep reconnecting.
                        if let (client, Ok(relay_url)) = (monitored.clone(), nostr_sdk::prelude::RelayUrl::parse(&url_str)) {
                            // spawn-detached: reconnecting one relay — socket work, no account storage.
                            tokio::spawn(async move {
                                vector_core::resubscribe_relay_after_reconnect(&client, &relay_url).await;
                            });
                        }
                        // Only trigger single-relay sync for REconnections (mid-session).
                        // During initial sync, the main sync already covers all relays.
                        let is_syncing = {
                            let state = crate::STATE.lock().await;
                            state.is_syncing
                        };
                        // What this relay is to us decides what it can have missed: DMs only
                        // where we read, Community planes only on a Community relay. Someone
                        // else's inbox, connected for one send, is neither.
                        let (has_read, has_gossip) = match vector_core::state::nostr_client() {
                            Some(client) => match client.relay(&url_str).await {
                                Ok(Some(r)) => (r.capabilities().has_read(), r.capabilities().has_gossip()),
                                _ => (false, false),
                            },
                            None => (false, false),
                        };
                        let reconnect = !seen_connected().lock().unwrap_or_else(|e| e.into_inner()).insert(url_str.clone());
                        if has_read && is_syncing && reconnect && catchup_after_sync().lock().unwrap_or_else(|e| e.into_inner()).insert(url_str.clone()) {
                            // The resent live sub misses what landed while this socket was down, and
                            // the sync may already have passed the relay: catch it up when it ends.
                            let (handle_inner, url_string) = (handle_clone.clone(), url_str.clone());
                            vector_core::db::spawn_bound(async move {
                                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15 * 60);
                                while crate::STATE.lock().await.is_syncing {
                                    if !vector_core::db::session_is_live() || std::time::Instant::now() > deadline {
                                        return;
                                    }
                                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                                }
                                catchup_after_sync().lock().unwrap_or_else(|e| e.into_inner()).remove(&url_string);
                                if vector_core::db::session_is_live() {
                                    crate::commands::sync::fetch_messages(handle_inner, false, Some(url_string)).await;
                                }
                            });
                        }
                        if !is_syncing && has_read {
                            let handle_inner = handle_clone.clone();
                            let url_string = url_str.clone();
                            // spawn-detached: one relay's status toast.
                            tokio::spawn(async move {
                                crate::commands::sync::fetch_messages(handle_inner, false, Some(url_string)).await;
                            });
                        }
                        if !is_syncing && reconnect && (has_read || has_gossip) {
                            // Communities catch up on a REconnect only: plane fetches dial their
                            // relays themselves, so the boot sync never waited on this socket.
                            // Discovery-MODE relays (kind-10050 indexers that are not also
                            // default relays — mirrors the pool-add rule) hold no community
                            // planes: their reconnects must not queue a full sweep. A relay
                            // whose pooled flags include READ is a real user/default relay
                            // regardless of list membership and keeps its resync.
                            let norm = vector_core::inbox_relays::normalize_relay_url(&url_str);
                            let discovery_only = !has_read
                                && vector_core::state::discovery_relay_iter()
                                    .any(|d| vector_core::inbox_relays::normalize_relay_url(d) == norm)
                                && !DEFAULT_RELAYS
                                    .iter()
                                    .any(|d| vector_core::inbox_relays::normalize_relay_url(d) == norm);
                            if !discovery_only {
                                crate::commands::community::trigger_community_reconnect_resync(url_str.clone(), has_read);
                            }
                        }
                    }
                }
            }
        }
    });

    // Spawn health check task — checks relay responsiveness and reconnects dead relays.
    // Uses a 10s timeout to avoid false positives on busy relays, and runs every 60s
    // to prevent a disconnect→reconnect→sync death loop.
    let client_health = client.clone();
    let handle_health = handle.clone();
    // spawn-detached: the health probe must probe whichever pool is live.
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        // Bytes each relay had delivered when last checked: a relay that sent anything since
        // is serving, so it skips the probe.
        let heard = std::sync::Mutex::new(HashMap::<RelayUrl, usize>::new());

        loop {
            let relays = client_health.relays().await;

            // Concurrently: a probe may wait its whole Tor budget, and in series one slow relay
            // delays every other relay's check and revival by that much.
            let (client_health, handle_health, heard) = (&client_health, &handle_health, &heard);
            futures_util::future::join_all(relays.iter().map(|(url, relay)| async move {
                let status = relay.status();

                if status == RelayStatus::Connected {
                    let received = relay.stats().bytes_received();
                    let before = heard.lock().unwrap().insert(url.clone(), received);
                    if before.is_some_and(|b| received > b) {
                        let now_secs = vector_core::clock::now_secs();
                        update_relay_metrics(&url.to_string(), |m| m.last_check = Some(now_secs));
                        return;
                    }
                    // An id no event can have: the relay answers with a bare EOSE.
                    let test_filter = Filter::new().id(EventId::from_byte_array([0; 32]));

                    let start = std::time::Instant::now();
                    // A false "unhealthy" verdict costs a full disconnect/reconnect cycle,
                    // so the probe budget has to follow the transport in use.
                    let probe = vector_core::relay_request_timeout(std::time::Duration::from_secs(8));
                    let result = tokio::time::timeout(
                        probe + std::time::Duration::from_secs(2),
                        client_health.fetch_events(nostr_sdk::prelude::ReqTarget::manual(vec![url.to_string()].into_iter().map(|u| (u, vec![test_filter.clone()]))))
                            .timeout(probe)
                    ).await;

                    heard.lock().unwrap().insert(url.clone(), relay.stats().bytes_received());
                    let elapsed = start.elapsed();
                    let url_str = url.to_string();
                    let ping_ms = elapsed.as_millis() as u64;
                    let now_secs = vector_core::clock::now_secs();

                    match result {
                        Ok(Ok(_events)) => {
                            update_relay_metrics(&url_str, |m| {
                                m.ping_ms = Some(ping_ms);
                                m.last_check = Some(now_secs);
                            });
                        }
                        Ok(Err(e)) => {
                            add_relay_log(&url_str, "warn", format!("Health check failed: {}", e));
                            relay.disconnect();
                            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                            add_relay_log(&url_str, "info", "Attempting reconnection...");
                            let _ = relay.try_connect().timeout(vector_core::relay_connect_timeout(std::time::Duration::from_secs(10))).await;
                            let _ = handle_health.emit("relay_health_check", serde_json::json!({
                                "url": url_str,
                                "healthy": false,
                                "action": "force_reconnect"
                            }));
                        }
                        Err(_) => {
                            add_relay_log(&url_str, "warn", "Health check failed: timeout");
                            relay.disconnect();
                            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                            add_relay_log(&url_str, "info", "Attempting reconnection...");
                            let _ = relay.try_connect().timeout(vector_core::relay_connect_timeout(std::time::Duration::from_secs(10))).await;
                            let _ = handle_health.emit("relay_health_check", serde_json::json!({
                                "url": url_str,
                                "healthy": false,
                                "action": "force_reconnect"
                            }));
                        }
                    }
                // Not `Disconnected`/`Pending`: `try_connect` is a silent no-op on both.
                // The reconcile loop rescues Pending, and a Disconnected relay is one
                // whose own reconnect is enabled and already retrying.
                } else if vector_core::transport::cycle::revivable(relay) {
                    let url_str = url.to_string();
                    add_relay_log(&url_str, "info", "Attempting reconnection...");
                    let _ = relay.try_connect().timeout(vector_core::relay_connect_timeout(std::time::Duration::from_secs(10))).await;
                    let _ = handle_health.emit("relay_health_check", serde_json::json!({
                        "url": url_str,
                        "healthy": false,
                        "action": "force_reconnect"
                    }));
                }
            })).await;

            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
    });

    // Pool reconcile: nostr-sdk auto-reconnect is off by design (every registration
    // goes through `add_managed_relay`), so a relay that drops can leave the pool
    // entirely and never return on its own.
    // Every 10s while something needs repair, re-add any enabled relay missing from
    // the pool and reconnect dead ones; once all is well it waits for a status change.
    // The short warmup covers the startup window. Re-resolves the active client each
    // pass so an account swap can't reconcile a stale pool.
    let handle_recon = handle.clone();
    // spawn-detached: the reconciler re-resolves the active client each pass, deliberately.
    tokio::spawn(async move {
        let norm = |u: &str| u.trim_end_matches('/').to_ascii_lowercase();
        // First time each relay was seen sitting in `Pending`. See the rescue below.
        let mut pending_since: std::collections::HashMap<String, std::time::Instant> =
            std::collections::HashMap::new();
        tokio::time::sleep(std::time::Duration::from_secs(8)).await;

        loop {
            let client = nostr_client();
            // Subscribed before the pass, so a status change during it still ends the wait below.
            let mut changes = client.as_ref().and_then(|c| c.monitor()).map(|m| m.subscribe());
            let mut settled = false;
            if let Some(client) = client {
                let desired = desired_enabled_relays(&handle_recon).await;
                let pool = client.clone();
                let pool_keys: Vec<String> = client.relays().await.keys()
                    .map(|k| norm(&k.to_string()))
                    .collect();

                // Re-add anything in the desired set that's missing entirely.
                let mut missing = false;
                for (url, mode) in &desired {
                    let absent = !pool_keys.iter().any(|k| k == &norm(url));
                    missing |= absent;
                    if absent
                        && pool.add_managed_relay(url.as_str()).capabilities(relay_capabilities_for_mode(mode)).await.is_ok() {
                            println!("[Reconcile] re-added missing relay {}; connecting...", url);
                            add_relay_log(url.as_str(), "info", "Reconcile: re-added missing relay; connecting...");
                            if let Ok(Some(relay)) = pool.relay(url.as_str()).await {
                                let _ = relay.try_connect().timeout(vector_core::relay_connect_timeout(std::time::Duration::from_secs(8))).await;
                            }
                        }
                }

                // Rescue relays wedged in `Pending`. `Relay::connect()` marks a relay
                // Pending *before* checking whether the previous connection task is still
                // unwinding, and bails out of spawning a new one if it is — leaving the
                // relay Pending with nothing driving it. `try_connect()` can't recover it
                // either: Pending isn't a connectable status, so it returns Ok and does
                // nothing. Forcing Terminated first makes it connectable again.
                //
                // Scanned across `all()` capabilities because Pending is unrecoverable on
                // any relay, and rescuing it only finishes a connection already asked for.
                // Deliberately NOT Tor-aware, unlike every other budget here: Pending is only
                // held between `connect()` and the spawned task's first poll, which sets
                // Connecting before any socket work. Its duration is network-independent, so
                // 15s is already orders of magnitude above anything legitimate.
                let stuck_after = std::time::Duration::from_secs(15);
                let all_relays = client.relays().all().await;
                pending_since.retain(|k, _| all_relays.keys().any(|u| norm(&u.to_string()) == *k));
                for (url, relay) in all_relays {
                    let key = norm(&url.to_string());
                    if relay.status() != RelayStatus::Pending {
                        pending_since.remove(&key);
                        continue;
                    }
                    let since = *pending_since.entry(key.clone()).or_insert_with(std::time::Instant::now);
                    if since.elapsed() >= stuck_after {
                        add_relay_log(url.as_str(), "warn", "Wedged in Pending; forcing reconnect");
                        relay.disconnect();
                        let _ = relay.try_connect().timeout(vector_core::relay_connect_timeout(std::time::Duration::from_secs(5))).await;
                        // Restart the clock so a relay that keeps re-wedging is retried on
                        // the same interval rather than every pass.
                        pending_since.insert(key, std::time::Instant::now());
                    }
                }

                // Reconnect present-but-dead relays — the manual replacement
                // for nostr-sdk's disabled auto-reconnect. Not `Disconnected`: that
                // status only occurs on relays whose own reconnect is enabled, which
                // are already retrying on their own schedule.
                // Concurrently: over Tor each attempt may take its full 60 s budget, and one
                // unreachable relay must not hold every other relay's revival behind it.
                // A relay the network refuses by policy (I2P-Only) waits for that to change.
                let budget = vector_core::relay_connect_timeout(std::time::Duration::from_secs(5));
                futures_util::future::join_all(
                    client.relays().await.into_values()
                        .filter(vector_core::transport::cycle::revivable)
                        .map(|relay| async move { let _ = relay.try_connect().timeout(budget).await; }),
                ).await;

                settled = !missing
                    && client.relays().all().await.values().all(|r| {
                        r.status() != RelayStatus::Pending && !vector_core::transport::cycle::revivable(r)
                    });
            }

            match changes.as_mut().filter(|_| settled) {
                // Nothing to repair: wait for a relay to change status, with a slow sweep for
                // what changes without one (a relay leaving the pool).
                Some(rx) => {
                    let _ = tokio::time::timeout(std::time::Duration::from_secs(60), rx.recv()).await;
                }
                None => tokio::time::sleep(std::time::Duration::from_secs(10)).await,
            }
        }
    });

    Ok(true)
}

// ============================================================================
// Connection Commands
// ============================================================================

/// Connect to all configured relays (default + custom)
/// Returns `true` if the client connected, `false` if already connected
#[tauri::command]
pub async fn connect<R: Runtime>(handle: AppHandle<R>) -> bool {
    // Frontend invokes `connect` speculatively on every reload; if
    // login hasn't installed the client yet, return `false` so the
    // frontend's retry path handles the no-op.
    let Some(client) = nostr_client() else { return false; };

    // If we're already connected to some relays - skip and tell the frontend our client is already online
    if !client.relays().await.is_empty() {
        return false;
    }

    // Get disabled default relays and custom relays concurrently
    let (disabled_defaults, custom_relays_result) = tokio::join!(
        get_disabled_default_relays(&handle),
        get_custom_relays(handle.clone())
    );
    let disabled_defaults = disabled_defaults.unwrap_or_default();

    // Collect all relays to add (URL, options, is_default, mode_info)
    let mut relays_to_add: Vec<(String, nostr_sdk::prelude::RelayCapabilities, bool, String)> = Vec::new();

    // Add default relays (unless disabled)
    for default_url in DEFAULT_RELAYS {
        let is_disabled = disabled_defaults.iter().any(|d| d.eq_ignore_ascii_case(default_url));
        if !is_disabled {
            relays_to_add.push((
                default_url.to_string(),
                relay_capabilities_for_mode("both"),
                true,
                "both".to_string(),
            ));
        } else {
            println!("[Relay] Skipping disabled default relay: {}", default_url);
            add_relay_log(default_url, "info", "Skipped (disabled by user)");
        }
    }

    // Add custom relays
    if let Ok(custom_relays) = custom_relays_result {
        for relay in custom_relays {
            if relay.enabled {
                relays_to_add.push((
                    relay.url,
                    relay_capabilities_for_mode(&relay.mode),
                    false,
                    relay.mode,
                ));
            }
        }
    }

    // Add Discovery Relays (kind 10050 sync/publish only). GOSSIP|PING keeps
    // them out of every pool-wide DM/profile op. Skipped when the url is
    // already a user relay: the adds below race in parallel, and a discovery
    // add landing first would pin the url to GOSSIP|PING, silencing a relay
    // the user relies on for DMs.
    for url in vector_core::state::discovery_relay_iter() {
        let norm = vector_core::inbox_relays::normalize_relay_url(url);
        let is_user_relay = relays_to_add
            .iter()
            .any(|(u, ..)| vector_core::inbox_relays::normalize_relay_url(u) == norm);
        if is_user_relay {
            continue;
        }
        relays_to_add.push((
            url.to_string(),
            vector_core::discovery_relay_capabilities(),
            false,
            "discovery".to_string(),
        ));
    }

    // Add all relays in parallel
    let pool = client.clone();
    let add_futures: Vec<_> = relays_to_add.into_iter().map(|(url, opts, is_default, mode)| {
        let pool = pool.clone();
        async move {
            match pool.add_managed_relay(&url).capabilities(opts).await {
                Ok(_) => {
                    if is_default {
                        println!("[Relay] Added default relay: {}", url);
                        add_relay_log(&url, "info", "Added to relay pool");
                    } else {
                        println!("[Relay] Added custom relay: {} (mode: {})", url, mode);
                        add_relay_log(&url, "info", format!("Added to relay pool (mode: {})", mode));
                    }
                }
                Err(e) => {
                    if is_default {
                        eprintln!("[Relay] Failed to add default relay {}: {}", url, e);
                    } else {
                        eprintln!("[Relay] Failed to add custom relay {}: {}", url, e);
                    }
                    add_relay_log(&url, "error", format!("Failed to add: {}", e));
                }
            }
        }
    }).collect();

    futures_util::future::join_all(add_futures).await;

    // Connect to all added relays
    client.connect().await;

    // Post-connect: sync the DM Relay List (kind 10050). The Relays tab IS
    // that list — inbound changes from other devices/apps apply locally,
    // then any outbound diff merge-publishes.
    let reconcile_handle = handle.clone();
    vector_core::db::spawn_bound(async move {
        // Small delay to let relay connections stabilise
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        reconcile_dm_relay_list(reconcile_handle).await;
    });

    true
}

// Handler list for this module (for reference):
// - get_relays
// - get_media_servers
// - get_custom_relays
// - add_custom_relay
// - remove_custom_relay
// - toggle_custom_relay
// - toggle_default_relay
// - update_relay_mode
// - validate_relay_url_cmd
// - get_relay_metrics
// - get_relay_logs
// - monitor_relay_connections
// - connect

#[cfg(test)]
mod managed_relay_invariant {
    /// Vector owns every reconnect (see the reconcile loop). `reconnect` is the one
    /// relay option `ClientBuilder` can't default, so a bare `add_relay` silently
    /// re-enables the pool's own retry schedule — which is invisible to the health
    /// check, fights our loop over the same socket, and was how 13 of 17 registration
    /// sites ended up with it on. Enforced here rather than by review.
    #[test]
    fn every_registration_goes_through_add_managed_relay() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let trees = [root.join("src"), root.join("../crates/vector-core/src")];

        let mut offenders = Vec::new();
        let mut managed = 0usize;
        let mut stack: Vec<std::path::PathBuf> = trees.to_vec();
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                for entry in std::fs::read_dir(&path).into_iter().flatten().flatten() {
                    stack.push(entry.path());
                }
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let Ok(src) = std::fs::read_to_string(&path) else { continue };
            for (i, line) in src.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                managed += code.matches(".add_managed_relay(").count();
                // The trait impl is one legitimate caller; `.reconnect(true)` marks a standalone
                // client that no reconcile loop drives, so the choice is still explicit.
                if code.contains(".add_relay(") && !code.contains(".reconnect(false)") && !code.contains(".reconnect(true)") {
                    offenders.push(format!("{}:{}", path.display(), i + 1));
                }
            }
        }

        // Positive control: a wrong scan path would find no offenders and pass
        // vacuously, which is worse than having no test at all.
        assert!(
            managed >= 15,
            "only saw {managed} managed registrations — the source scan is not reading the trees"
        );

        assert!(
            offenders.is_empty(),
            "bare `add_relay` re-enables the pool's own reconnect; use `add_managed_relay` (or `.reconnect(true)` on a standalone client):\n  {}",
            offenders.join("\n  ")
        );
    }
}

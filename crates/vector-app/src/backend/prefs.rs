//! The account's own lists that sync across devices, and the profile actions that change them.
//! Each synced list is a projection of local state, republished whenever that state changes.

use serde_json::json;
use vector_core::db;
use vector_core::notify;
use vector_core::state::STATE;
use vector_core::synced_prefs::{self, IdList, NicknameMap, Pref};

/// Publish `pref`'s projection behind the caller: the UI has already moved.
pub fn publish_projection(pref: Pref) {
    if matches!(pref, Pref::Blocks | Pref::Mutes | Pref::Nicknames | Pref::Notify) {
        synced_prefs::mark_edited(pref);
    }
    // Archiving calls this from the UI thread, outside any runtime.
    #[cfg(not(target_family = "wasm"))]
    let _runtime = match tokio::runtime::Handle::try_current() {
        Ok(_) => None,
        Err(_) => match super::RT.get() {
            Some(rt) => Some(rt.enter()),
            None => return,
        },
    };
    db::spawn_bound(publish(pref));
}

/// Publish an edit an earlier run left unsent, which is not worth a prompt from the signer.
pub fn republish(pref: Pref) {
    db::spawn_bound(vector_core::signer::unprompted(publish(pref)));
}

async fn publish(pref: Pref) {
    let Some(client) = vector_core::state::nostr_client() else {
        return;
    };
    // Never publish a list not yet reconciled with the relay copy.
    if !synced_prefs::is_hydrated(pref) {
        return;
    }
    if pref == Pref::Settings {
        match synced_prefs::publish_settings(&client, true).await {
            Ok(Some(json)) => super::emit(
                "synced_settings_updated",
                synced_prefs::SyncedSettings::from_json(&json).view(),
            ),
            Ok(None) => {}
            Err(e) => eprintln!("[SyncedPrefs] publishing {} failed: {e}", pref.d_tag()),
        }
        return;
    }
    let json = match pref {
        Pref::Blocks => {
            let mut l = IdList::default();
            for p in vector_core::profile::sync::get_blocked_users().await {
                let _ = l.add(&p.id);
            }
            l.to_json()
        }
        Pref::Mutes => {
            // The same predicate `apply_mutes` reads with, so an inherited mute stays inherited.
            let mut l = IdList::default();
            let state = STATE.lock().await;
            for c in state
                .chats
                .iter()
                .filter(|c| notify::legacy_muted_for_chat(c))
            {
                let _ = l.add(&c.id);
            }
            drop(state);
            for id in db::v1_purge::purged_muted_chats() {
                let _ = l.add(&id);
            }
            l.to_json()
        }
        Pref::Notify => notify::to_wire().to_json(),
        Pref::Nicknames => {
            let mut m = NicknameMap::default();
            let state = STATE.lock().await;
            for p in state.profiles.iter().filter(|p| !p.nickname().is_empty()) {
                if let Some(npub) = state.interner.resolve(p.id) {
                    let _ = m.set(npub, p.nickname());
                }
            }
            drop(state);
            m.to_json()
        }
        Pref::Banners | Pref::Archive => synced_prefs::load_local_raw(pref).unwrap_or_default(),
        Pref::Rail | Pref::Start | Pref::Presence | Pref::Gifs | Pref::Theme => return synced_prefs::flush_layout(pref).await,
        Pref::Settings => return,
        Pref::Read | Pref::ReadRecent => return vector_core::read_sync::flush().await,
    };
    if let Err(e) = synced_prefs::publish_raw(&client, pref, &json).await {
        eprintln!("[SyncedPrefs] publishing {} failed: {e}", pref.d_tag());
    }
}

/// Bring `chats.muted` in line with what the notify chain resolves to, persisting and
/// surfacing only the rows that moved.
async fn reconcile_mirror() {
    // An unloaded cache answers "default" for every scope: acting on it would clear every mute.
    if !notify::is_loaded() {
        notify::warm();
        if !notify::is_loaded() {
            return;
        }
    }
    let (changed, slims, resolved) = {
        let mut state = STATE.lock().await;
        let now = notify::now_ms();
        let mut moved: Vec<(String, bool)> = Vec::new();
        let mut rows = Vec::with_capacity(state.chats.len());
        for i in 0..state.chats.len() {
            let want = notify::resolve(
                &state.chats[i].id,
                state.chats[i].metadata.community_id(),
                now,
            );
            if state.chats[i].muted != want.muted {
                state.chats[i].muted = want.muted;
                moved.push((state.chats[i].id.clone(), want.muted));
            }
            rows.push(json!({
                "id": state.chats[i].id,
                "muted": want.muted,
                "notify": want.ring.as_u8(),
                "everyone": notify::everyone_pings_for_chat(&state.chats[i]),
                "community_muted": notify::community_muted_for_chat(&state.chats[i]),
            }));
        }
        let slims: Vec<_> = state
            .chats
            .iter()
            .filter(|c| moved.iter().any(|(id, _)| id == &c.id))
            .map(|c| db::chats::SlimChatDB::from_chat(c, &state.interner))
            .collect();
        (moved, slims, rows)
    };
    for slim in slims {
        let _ = db::chats::save_slim_chat(&slim);
    }
    for (chat_id, muted) in &changed {
        vector_core::traits::emit_event_json(
            "chat_muted",
            json!({ "chat_id": chat_id, "value": muted }),
        );
    }
    vector_core::traits::emit_event_json("notify_prefs_changed", json!({ "chats": resolved }));
}

/// Adopting a sibling's list: bring the mirror and the counts along, publishing nothing back.
pub(crate) async fn reconcile_local() {
    reconcile_mirror().await;
    reseed_unread().await;
    vector_core::emit_event("unread_counts_stale", &json!({ "chats": [] }));
}

async fn reseed_unread() {
    let counts = db::events::unread_counts().await.unwrap_or_default();
    STATE.lock().await.unread_seed(counts);
}

/// Mute or unmute a chat for good; the new state.
pub async fn toggle_mute(chat_id: String) -> Option<bool> {
    db::scoped(async move {
        {
            let mut state = STATE.lock().await;
            // Muting someone known only from a community: the DM row holds the mute.
            if state.get_chat(&chat_id).is_none() {
                if !chat_id.starts_with("npub1") {
                    return None;
                }
                state.create_dm_chat(&chat_id);
            }
        }
        let now = notify::now_ms();
        let muted = !notify::prefs(&chat_id).muted_at(now);
        let until = if muted {
            notify::MUTE_FOREVER
        } else {
            notify::MUTE_OFF
        };
        notify::set_mute(&chat_id, until).ok()?;
        reconcile_mirror().await;
        reseed_unread().await;
        publish_projection(Pref::Notify);
        publish_projection(Pref::Mutes);
        Some(muted)
    })
    .await
}

/// One notify scope as a menu needs it: what it stores, and what its chain resolves to.
#[derive(Clone, Debug, Default)]
pub struct NotifyView {
    pub scope_id: String,
    /// Stored here alone; `None` inherits.
    pub level: Option<&'static str>,
    pub effective_level: &'static str,
    pub mute_until: i64,
    pub muted: bool,
    pub suppress_everyone: Option<bool>,
    pub suppress_roles: Option<bool>,
    pub everyone_muted_globally: bool,
}

/// The community first (when there is one), then each scope resolved against it.
pub fn notify_views(community_id: Option<String>, scopes: Vec<String>) -> Vec<NotifyView> {
    notify::warm();
    let now = notify::now_ms();
    let cid = community_id.as_deref();
    let view = |scope: &str, community: Option<&str>| {
        let stored = notify::prefs(scope);
        let resolved = notify::resolve(scope, community, now);
        NotifyView {
            scope_id: scope.to_string(),
            level: stored.level.map(|l| l.as_str()),
            effective_level: resolved.level.as_str(),
            mute_until: stored.mute_until,
            muted: resolved.muted,
            suppress_everyone: stored.suppress_everyone,
            suppress_roles: stored.suppress_roles,
            everyone_muted_globally: !notify::everyone_allowed(None),
        }
    };
    let mut out: Vec<NotifyView> = cid.map(|id| view(id, None)).into_iter().collect();
    out.extend(
        scopes
            .iter()
            .filter(|s| Some(s.as_str()) != cid)
            .map(|s| view(s, cid)),
    );
    out
}

async fn reconcile_notify() {
    reconcile_mirror().await;
    reseed_unread().await;
    vector_core::emit_event("unread_counts_stale", &json!({ "chats": [] }));
    publish_projection(Pref::Notify);
}

/// `level` is "all", "mentions" or "nothing"; `None` inherits.
pub async fn set_notify_level(scope_id: String, level: Option<&'static str>) -> Result<(), String> {
    let parsed = match level {
        None => None,
        Some(s) => {
            Some(notify::NotifyLevel::from_label(s).ok_or_else(|| format!("unknown level: {s}"))?) // i18n-exempt: developer error
        }
    };
    db::scoped(async move {
        notify::set_level(&scope_id, parsed)?;
        reconcile_notify().await;
        Ok(())
    })
    .await
}

/// 0 unmutes; a negative length mutes until turned back on.
pub async fn set_notify_mute(scope_id: String, duration_ms: i64) -> Result<(), String> {
    let until = match duration_ms {
        0 => notify::MUTE_OFF,
        d if d < 0 => notify::MUTE_FOREVER,
        d => notify::now_ms().saturating_add(d),
    };
    db::scoped(async move {
        notify::set_mute(&scope_id, until)?;
        reconcile_notify().await;
        publish_projection(Pref::Mutes);
        Ok(())
    })
    .await
}

pub async fn set_suppress_everyone(
    community_id: String,
    suppress: Option<bool>,
) -> Result<(), String> {
    db::scoped(async move {
        notify::set_suppress_everyone(&community_id, suppress)?;
        reconcile_notify().await;
        Ok(())
    })
    .await
}

/// Whether this account's Roles, mentioned in `community_id`, may ping it.
pub async fn set_suppress_roles(community_id: String, suppress: Option<bool>) -> Result<(), String> {
    db::scoped(async move {
        notify::set_suppress_roles(&community_id, suppress)?;
        reconcile_notify().await;
        Ok(())
    })
    .await
}

pub async fn block(npub: String) -> bool {
    let ok = vector_core::profile::sync::block_user(npub.clone(), &super::sync::ProfileHandler).await;
    if ok {
        super::notify::blocked(&npub);
        reseed_unread().await;
        publish_projection(Pref::Blocks);
    }
    ok
}

pub async fn unblock(npub: String) -> bool {
    let ok = vector_core::profile::sync::unblock_user(npub, &super::sync::ProfileHandler).await;
    if ok {
        reseed_unread().await;
        publish_projection(Pref::Blocks);
    }
    ok
}

pub async fn set_nickname(npub: String, nickname: String) -> bool {
    let ok = vector_core::profile::sync::set_nickname(npub, nickname, &super::sync::ProfileHandler)
        .await;
    if ok {
        publish_projection(Pref::Nicknames);
    }
    ok
}

/// Fetch a profile now, ahead of the background queue.
pub fn refresh(npub: String) {
    vector_core::profile::sync::refresh_profile_now(npub);
}

/// Let a DM request in without answering it.
pub async fn accept(npub: String) -> Result<(), String> {
    vector_core::profile::sync::accept_chat(npub).await
}

/// The request senders whose pictures show anyway: a Community we hold counts them.
pub async fn request_mutuals() -> Vec<String> {
    vector_core::requests::request_mutuals().await
}

/// The account's boolean settings, each with its default when never set.
pub fn sql_bools(keys: &[(&'static str, bool)]) -> Vec<bool> {
    keys.iter()
        .map(
            |(key, default)| match vector_core::db::settings::get_sql_setting(key.to_string()) {
                Ok(Some(v)) => v == "true" || v == "1",
                _ => *default,
            },
        )
        .collect()
}

pub fn set_sql(key: &'static str, value: String) {
    let _ = vector_core::db::settings::set_sql_setting(key.to_string(), value);
}

pub fn sql(key: &'static str) -> Option<String> {
    vector_core::db::settings::get_sql_setting(key.to_string())
        .ok()
        .flatten()
}

pub fn synced_settings() -> synced_prefs::SyncedSettings {
    synced_prefs::load_settings()
}

/// One synced-settings edit, published behind the caller.
pub fn edit_synced(
    edit: impl FnOnce() -> Result<synced_prefs::SyncedSettings, String>,
) -> Result<synced_prefs::SyncedSettings, String> {
    let settings = edit()?;
    publish_projection(Pref::Settings);
    Ok(settings)
}

/// Auto-download (enabled, limit), migrating the pre-split single limit where 0 meant off.
pub fn auto_download() -> (bool, u64) {
    const DEFAULT: u64 = 52_428_800;
    const MIN: u64 = 1_048_576;
    let get = |k: &str| {
        vector_core::db::get_sql_setting(k.to_string())
            .ok()
            .flatten()
    };
    let limit = get("max_auto_download_bytes").and_then(|v| v.parse::<u64>().ok());
    match get("auto_download_enabled").as_deref() {
        Some("true") => (true, limit.filter(|l| *l > 0).unwrap_or(DEFAULT)),
        Some("false") => (false, limit.filter(|l| *l > 0).unwrap_or(DEFAULT)),
        _ => {
            let (on, limit) = match limit {
                Some(0) => (false, MIN),
                Some(l) => (true, l),
                None => (true, DEFAULT),
            };
            let _ =
                vector_core::db::set_sql_setting("auto_download_enabled".into(), on.to_string());
            let _ = vector_core::db::set_sql_setting(
                "max_auto_download_bytes".into(),
                limit.to_string(),
            );
            (on, limit)
        }
    }
}

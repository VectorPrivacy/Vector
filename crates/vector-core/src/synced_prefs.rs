//! Account preferences that follow you between your own devices: the block
//! list, the mute list, nicknames, and the general settings document.
//!
//! Each is a private, parameterized-replaceable kind 30078 with its own d tag,
//! NIP-44 self-encrypted, riding the SAME self-sync subscription as the
//! Community, Invite and Pinned lists — so each inherits boot sync, reconnect
//! re-sync and live cross-device edits with no new plumbing.
//!
//! **Vector's own lists, deliberately not NIP-51.** Social clients disagree on
//! what a mute is — several treat it as a soft block — so round-tripping
//! through the shared kind-10000 would blur the mute/block separation Vector
//! draws on purpose. Isolation costs interop and buys exactness.
//!
//! **Newest wins, whole list.** These are one person's settings edited from one
//! device at a time, so the replaceable event's own last-write-wins is the
//! merge. A device that was offline can therefore republish over a change it
//! never saw; the pre-publish fetch below shrinks that window, and these are
//! deliberate, infrequent actions rather than latency-sensitive ones.

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::stored_event::event_kind;

pub const BLOCKS_D_TAG: &str = "vector/blocks";
pub const MUTES_D_TAG: &str = "vector/mutes";
pub const NICKNAMES_D_TAG: &str = "vector/nicknames";
pub const NOTIFY_D_TAG: &str = "vector/notify";
pub const RAIL_D_TAG: &str = "vector/rail";
pub const BANNERS_D_TAG: &str = "vector/banners";
pub const SETTINGS_D_TAG: &str = "vector/settings";
pub const ARCHIVE_D_TAG: &str = "vector/archive";
pub const START_D_TAG: &str = "vector/start";
pub const PRESENCE_D_TAG: &str = "vector/presence";
pub const GIFS_D_TAG: &str = "vector/gifs";
pub const THEME_D_TAG: &str = "vector/theme";

const BLOCKS_LOCAL_KEY: &str = "synced_blocks_local";
const MUTES_LOCAL_KEY: &str = "synced_mutes_local";
const NICKNAMES_LOCAL_KEY: &str = "synced_nicknames_local";
const NOTIFY_LOCAL_KEY: &str = "synced_notify_local";
const RAIL_LOCAL_KEY: &str = "synced_rail_local";
const BANNERS_LOCAL_KEY: &str = "synced_banners_local";
const SETTINGS_LOCAL_KEY: &str = "synced_settings_local";
const ARCHIVE_LOCAL_KEY: &str = "synced_archive_local";
const START_LOCAL_KEY: &str = "synced_start_local";
const PRESENCE_LOCAL_KEY: &str = "synced_presence_local";
const GIFS_LOCAL_KEY: &str = "synced_gifs_local";
const THEME_LOCAL_KEY: &str = "synced_theme_local";
/// The newest `created_at` of an archive copy this device holds, adopted or published.
const ARCHIVE_SEEN_KEY: &str = "synced_archive_seen";
/// Persisted, so a change survives a quit until the relays have it.
const SETTINGS_INTENT_KEY: &str = "synced_settings_intent";
const SETTINGS_SEEN_KEY: &str = "synced_settings_seen";

/// Set when a list has local edits the relays have not seen, cleared once they
/// have. Persisted, so a quit during the rail's publish debounce is recoverable
/// at the next boot instead of being silently lost.
const RAIL_DIRTY_KEY: &str = "synced_rail_dirty";
const START_DIRTY_KEY: &str = "synced_start_dirty";
/// The newest `created_at` of a layout copy this device holds, adopted or published.
const RAIL_SEEN_KEY: &str = "synced_rail_seen";
const START_SEEN_KEY: &str = "synced_start_seen";

/// One NIP-44 event holds the whole list, and blocks and nicknames scale with contacts
/// rather than being capped like pins: the write path measures the list as it will be
/// encrypted and refuses an entry that would carry it past what a relay stores.
fn fits(json: &str) -> bool {
    crate::event_size::layer_fits(json.len())
}

const LIST_FULL: &str = "this list is full: it would no longer fit one event";

const FETCH_TIMEOUT_SECS: u64 = 10;

/// A set of ids (npubs for blocks, chat ids for mutes).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdList {
    #[serde(default = "one")]
    pub v: u32,
    #[serde(default)]
    pub ids: Vec<String>,
}

/// npub → nickname. A map rather than a list so a rename replaces rather than
/// duplicates, and so the wire form stays stable under reordering.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NicknameMap {
    #[serde(default = "one")]
    pub v: u32,
    #[serde(default)]
    pub names: BTreeMap<String, String>,
}

/// An entry is about 80 bytes. Padded, encrypted and base64'd, 500 of them keep the event under the
/// 64KB that strfry relays accept by default.
const ARCHIVE_MAX_ENTRIES: usize = 500;

/// chat id → the newest message time the archiving device had seen (unix ms). A chat counts
/// as archived only while nothing newer has been said in it, so a reply brings it back on
/// every device whether or not this list has caught up.
///
/// Entries stay raw JSON, and unknown keys ride along, so an entry in a shape a newer build
/// writes survives this one's republish instead of collapsing the whole map.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArchiveMap {
    #[serde(default = "one")]
    pub v: u32,
    #[serde(default)]
    pub chats: BTreeMap<String, serde_json::Value>,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

impl ArchiveMap {
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"v\":1,\"chats\":{}}".to_string())
    }
    pub fn at(&self, chat_id: &str) -> Option<u64> {
        self.chats.get(chat_id).and_then(serde_json::Value::as_u64)
    }
    /// The entries this build understands, for the page.
    pub fn times(&self) -> BTreeMap<String, u64> {
        self.chats.iter().filter_map(|(id, v)| v.as_u64().map(|at| (id.clone(), at))).collect()
    }
    pub fn set(&mut self, chat_id: &str, at: u64) -> Result<(), String> {
        if chat_id.trim().is_empty() {
            return Err("empty chat id".to_string());
        }
        if !self.chats.contains_key(chat_id) && self.chats.len() >= ARCHIVE_MAX_ENTRIES {
            return Err(format!("the archive is full ({ARCHIVE_MAX_ENTRIES} chats)"));
        }
        self.chats.insert(chat_id.to_string(), at.into());
        Ok(())
    }
    /// Drop `chat_id` if it was archived before `active_at`; a later archive stands.
    pub fn revoke(&mut self, chat_id: &str, active_at: u64) -> bool {
        match self.at(chat_id) {
            Some(at) if at < active_at => self.chats.remove(chat_id).is_some(),
            _ => false,
        }
    }
}

/// One scope's notification settings on the wire. Level is spelled out rather
/// than numbered so a future rung does not silently become an old one, and an
/// absent field means inherit, exactly as it does on disk.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotifyEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub mute_until: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suppress_everyone: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suppress_roles: Option<bool>,
}

fn is_zero(v: &i64) -> bool {
    *v == 0
}

/// scope id → settings, for communities, channels and DMs alike.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotifyMap {
    #[serde(default = "one")]
    pub v: u32,
    #[serde(default)]
    pub scopes: BTreeMap<String, NotifyEntry>,
}

impl NotifyMap {
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"v\":1,\"scopes\":{}}".to_string())
    }
    /// Refuses to grow past the ceiling rather than publishing a list no
    /// reader can open, the same rule the id lists follow.
    pub fn set(&mut self, scope_id: &str, entry: NotifyEntry) -> Result<(), String> {
        if scope_id.trim().is_empty() {
            return Err("empty scope id".to_string());
        }
        if entry == NotifyEntry::default() {
            self.scopes.remove(scope_id);
            return Ok(());
        }
        let prev = self.scopes.insert(scope_id.to_string(), entry);
        if !fits(&self.to_json()) {
            match prev {
                Some(p) => self.scopes.insert(scope_id.to_string(), p),
                None => self.scopes.remove(scope_id),
            };
            return Err(LIST_FULL.to_string());
        }
        Ok(())
    }
}

/// Account-wide switches that follow the user between devices.
///
/// Keys this build does not know are carried through untouched: the document is
/// newest-wins as a whole, so an older device that dropped them on republish
/// would erase settings a newer one added.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncedSettings {
    #[serde(default = "one")]
    pub v: u32,
    /// Reveals identifiers and other developer-facing detail across the app.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub advanced: bool,
    #[serde(default, skip_serializing_if = "StreamerSettings::is_default")]
    pub streamer: StreamerSettings,
    /// Embedded video players (click to play) are switched off. Stored as the opt-out so
    /// every default, an empty or unreadable document included, keeps them on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub players_off: bool,
    /// The account's devices that take pushes, and the day each last said so.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub phones: BTreeMap<String, u64>,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

impl SyncedSettings {
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"v\":1}".to_string())
    }
    /// What `get_synced_settings` and `synced_settings_updated` hand the page.
    pub fn view(&self) -> serde_json::Value {
        serde_json::json!({
            "advanced": self.advanced,
            "players": !self.players_off,
            "streamer": {
                "on": self.streamer.on,
                "seed": self.streamer.seed,
                "notif": self.streamer.notif,
                "hide_wallpapers": self.streamer.hide_wallpapers,
            },
        })
    }
}

/// The streaming overlay's levels, in the spelling the wire and the page share.
pub const STREAMER_NOTIF_LEVELS: [&str; 4] = ["none", "hide_content", "hide_sender", "hide_all"];

/// Streamer Mode: masks everyone who has not opted in, on every device of the account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreamerSettings {
    #[serde(default)]
    pub on: bool,
    /// 16 random bytes as lowercase hex, re-minted at each go-live so per-stream colours reshuffle.
    #[serde(default)]
    pub seed: String,
    /// What notifications additionally hide while live, one of [`STREAMER_NOTIF_LEVELS`].
    #[serde(default = "notif_none")]
    pub notif: String,
    /// Chats show a plain background while live: a DM's wallpaper can say who it is with.
    #[serde(default = "yes")]
    pub hide_wallpapers: bool,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

fn notif_none() -> String {
    "none".to_string()
}

fn yes() -> bool {
    true
}

impl Default for StreamerSettings {
    fn default() -> Self {
        Self { on: false, seed: String::new(), notif: notif_none(), hide_wallpapers: true, other: serde_json::Map::new() }
    }
}

impl StreamerSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn set_on(&mut self, on: bool) {
        if on && !self.on {
            self.seed = fresh_seed();
        }
        self.on = on;
    }

    pub fn set_notif(&mut self, level: &str) -> Result<(), String> {
        if !STREAMER_NOTIF_LEVELS.contains(&level) {
            return Err(format!("Unknown notification level: {level}"));
        }
        self.notif = level.to_string();
        Ok(())
    }
}

fn fresh_seed() -> String {
    use rand::RngCore;
    let mut b = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut b);
    crate::simd::hex::bytes_to_hex_string(&b)
}

/// How the app looks, as it travels between devices. `sync` is part of the document: while it is
/// on every device wears the rest of it, and while off each keeps its own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ThemePref {
    #[serde(default = "one")]
    pub v: u32,
    #[serde(default)]
    pub sync: bool,
    /// The custom theme's id; "vector" is the default look.
    #[serde(default)]
    pub theme: String,
    /// The default look's ground, light to black.
    #[serde(default)]
    pub variant: String,
    /// The dark ground worn when the device's theme is dark.
    #[serde(default)]
    pub dark: String,
    /// Follow the device's light or dark mode.
    #[serde(default)]
    pub device: bool,
    /// The composer's and focused fields' colour.
    #[serde(default)]
    pub composer: String,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

impl ThemePref {
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"v\":1}".to_string())
    }
}

pub fn load_theme() -> ThemePref {
    load_local_raw(Pref::Theme).map(|s| ThemePref::from_json(&s)).unwrap_or_default()
}

/// Settings changes the relays have not confirmed, re-applied over any copy adopted before they
/// do. Only the fields the user touched, so the rest of a sibling's newer copy stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct SettingsIntent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    advanced: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    on: Option<bool>,
    /// The seed this device minted going live, so adoption keeps the colours already on screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    notif: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hide_wallpapers: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    players_off: Option<bool>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    phones: BTreeMap<String, Option<u64>>,
}

impl SettingsIntent {
    fn apply(&self, s: &mut SyncedSettings) {
        if let Some(advanced) = self.advanced {
            s.advanced = advanced;
        }
        if let Some(off) = self.players_off {
            s.players_off = off;
        }
        put_phones(s, &self.phones);
        let st = &mut s.streamer;
        if let Some(on) = self.on {
            match self.seed.as_ref().filter(|seed| !seed.is_empty()) {
                Some(seed) if on => st.seed = seed.clone(),
                _ if on && !st.on => st.seed = fresh_seed(),
                _ => {}
            }
            st.on = on;
        }
        if let Some(level) = self.notif.as_deref() {
            if STREAMER_NOTIF_LEVELS.contains(&level) {
                st.notif = level.to_string();
            }
        }
        if let Some(hide) = self.hide_wallpapers {
            st.hide_wallpapers = hide;
        }
    }
}

fn one() -> u32 {
    1
}

impl IdList {
    /// Tolerant parse: a malformed payload degrades to empty rather than
    /// erroring, so one bad event can never wedge a sync.
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"v\":1,\"ids\":[]}".to_string())
    }
    pub fn contains(&self, id: &str) -> bool {
        self.ids.iter().any(|i| i == id)
    }
    pub fn add(&mut self, id: &str) -> Result<(), String> {
        if id.trim().is_empty() {
            return Err("empty id".to_string());
        }
        if self.contains(id) {
            return Ok(());
        }
        self.ids.push(id.to_string());
        if !fits(&self.to_json()) {
            self.ids.pop();
            return Err(LIST_FULL.to_string());
        }
        Ok(())
    }
    pub fn remove(&mut self, id: &str) {
        self.ids.retain(|i| i != id);
    }
}

impl NicknameMap {
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"v\":1,\"names\":{}}".to_string())
    }
    /// An empty nickname CLEARS the entry — that is how the UI expresses
    /// "remove this nickname", and keeping a blank would republish it forever.
    pub fn set(&mut self, npub: &str, name: &str) -> Result<(), String> {
        if npub.trim().is_empty() {
            return Err("empty npub".to_string());
        }
        if name.trim().is_empty() {
            self.names.remove(npub);
            return Ok(());
        }
        let prev = self.names.insert(npub.to_string(), name.to_string());
        if !fits(&self.to_json()) {
            match prev {
                Some(p) => self.names.insert(npub.to_string(), p),
                None => self.names.remove(npub),
            };
            return Err(LIST_FULL.to_string());
        }
        Ok(())
    }
}

/// Which list a call refers to. Keeps one set of network/storage plumbing for
/// all three rather than three near-identical copies that can drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pref {
    Blocks,
    Mutes,
    Nicknames,
    Notify,
    Rail,
    /// Communities whose banner the user hid.
    Banners,
    /// The general settings document.
    Settings,
    /// Chats tidied out of the list until someone speaks in them again.
    Archive,
    /// The widescreen Main Menu's pins and folders.
    Start,
    /// Who sees this account's live presence, and the root its keys derive from.
    Presence,
    /// Every chat's read marker ([`crate::read_sync`]).
    Read,
    /// The read markers `Read` lacks.
    ReadRecent,
    /// Favourite GIFs, merged as a last-writer-wins set ([`crate::gif_favs`]).
    Gifs,
    /// The look of the app, and whether every device wears it.
    Theme,
}

/// Every list, in the order hydration walks them. `Notify` comes after `Mutes`
/// so a device holding both applies the richer one last and wins the overlap.
pub const ALL_PREFS: [Pref; 14] = [
    Pref::Blocks,
    Pref::Mutes,
    Pref::Nicknames,
    Pref::Notify,
    Pref::Rail,
    Pref::Start,
    Pref::Banners,
    Pref::Settings,
    Pref::Archive,
    Pref::Presence,
    Pref::Read,
    Pref::ReadRecent,
    Pref::Gifs,
    Pref::Theme,
];

/// Every self-synced list's d tag, for the live subscriptions: built from [`ALL_PREFS`],
/// so a new list can't be read at boot and then never heard from again.
pub fn live_d_tags() -> Vec<String> {
    std::iter::once(crate::pinned_chats::PINNED_D_TAG)
        .chain(ALL_PREFS.iter().map(|p| p.d_tag()))
        .map(str::to_string)
        .collect()
}

impl Pref {
    pub fn d_tag(self) -> &'static str {
        match self {
            Pref::Blocks => BLOCKS_D_TAG,
            Pref::Mutes => MUTES_D_TAG,
            Pref::Nicknames => NICKNAMES_D_TAG,
            Pref::Notify => NOTIFY_D_TAG,
            Pref::Rail => RAIL_D_TAG,
            Pref::Banners => BANNERS_D_TAG,
            Pref::Settings => SETTINGS_D_TAG,
            Pref::Archive => ARCHIVE_D_TAG,
            Pref::Start => START_D_TAG,
            Pref::Presence => PRESENCE_D_TAG,
            Pref::Read => crate::read_sync::READ_D_TAG,
            Pref::ReadRecent => crate::read_sync::READ_RECENT_D_TAG,
            Pref::Gifs => GIFS_D_TAG,
            Pref::Theme => THEME_D_TAG,
        }
    }
    fn local_key(self) -> &'static str {
        match self {
            Pref::Blocks => BLOCKS_LOCAL_KEY,
            Pref::Mutes => MUTES_LOCAL_KEY,
            Pref::Nicknames => NICKNAMES_LOCAL_KEY,
            Pref::Notify => NOTIFY_LOCAL_KEY,
            Pref::Rail => RAIL_LOCAL_KEY,
            Pref::Banners => BANNERS_LOCAL_KEY,
            Pref::Settings => SETTINGS_LOCAL_KEY,
            Pref::Archive => ARCHIVE_LOCAL_KEY,
            Pref::Start => START_LOCAL_KEY,
            Pref::Presence => PRESENCE_LOCAL_KEY,
            Pref::Read => "synced_read_local",
            Pref::ReadRecent => "synced_read_recent_local",
            Pref::Gifs => GIFS_LOCAL_KEY,
            Pref::Theme => THEME_LOCAL_KEY,
        }
    }
    /// The d-tag → list routing used by the self-sync handler.
    pub fn from_d_tag(d: &str) -> Option<Self> {
        match d {
            BLOCKS_D_TAG => Some(Pref::Blocks),
            MUTES_D_TAG => Some(Pref::Mutes),
            NICKNAMES_D_TAG => Some(Pref::Nicknames),
            NOTIFY_D_TAG => Some(Pref::Notify),
            RAIL_D_TAG => Some(Pref::Rail),
            BANNERS_D_TAG => Some(Pref::Banners),
            SETTINGS_D_TAG => Some(Pref::Settings),
            ARCHIVE_D_TAG => Some(Pref::Archive),
            START_D_TAG => Some(Pref::Start),
            PRESENCE_D_TAG => Some(Pref::Presence),
            crate::read_sync::READ_D_TAG => Some(Pref::Read),
            crate::read_sync::READ_RECENT_D_TAG => Some(Pref::ReadRecent),
            GIFS_D_TAG => Some(Pref::Gifs),
            THEME_D_TAG => Some(Pref::Theme),
            _ => None,
        }
    }
}

/// Lists this account has reconciled with the relays this session, keyed by
/// d-tag. Per-account by construction: it lives on the Session, so a swap drops
/// it and the next account re-hydrates rather than inheriting this one's.
struct Hydrated;

fn hydrated_set() -> std::sync::Arc<std::sync::Mutex<std::collections::HashSet<&'static str>>> {
    crate::db::current_session().scoped::<Hydrated, _>()
}

/// Has `pref` been reconciled with the relays yet this session?
///
/// **The publish gate.** These lists are whole-list newest-wins projections of
/// local state, so publishing one before the relay copy has been applied would
/// overwrite another device's prefs with this device's emptier view — a fresh
/// login that mutes one chat before the subscription replay lands would erase
/// every block, mute and nickname set elsewhere. Reconcile, THEN publish.
pub fn is_hydrated(pref: Pref) -> bool {
    hydrated_set().lock().map(|h| h.contains(pref.d_tag())).unwrap_or(false)
}

/// Mark `pref` reconciled. Called when a copy is applied AND when the relays
/// confirm none exists — "there is nothing to preserve" is just as reconciled
/// as having read it, and without that a first-ever account could never publish.
pub fn mark_hydrated(pref: Pref) {
    if let Ok(mut h) = hydrated_set().lock() {
        h.insert(pref.d_tag());
    }
}

/// Pull every list once at login and apply it, so this device is reconciled
/// before the user can touch anything. The live subscription also delivers
/// these, but it races the user; this does not.
///
/// A list whose fetch FAILS stays un-hydrated, so it stays unpublishable — far
/// better to leave prefs un-synced for a session than to overwrite prefs we
/// could not read.
pub async fn hydrate_all(client: &Client) -> Vec<(Pref, String)> {
    let Some(my_pk) = crate::state::my_public_key() else { return Vec::new() };
    let mut applied = Vec::new();
    for pref in ALL_PREFS {
        let fetched = match fetch_raw(client, my_pk, pref).await {
            Ok(fetched) => fetched,
            // An edit made here is newer than any copy this device read, so it goes out regardless.
            Err(_) if pref != Pref::Settings && is_unsent(pref) => {
                mark_hydrated(pref);
                if pref.is_layout() {
                    schedule_layout_publish(pref);
                }
                continue;
            }
            Err(e) => {
                crate::log_warn!("[SyncedPrefs] reading {} failed, left unpublishable: {e}", pref.d_tag());
                continue;
            }
        };
        if pref == Pref::Settings {
            match adopt_settings(fetched.as_ref()) {
                Ok(adopted) => {
                    // A stale copy means the relays lack this device's newer one.
                    if adopted.publish || adopted.stale {
                        publish_settings_soon();
                    }
                    applied.extend(adopted.json.map(|json| (pref, json)));
                }
                Err(e) => crate::log_warn!("[SyncedPrefs] adopting {} failed: {e}", pref.d_tag()),
            }
            continue;
        }
        match fetched.map(|copy| adopt(pref, &copy.json, copy.created_at).map(|took| (copy, took))) {
            Some(Ok((copy, true))) => {
                mark_hydrated(pref);
                applied.push((pref, copy.json));
            }
            // Nothing stored, or no newer than what this device holds: ours stands, and goes out
            // if the relays never got it. Projections are rebuilt by the caller (`unsent_projections`).
            None | Some(Ok((_, false))) => {
                mark_hydrated(pref);
                if pref.is_layout() && is_unsent(pref) {
                    schedule_layout_publish(pref);
                }
            }
            Some(Err(e)) => crate::log_warn!("[SyncedPrefs] adopting {} failed: {e}", pref.d_tag()),
        }
    }
    // Reads made while offline, or a copy the relays lost.
    crate::read_sync::seed_once();
    crate::read_sync::schedule_flush();
    applied
}

/// Reconcile one list on its own, for clients that never run [`hydrate_all`] (bots). `None`
/// when nothing new was applied.
pub async fn hydrate_one(client: &Client, pref: Pref) -> Option<String> {
    if pref == Pref::Settings || is_hydrated(pref) {
        return None;
    }
    let my_pk = crate::state::my_public_key()?;
    match fetch_raw(client, my_pk, pref).await {
        Ok(Some(copy)) => match adopt(pref, &copy.json, copy.created_at) {
            Ok(took) => {
                mark_hydrated(pref);
                took.then_some(copy.json)
            }
            Err(e) => {
                crate::log_warn!("[SyncedPrefs] adopting {} failed: {e}", pref.d_tag());
                None
            }
        },
        Ok(None) => {
            mark_hydrated(pref);
            None
        }
        Err(e) => {
            crate::log_warn!("[SyncedPrefs] reading {} failed, left unpublishable: {e}", pref.d_tag());
            None
        }
    }
}

/// Lists past hydration that hold an edit the relays may lack: the caller rebuilds and publishes
/// each, since blocks, mutes, nicknames and notify levels are projections of state it owns.
pub fn unsent_projections() -> Vec<Pref> {
    ALL_PREFS
        .into_iter()
        .filter(|&p| p != Pref::Settings && !p.is_layout() && !p.is_read() && is_hydrated(p) && is_unsent(p))
        .collect()
}

/// The mirrors that name people, or the chats with them, and the presence root, which is a
/// secret: sealed at rest.
pub(crate) const SEALED_KEYS: &[&str] = &[
    BLOCKS_LOCAL_KEY, MUTES_LOCAL_KEY, NICKNAMES_LOCAL_KEY, NOTIFY_LOCAL_KEY, ARCHIVE_LOCAL_KEY,
    START_LOCAL_KEY, PRESENCE_LOCAL_KEY, "synced_read_local", "synced_read_recent_local",
];

/// Raw JSON of a list's local mirror. Callers parse into whichever shape the
/// list uses; the storage layer stays shape-agnostic.
pub fn load_local_raw(pref: Pref) -> Option<String> {
    let raw = crate::db::settings::get_sql_setting(pref.local_key().to_string()).ok().flatten()?;
    Some(if SEALED_KEYS.contains(&pref.local_key()) { crate::crypto::maybe_decrypt_text(&raw) } else { raw })
}

pub fn save_local_raw(pref: Pref, json: &str) -> Result<(), String> {
    // Held across the seal and the write, so a key change can't land between them.
    let _seal = crate::crypto::gate::sealing();
    let stored = if SEALED_KEYS.contains(&pref.local_key()) {
        crate::crypto::maybe_encrypt_text(json)?
    } else {
        json.to_string()
    };
    crate::db::settings::set_sql_setting(pref.local_key().to_string(), stored)?;
    if pref == Pref::Presence {
        crate::presence::config_changed();
    }
    Ok(())
}

pub fn load_blocks() -> IdList {
    load_local_raw(Pref::Blocks).map(|s| IdList::from_json(&s)).unwrap_or_default()
}
pub fn load_mutes() -> IdList {
    load_local_raw(Pref::Mutes).map(|s| IdList::from_json(&s)).unwrap_or_default()
}
pub fn load_nicknames() -> NicknameMap {
    load_local_raw(Pref::Nicknames).map(|s| NicknameMap::from_json(&s)).unwrap_or_default()
}
pub fn load_notify() -> NotifyMap {
    load_local_raw(Pref::Notify).map(|s| NotifyMap::from_json(&s)).unwrap_or_default()
}
pub fn load_hidden_banners() -> IdList {
    load_local_raw(Pref::Banners).map(|s| IdList::from_json(&s)).unwrap_or_default()
}

/// Hide or show a community's banner, committed locally. The caller publishes.
///
/// Refused until the relay copy has been read, or a fresh login would publish
/// its empty list over the banners hidden on another device.
pub fn set_banner_hidden(community_id: &str, hidden: bool) -> Result<IdList, String> {
    if !is_hydrated(Pref::Banners) {
        return Err("Still syncing your settings, try again in a moment".to_string());
    }
    let lock = prefs_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut list = load_hidden_banners();
    if hidden {
        list.add(community_id)?;
    } else {
        list.remove(community_id);
    }
    save_local_raw(Pref::Banners, &list.to_json())?;
    stamp_edit(Pref::Banners);
    Ok(list)
}

pub fn load_archive() -> ArchiveMap {
    load_local_raw(Pref::Archive).map(|s| ArchiveMap::from_json(&s)).unwrap_or_default()
}

/// Archive a chat as of `at` (`Some`) or bring it back (`None`), committed locally. The caller
/// publishes. Refused until the relay copy has been read, for the same reason as the banners.
pub fn set_archived(chat_id: &str, at: Option<u64>) -> Result<ArchiveMap, String> {
    if !is_hydrated(Pref::Archive) {
        return Err("Still syncing your settings, try again in a moment".to_string());
    }
    let lock = prefs_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut map = load_archive();
    match at {
        Some(at) => map.set(chat_id, at)?,
        None => {
            map.chats.remove(chat_id);
        }
    }
    save_local_raw(Pref::Archive, &map.to_json())?;
    stamp_edit(Pref::Archive);
    Ok(map)
}

/// Forget an archive that activity at `active_at` has outlived, on this device only. An outlived
/// entry is harmless (every reader looks past it) and leaves the relays with the next archive
/// change; publishing it from every device the message reaches would race them against each other.
/// The bool says whether anything changed.
pub fn revoke_archive(chat_id: &str, active_at: u64) -> Result<(ArchiveMap, bool), String> {
    let lock = prefs_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut map = load_archive();
    if !map.revoke(chat_id, active_at) {
        return Ok((map, false));
    }
    save_local_raw(Pref::Archive, &map.to_json())?;
    Ok((map, true))
}

pub fn load_settings() -> SyncedSettings {
    load_local_raw(Pref::Settings).map(|s| SyncedSettings::from_json(&s)).unwrap_or_default()
}

/// Serialises every read-modify-write of the settings document, including adopting
/// a relay copy, so a change cannot land between a copy being read and being saved.
struct SettingsLock;

fn settings_lock() -> std::sync::Arc<std::sync::Mutex<()>> {
    crate::db::current_session().scoped::<SettingsLock, _>()
}

/// Turn Advanced Mode on or off, committed locally. The caller publishes.
///
/// Refused until the relay copy has been read, for the same reason as the banners.
pub fn set_advanced(on: bool) -> Result<SyncedSettings, String> {
    change_settings(|s, intent| {
        if !is_hydrated(Pref::Settings) {
            return Err("Still syncing your settings, try again in a moment".to_string());
        }
        s.advanced = on;
        intent.advanced = Some(on);
        Ok(())
    })
}

/// Go live or stop, in effect at once. The caller publishes.
///
/// Never refused for want of hydration: the change is held as an intent and
/// re-applied over the relay copy when it lands, then published.
pub fn set_streamer_on(on: bool) -> Result<SyncedSettings, String> {
    change_settings(|s, intent| {
        s.streamer.set_on(on);
        intent.on = Some(on);
        intent.seed = on.then(|| s.streamer.seed.clone());
        Ok(())
    })
}

/// Choose what notifications additionally hide while live. Held like [`set_streamer_on`].
pub fn set_streamer_notif(level: &str) -> Result<SyncedSettings, String> {
    change_settings(|s, intent| {
        s.streamer.set_notif(level)?;
        intent.notif = Some(s.streamer.notif.clone());
        Ok(())
    })
}

/// Choose whether chat wallpapers stay plain while live. Held like [`set_streamer_on`].
pub fn set_streamer_wallpapers(hide: bool) -> Result<SyncedSettings, String> {
    change_settings(|s, intent| {
        s.streamer.hide_wallpapers = hide;
        intent.hide_wallpapers = Some(hide);
        Ok(())
    })
}

/// Allow or refuse embedded video players. Held like [`set_streamer_on`]: switching them
/// off is a privacy choice, so it must not wait for the relay copy.
pub fn set_players(on: bool) -> Result<SyncedSettings, String> {
    change_settings(|s, intent| {
        s.players_off = !on;
        intent.players_off = Some(!on);
        Ok(())
    })
}

fn put_phones(s: &mut SyncedSettings, phones: &BTreeMap<String, Option<u64>>) {
    for (id, day) in phones {
        match day {
            Some(d) => drop(s.phones.insert(id.clone(), *d)),
            None => drop(s.phones.remove(id)),
        }
    }
}

/// Note which of the account's devices take pushes (`None` forgets one), and publish it. Held
/// like [`set_streamer_on`].
pub fn set_phones(phones: Vec<(String, Option<u64>)>) -> Result<(), String> {
    change_settings(|s, intent| {
        let phones: BTreeMap<String, Option<u64>> = phones.into_iter().collect();
        put_phones(s, &phones);
        intent.phones.extend(phones);
        Ok(())
    })?;
    if is_hydrated(Pref::Settings) {
        publish_settings_soon();
    }
    Ok(())
}

/// Commit a change locally and hold it as an intent until the relays confirm it, so no copy
/// adopted meanwhile (an older one, or one adopted after a failed publish) can undo it.
fn change_settings(
    change: impl FnOnce(&mut SyncedSettings, &mut SettingsIntent) -> Result<(), String>,
) -> Result<SyncedSettings, String> {
    let lock = settings_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut intent = load_intent().unwrap_or_default();
    let mut settings = load_settings();
    change(&mut settings, &mut intent)?;
    save_local_raw(Pref::Settings, &settings.to_json())?;
    save_intent(&intent)?;
    Ok(settings)
}

fn load_intent() -> Option<SettingsIntent> {
    crate::db::settings::get_sql_setting(SETTINGS_INTENT_KEY.to_string())
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str(&s).ok())
}

fn save_intent(intent: &SettingsIntent) -> Result<(), String> {
    let json = serde_json::to_string(intent).map_err(|e| e.to_string())?;
    crate::db::settings::set_sql_setting(SETTINGS_INTENT_KEY.to_string(), json)
}

fn clear_intent() {
    let _ = crate::db::settings::remove_setting(SETTINGS_INTENT_KEY);
}

/// `created_at` of the newest settings copy this device adopted or saw published. Anything
/// older is a copy it already superseded, however late a relay delivers it.
fn settings_seen() -> u64 {
    crate::db::settings::get_sql_setting(SETTINGS_SEEN_KEY.to_string())
        .ok()
        .flatten()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn set_settings_seen(at: u64) -> Result<(), String> {
    crate::db::settings::set_sql_setting(SETTINGS_SEEN_KEY.to_string(), at.to_string())
}

/// The last `created_at` this session signed settings with, so each publish lands strictly after
/// the one before it even while that one is still in flight.
struct SettingsSigned;

fn settings_signed() -> std::sync::Arc<std::sync::atomic::AtomicU64> {
    crate::db::current_session().scoped::<SettingsSigned, _>()
}

/// A list as one relay copy carries it: the plaintext and when it was signed.
#[derive(Debug, Clone, PartialEq)]
pub struct RelayCopy {
    pub json: String,
    pub created_at: u64,
}

/// The outcome of taking a relay copy of the settings document.
#[derive(Debug, Clone, PartialEq)]
pub struct AdoptedSettings {
    /// The document now held, when the copy changed it.
    pub json: Option<String>,
    /// This device holds a change the relays have not seen.
    pub publish: bool,
    /// The copy is older than one this device already adopted or published, so it was ignored.
    pub stale: bool,
}

/// Take a relay copy of the settings (`None` = the relays hold none) and mark them reconciled.
///
/// A copy older than the newest this device adopted or published is ignored, so a lagging relay
/// or a late echo never rolls the document back. A held change is re-applied over a newer copy.
pub fn adopt_settings(relay: Option<&RelayCopy>) -> Result<AdoptedSettings, String> {
    let lock = settings_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let intent = load_intent();
    let adopted = match relay {
        Some(copy) if copy.created_at < settings_seen() => {
            AdoptedSettings { json: None, publish: false, stale: true }
        }
        Some(copy) => {
            let theirs = SyncedSettings::from_json(&copy.json);
            let mut merged = theirs.clone();
            if let Some(intent) = &intent {
                intent.apply(&mut merged);
            }
            set_settings_seen(copy.created_at)?;
            if merged == theirs {
                // The relays already say what we meant: usually our own publish echoing back.
                if intent.is_some() {
                    clear_intent();
                }
                save_local_raw(Pref::Settings, &copy.json)?;
                AdoptedSettings { json: Some(copy.json.clone()), publish: false, stale: false }
            } else {
                let merged = merged.to_json();
                save_local_raw(Pref::Settings, &merged)?;
                AdoptedSettings { json: Some(merged), publish: true, stale: false }
            }
        }
        // Relays that lost a copy this device once had get it back.
        None => AdoptedSettings { json: None, publish: intent.is_some() || settings_seen() > 0, stale: false },
    };
    mark_hydrated(Pref::Settings);
    Ok(adopted)
}

fn publish_settings_soon() {
    crate::db::spawn_bound(async {
        let Some(client) = crate::state::nostr_client() else { return };
        if let Err(e) = crate::signer::unprompted(publish_settings(&client, false)).await {
            crate::log_warn!("[SyncedPrefs] publishing {} failed: {e}", Pref::Settings.d_tag());
        }
    });
}

/// Publish the local settings, signed after every copy this device has adopted or signed so the
/// relays keep it over them.
///
/// With `refresh`, a newer relay copy is folded in first, so a device that missed a sibling's
/// change never publishes its stale document over it. That copy is returned for the caller to show.
pub async fn publish_settings(client: &Client, refresh: bool) -> Result<Option<String>, String> {
    let my_pk = crate::state::my_public_key().ok_or_else(|| "Not logged in".to_string())?;
    let mut shown = None;
    if refresh {
        if let Ok(Some(copy)) = fetch_raw(client, my_pk, Pref::Settings).await {
            if copy.created_at > settings_seen() {
                let adopted = adopt_settings(Some(&copy))?;
                shown = adopted.json;
                if !adopted.publish {
                    return Ok(shown);
                }
            }
        }
    }
    let (json, at) = claim_publish(crate::clock::timestamp().as_secs());
    send_list(client, my_pk, Pref::Settings, &json, Some(at)).await?;
    settings_published(&json, at);
    Ok(shown)
}

/// The document to publish and the `created_at` to sign it with, taken together so a later
/// claim always carries the later document.
fn claim_publish(now: u64) -> (String, u64) {
    let lock = settings_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let signed = settings_signed();
    // Two publishes in one second would tie, and relays keep the lower id, not the later one.
    let at = now
        .max(settings_seen() + 1)
        .max(signed.load(std::sync::atomic::Ordering::SeqCst) + 1);
    signed.store(at, std::sync::atomic::Ordering::SeqCst);
    (load_settings().to_json(), at)
}

/// The relays now hold `json`, signed at `at`: older copies are superseded, and a held intent is
/// done once nothing has changed since.
fn settings_published(json: &str, at: u64) {
    let lock = settings_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    if at > settings_seen() {
        let _ = set_settings_seen(at);
    }
    if load_intent().is_some() && SyncedSettings::from_json(json) == load_settings() {
        clear_intent();
    }
}

pub fn load_rail() -> crate::rail_layout::RailLayout {
    load_layout(Pref::Rail)
}

/// The Main Menu's pins, in the rail's shape: keys are pin keys (`crate::start_menu`).
pub fn load_start() -> crate::rail_layout::RailLayout {
    load_layout(Pref::Start)
}

fn load_layout(pref: Pref) -> crate::rail_layout::RailLayout {
    let mut layout = load_local_raw(pref)
        .map(|s| crate::rail_layout::RailLayout::from_json(&s))
        .unwrap_or_default();
    // A copy from a buggy or hostile writer can repeat a key; the menu keys its tiles by them.
    if layout.is_editable() {
        layout.normalize();
    }
    layout
}

struct LayoutEditLock;

/// Load, change and commit one layout, one edit at a time: commands run on several
/// threads, and two read-modify-writes interleaved would drop one of them. Returns the
/// layout and whether anything moved (nothing is written when nothing did).
pub fn edit_layout(
    pref: Pref,
    f: impl FnOnce(&mut crate::rail_layout::RailLayout) -> Result<(), String>,
) -> Result<(crate::rail_layout::RailLayout, bool), String> {
    if !pref.is_layout() {
        return Err(format!("{} is not a layout", pref.d_tag()));
    }
    let lock: std::sync::Arc<std::sync::Mutex<()>> = crate::db::current_session().scoped::<LayoutEditLock, _>();
    let _turn = lock.lock().unwrap_or_else(|e| e.into_inner());
    let before = load_layout(pref);
    let mut layout = before.clone();
    f(&mut layout)?;
    let changed = layout != before;
    if changed {
        save_layout_debounced(pref, &layout)?;
    }
    Ok((layout, changed))
}

async fn decrypt_event(my_pk: &PublicKey, event: &Event) -> Option<String> {
    if event.content.is_empty() {
        return None;
    }
    let signer = crate::signer::active_signer().ok()?;
    match signer.nip44_decrypt_async(my_pk, &event.content).await {
        Ok(plaintext) => Some(plaintext),
        Err(e) => {
            crate::log_warn!("[SyncedPrefs] decrypt {} failed: {}", event.kind.as_u16(), e);
            None
        }
    }
}

/// Fetch a list's newest relay copy, `Ok(None)` when the relays hold none.
///
/// `Err` when no relay answered or the copy can't be opened: neither says what the relays hold,
/// and treating it as "none" would let this device publish its emptier view over the real one.
pub async fn fetch_raw(client: &Client, my_pk: PublicKey, pref: Pref) -> Result<Option<RelayCopy>, String> {
    let filter = Filter::new()
        .author(my_pk)
        .kind(Kind::Custom(event_kind::APPLICATION_SPECIFIC))
        .identifier(pref.d_tag())
        .limit(1);
    let timeout = crate::relay_request_timeout(std::time::Duration::from_secs(FETCH_TIMEOUT_SECS));
    let events = crate::fetch_answered(client, filter, timeout).await?;
    let Some(event) = crate::newest_replaceable(events) else { return Ok(None) };
    let json = decrypt_event(&my_pk, &event)
        .await
        .ok_or_else(|| format!("couldn't open {}", pref.d_tag()))?;
    Ok(Some(RelayCopy { json, created_at: event.created_at.as_secs() }))
}

/// Persist locally, then publish self-encrypted. Settings always go out from the local copy,
/// through [`publish_settings`], which keeps their signing order.
pub async fn publish_raw(client: &Client, pref: Pref, json: &str) -> Result<(), String> {
    if pref == Pref::Settings {
        return publish_settings(client, false).await.map(|_| ());
    }
    // The archive goes out as the mirror holds it: its entries are edited there, under the lock.
    publish_local(client, pref, (pref != Pref::Archive).then_some(json)).await
}

async fn send_list(
    client: &Client, my_pk: PublicKey, pref: Pref, json: &str, created_at: Option<u64>,
) -> Result<(), String> {
    let signer = crate::signer::active_signer().map_err(|e| format!("Signer unavailable: {e}"))?;
    let content = signer
        .nip44_encrypt_async(&my_pk, json)
        .await
        .map_err(|e| format!("nip44 encrypt {}: {e}", pref.d_tag()))?;
    let mut builder = EventBuilder::new(Kind::Custom(event_kind::APPLICATION_SPECIFIC), content)
        .tag(Tag::identifier(pref.d_tag()));
    if let Some(at) = created_at {
        builder = builder.custom_created_at(Timestamp::from_secs(at));
    }
    crate::sign_and_send(client, builder)
        .await
        .map_err(|e| format!("publish {}: {e}", pref.d_tag()))?;
    Ok(())
}

/// Consume a sibling device's update. Never answers an echo with a publish — the
/// relay echoes our own publishes back on this same subscription, and that loops
/// forever. The one republish is a held settings intent the copy lacks, which an
/// echo of our own latest publish already carries. `None` for a settings copy older
/// than this device's, which changes nothing.
pub async fn ingest_remote(my_pk: &PublicKey, event: &Event) -> Option<(Pref, String)> {
    let d = event.tags.identifier().unwrap_or_default().to_string();
    let pref = Pref::from_d_tag(&d)?;
    let json = decrypt_event(my_pk, event).await?;
    if pref == Pref::Settings {
        let copy = RelayCopy { json, created_at: event.created_at.as_secs() };
        let adopted = match adopt_settings(Some(&copy)) {
            Ok(adopted) => adopted,
            Err(e) => {
                crate::log_warn!("[SyncedPrefs] adopting {} failed: {e}", pref.d_tag());
                return None;
            }
        };
        if adopted.publish {
            publish_settings_soon();
        }
        return adopted.json.map(|json| (pref, json));
    }
    match adopt(pref, &json, event.created_at.as_secs()) {
        Ok(true) => {
            mark_hydrated(pref);
            Some((pref, json))
        }
        Ok(false) => None,
        Err(e) => {
            crate::log_warn!("[SyncedPrefs] persisting {} failed: {e}", pref.d_tag());
            None
        }
    }
}

// ============================================================================
// The rail's debounced publish
// ============================================================================

/// How long the rail must sit still before its arrangement goes out.
///
/// Rearranging is burst activity: a minute of dragging communities in and out
/// of folders is ONE document at the end of it, not forty along the way. The
/// local mirror already holds every intermediate state, so nothing is at risk
/// while the timer runs.
const RAIL_PUBLISH_IDLE: std::time::Duration = std::time::Duration::from_millis(2500);

/// Bumped by every edit of a layout. A sleeping publish that wakes to find a newer
/// generation was superseded mid-drag and simply stops, which is what collapses
/// a burst into one write.
struct RailPublishGen;
struct StartPublishGen;
struct PresencePublishGen;
struct GifsPublishGen;
struct ThemePublishGen;

fn layout_gen(pref: Pref) -> std::sync::Arc<std::sync::atomic::AtomicU64> {
    match pref {
        Pref::Start => crate::db::current_session().scoped::<StartPublishGen, _>(),
        Pref::Presence => crate::db::current_session().scoped::<PresencePublishGen, _>(),
        Pref::Gifs => crate::db::current_session().scoped::<GifsPublishGen, _>(),
        Pref::Theme => crate::db::current_session().scoped::<ThemePublishGen, _>(),
        _ => crate::db::current_session().scoped::<RailPublishGen, _>(),
    }
}

impl Pref {
    /// A read-marker document: merged, never replaced, and published by [`crate::read_sync`].
    pub fn is_read(self) -> bool {
        matches!(self, Pref::Read | Pref::ReadRecent)
    }

    /// An arrangement the user drags about: saved at once, published once the dragging stops.
    fn is_layout(self) -> bool {
        matches!(self, Pref::Rail | Pref::Start | Pref::Presence | Pref::Gifs | Pref::Theme)
    }
}

/// Whether a layout holds edits the relays have not seen.
pub fn layout_is_dirty(pref: Pref) -> bool {
    pref.is_layout() && is_unsent(pref)
}

/// Commit an arrangement: on disk now, on the relays once the dragging stops.
///
/// The local mirror is the truth the rail and the Main Menu paint from, so the UI
/// never waits on a relay to show a drag landing.
pub fn save_layout_debounced(pref: Pref, layout: &crate::rail_layout::RailLayout) -> Result<(), String> {
    if !pref.is_layout() {
        return Err(format!("{} is not a layout", pref.d_tag()));
    }
    {
        let lock = prefs_lock();
        let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
        save_local_raw(pref, &layout.to_json())?;
        stamp_edit(pref);
    }
    schedule_layout_publish(pref);
    Ok(())
}

/// Commit the presence document: on disk now, on the relays shortly after.
pub fn save_presence_debounced(json: &str) -> Result<(), String> {
    {
        let lock = prefs_lock();
        let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
        save_local_raw(Pref::Presence, json)?;
        stamp_edit(Pref::Presence);
    }
    schedule_layout_publish(Pref::Presence);
    Ok(())
}

/// Commit the theme document: on disk now, on the relays once the choosing stops.
pub fn save_theme(theme: &ThemePref) -> Result<(), String> {
    {
        let lock = prefs_lock();
        let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
        save_local_raw(Pref::Theme, &theme.to_json())?;
        stamp_edit(Pref::Theme);
    }
    schedule_layout_publish(Pref::Theme);
    Ok(())
}

fn schedule_layout_publish(pref: Pref) {
    let generation = layout_gen(pref).fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    // Off a runtime (an app's UI thread) a spawn panics: the edit is saved and stays dirty, so
    // the next edit or the next boot publishes it.
    if !crate::rt::can_spawn() {
        return;
    }
    crate::db::spawn_bound(async move {
        crate::rt::time::sleep(RAIL_PUBLISH_IDLE).await;
        if layout_gen(pref).load(std::sync::atomic::Ordering::Relaxed) != generation {
            return;
        }
        flush_layout(pref).await;
    });
}

/// Publish the arrangement if it has unsent edits.
///
/// A failure leaves the dirty flag set rather than retrying in a loop: the next
/// edit reschedules, and failing that the next boot does, because the flag is
/// persisted. That is also what covers a quit inside the debounce window — the
/// publish never ran, and the arrangement is not lost.
pub async fn flush_rail() {
    flush_layout(Pref::Rail).await
}

/// Held while a layout goes out: a second flush waits, then finds nothing left to send.
struct LayoutFlush;

pub async fn flush_layout(pref: Pref) {
    let lock = crate::db::current_session().scoped::<LayoutFlush, tokio::sync::Mutex<()>>();
    let _g = lock.lock().await;
    if !is_unsent(pref) || !is_hydrated(pref) {
        return;
    }
    let Some(client) = crate::state::nostr_client() else { return };
    if let Err(e) = publish_local(&client, pref, None).await {
        crate::log_warn!("[SyncedPrefs] {} publish deferred: {e}", pref.d_tag());
    }
}

// ============================================================================
// Newest wins, and no edit is lost
// ============================================================================

/// Serialises every list's read-modify-writes, adoptions and publish claims: commands run on
/// several threads.
struct PrefsLock;

fn prefs_lock() -> std::sync::Arc<std::sync::Mutex<()>> {
    crate::db::current_session().scoped::<PrefsLock, _>()
}

/// Bumped by every local edit of a list, so a publish that lands after a newer edit leaves it unsent.
#[derive(Default)]
struct EditGens([std::sync::atomic::AtomicU64; ALL_PREFS.len()]);

fn edit_gen(pref: Pref) -> u64 {
    crate::db::current_session().scoped::<EditGens, EditGens>().0[pref as usize].load(std::sync::atomic::Ordering::SeqCst)
}

impl Pref {
    /// The newest `created_at` this device holds a copy for: adopted, published, or edited here.
    fn seen_key(self) -> &'static str {
        match self {
            Pref::Blocks => "synced_blocks_seen",
            Pref::Mutes => "synced_mutes_seen",
            Pref::Nicknames => "synced_nicknames_seen",
            Pref::Notify => "synced_notify_seen",
            Pref::Rail => RAIL_SEEN_KEY,
            Pref::Start => START_SEEN_KEY,
            Pref::Presence => "synced_presence_seen",
            Pref::Banners => "synced_banners_seen",
            Pref::Archive => ARCHIVE_SEEN_KEY,
            Pref::Settings => SETTINGS_SEEN_KEY,
            Pref::Read => "synced_read_seen",
            Pref::ReadRecent => "synced_read_recent_seen",
            Pref::Gifs => "synced_gifs_seen",
            Pref::Theme => "synced_theme_seen",
        }
    }
    /// Set from a local edit until a publish of it lands; persisted, so a quit is recovered at login.
    fn unsent_key(self) -> &'static str {
        match self {
            Pref::Blocks => "synced_blocks_dirty",
            Pref::Mutes => "synced_mutes_dirty",
            Pref::Nicknames => "synced_nicknames_dirty",
            Pref::Notify => "synced_notify_dirty",
            Pref::Rail => RAIL_DIRTY_KEY,
            Pref::Start => START_DIRTY_KEY,
            Pref::Presence => "synced_presence_dirty",
            Pref::Banners => "synced_banners_dirty",
            Pref::Archive => "synced_archive_dirty",
            Pref::Settings => "synced_settings_dirty",
            Pref::Read => "synced_read_dirty",
            Pref::ReadRecent => "synced_read_recent_dirty",
            Pref::Gifs => "synced_gifs_dirty",
            Pref::Theme => "synced_theme_dirty",
        }
    }
}

fn seen(pref: Pref) -> u64 {
    crate::db::settings::get_sql_setting(pref.seen_key().to_string())
        .ok()
        .flatten()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn raise_seen(pref: Pref, at: u64) -> Result<(), String> {
    if at > seen(pref) {
        crate::db::settings::set_sql_setting(pref.seen_key().to_string(), at.to_string())?;
    }
    Ok(())
}

/// Whether `pref` holds a local edit the relays may lack.
pub fn is_unsent(pref: Pref) -> bool {
    crate::db::settings::get_sql_setting(pref.unsent_key().to_string()).ok().flatten().as_deref() == Some("1")
}

fn set_unsent(pref: Pref, unsent: bool) -> Result<(), String> {
    crate::db::settings::set_sql_setting(pref.unsent_key().to_string(), if unsent { "1" } else { "0" }.to_string())
}

/// Record a local edit of a projection (blocks, mutes, nicknames, notify levels) before its
/// publish is spawned, so neither a quit nor a relay replaying an older copy can undo it.
/// Nothing is recorded before the relay copy is read: this device's view is not the whole list yet.
pub fn mark_edited(pref: Pref) {
    if pref == Pref::Settings || !is_hydrated(pref) {
        return;
    }
    let lock = prefs_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    stamp_edit(pref);
}

/// Date an edit after every copy this device holds and hold it as unsent. The caller holds the lock.
fn stamp_edit(pref: Pref) {
    let at = crate::clock::timestamp().as_secs().max(seen(pref) + 1);
    if let Err(e) = raise_seen(pref, at).and_then(|_| set_unsent(pref, true)) {
        crate::log_warn!("[SyncedPrefs] recording an edit of {} failed: {e}", pref.d_tag());
    }
    crate::db::current_session().scoped::<EditGens, EditGens>().0[pref as usize]
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

/// Take a relay copy signed at `created_at` unless this device holds one at least as new: relays
/// replay what they kept, in no order, our own echo among it, and a relay that was down can serve
/// a week-old copy. A sibling's copy newer than an unsent edit here wins over it.
fn adopt(pref: Pref, json: &str, created_at: u64) -> Result<bool, String> {
    let lock = prefs_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    // Read markers merge, so even an older copy can add to what this device knows.
    if pref.is_read() {
        let newer = created_at > seen(pref);
        return crate::read_sync::adopt(json, newer, || {
            save_local_raw(pref, json)?;
            raise_seen(pref, created_at)
        });
    }
    if pref == Pref::Gifs {
        return adopt_gifs(json, created_at);
    }
    if created_at <= seen(pref) {
        return Ok(false);
    }
    save_local_raw(pref, json)?;
    raise_seen(pref, created_at)?;
    set_unsent(pref, false)?;
    Ok(true)
}

/// Favourites merge whatever the copy's age, so an older copy can still add to this device's set.
/// What the relays lack goes out again; what they hold already settles any unsent mark.
fn adopt_gifs(json: &str, created_at: u64) -> Result<bool, String> {
    let (merged, changed, relays_lack) = crate::gif_favs::merge_remote(&crate::gif_favs::load(), json);
    if changed {
        save_local_raw(Pref::Gifs, &merged.to_json())?;
    }
    raise_seen(Pref::Gifs, created_at)?;
    set_unsent(Pref::Gifs, relays_lack)?;
    if relays_lack {
        schedule_layout_publish(Pref::Gifs);
    }
    Ok(changed)
}

/// Change the favourites under the prefs lock and queue their publish. `f` answers whether it changed anything.
pub fn edit_favs(f: impl FnOnce(&mut crate::gif_favs::Favs) -> Result<bool, String>) -> Result<bool, String> {
    let changed = {
        let lock = prefs_lock();
        let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut favs = crate::gif_favs::load();
        let changed = f(&mut favs)?;
        if changed {
            let json = favs.to_json();
            if !fits(&json) {
                return Err(LIST_FULL.to_string());
            }
            save_local_raw(Pref::Gifs, &json)?;
            stamp_edit(Pref::Gifs);
        }
        changed
    };
    if changed {
        schedule_layout_publish(Pref::Gifs);
    }
    Ok(changed)
}

/// The document to publish, the `created_at` to sign it with and the edit it carries. Signed after
/// every copy this device holds, since relays keep the lower id when two tie on a second. `json`
/// replaces the local mirror first; `None` sends the mirror as it stands.
fn claim(pref: Pref, json: Option<&str>, now: u64) -> Result<(String, u64, u64), String> {
    let lock = prefs_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(json) = json {
        save_local_raw(pref, json)?;
    }
    let doc = match pref {
        Pref::Archive => load_archive().to_json(),
        _ => load_local_raw(pref).ok_or_else(|| format!("nothing to publish for {}", pref.d_tag()))?,
    };
    let at = now.max(seen(pref) + 1);
    raise_seen(pref, at)?;
    set_unsent(pref, true)?;
    Ok((doc, at, edit_gen(pref)))
}

/// The relays have the copy claimed at edit generation `generation`: unsent no more, unless the
/// list was edited again meanwhile.
fn published(pref: Pref, generation: u64) {
    let lock = prefs_lock();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    if edit_gen(pref) == generation {
        let _ = set_unsent(pref, false);
    }
}

/// Publish one read-marker document as [`crate::read_sync`] planned it.
pub(crate) async fn publish_read(client: &Client, pref: Pref, json: &str) -> Result<(), String> {
    publish_local(client, pref, Some(json)).await
}

async fn publish_local(client: &Client, pref: Pref, json: Option<&str>) -> Result<(), String> {
    let my_pk = crate::state::my_public_key().ok_or_else(|| "Not logged in".to_string())?;
    let (doc, at, generation) = claim(pref, json, crate::clock::timestamp().as_secs())?;
    send_list(client, my_pk, pref, &doc, Some(at)).await?;
    published(pref, generation);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d_tags_round_trip_and_are_distinct() {
        for p in ALL_PREFS {
            assert_eq!(Pref::from_d_tag(p.d_tag()), Some(p));
        }
        // A tag belonging to another 30078 list must not resolve here, or the
        // self-sync router would hand a Community List to the block ingest.
        assert_eq!(Pref::from_d_tag("vector/communities"), None);
        assert_eq!(Pref::from_d_tag("vector/pinned"), None);
        assert_eq!(Pref::from_d_tag(""), None);
    }

    #[test]
    fn a_theme_document_keeps_what_a_newer_build_added() {
        let doc = ThemePref::from_json(r#"{"v":1,"sync":true,"variant":"light","later":7}"#);
        assert!(doc.sync);
        assert_eq!(doc.variant, "light");
        assert_eq!(ThemePref::from_json(&doc.to_json()), doc);
        assert_eq!(doc.other["later"], 7);
    }

    #[test]
    fn an_archive_is_revoked_only_by_later_activity() {
        let mut m = ArchiveMap::default();
        m.set("npub1a", 1_000).unwrap();
        assert!(!m.revoke("npub1a", 1_000), "activity at the archive moment is what was archived");
        assert!(!m.revoke("npub1a", 900));
        assert!(!m.revoke("npub1b", 5_000), "nothing to revoke");
        assert!(m.revoke("npub1a", 1_001));
        assert!(m.chats.is_empty());
        assert!(m.set(" ", 1).is_err());
    }

    #[test]
    fn an_archive_keeps_what_a_newer_build_wrote() {
        let mut m = ArchiveMap::default();
        m.set("npub1a", 1_700_000_000_123).unwrap();
        assert_eq!(ArchiveMap::from_json(&m.to_json()), m);
        assert_eq!(ArchiveMap::from_json("not json"), ArchiveMap::default());
        assert_eq!(ArchiveMap::from_json("{}").v, 1);

        let newer = r#"{"v":1,"chats":{"npub1a":5,"npub1b":{"at":7,"why":"x"}},"folders":[1]}"#;
        let m = ArchiveMap::from_json(newer);
        assert_eq!(m.at("npub1a"), Some(5));
        assert_eq!(m.at("npub1b"), None, "a shape this build can't read is not archived here");
        assert_eq!(m.times().len(), 1);
        let back: serde_json::Value = serde_json::from_str(&m.to_json()).unwrap();
        assert_eq!(back["chats"]["npub1b"]["why"], "x", "and survives our republish");
        assert_eq!(back["folders"], serde_json::json!([1]));
    }

    #[test]
    fn the_archive_caps_new_chats_but_not_existing_ones() {
        let mut m = ArchiveMap::default();
        for i in 0..ARCHIVE_MAX_ENTRIES {
            m.set(&format!("npub1{i}"), 1).unwrap();
        }
        assert!(m.set("npub1new", 1).is_err());
        assert!(m.set("npub10", 2).is_ok(), "re-archiving a chat already held still works");
        let mut full = ArchiveMap::default();
        for i in 0..ARCHIVE_MAX_ENTRIES {
            full.set(&format!("npub1{:058}", i), 1_760_000_000_000).unwrap();
        }
        // NIP-44: padded plaintext plus version, nonce, length prefix and MAC, then base64.
        let len = full.to_json().len();
        let next = (len - 1).next_power_of_two();
        let chunk = if next <= 256 { 32 } else { next / 8 };
        let padded = chunk * ((len - 1) / chunk + 1);
        let content = (padded + 67).div_ceil(3) * 4;
        assert!(content + 1024 < 65_536, "a full archive fits a relay's default 64KB event cap ({content} bytes)");
    }

    #[test]
    fn archiving_waits_for_the_relay_copy_but_forgetting_does_not() {
        let (_tmp, _guard) = init_test_db();
        assert!(set_archived("npub1a", Some(10)).is_err(), "would publish over the other devices' archive");
        assert!(adopt(Pref::Archive, r#"{"v":1,"chats":{"npub1a":10}}"#, 100).unwrap());
        let (map, changed) = revoke_archive("npub1a", 11).unwrap();
        assert!(changed && map.chats.is_empty(), "an outlived entry goes without the relay copy");
        assert!(!is_unsent(Pref::Archive), "and leaves nothing to publish");
        mark_hydrated(Pref::Archive);
        assert_eq!(set_archived("npub1a", Some(20)).unwrap().at("npub1a"), Some(20));
        let (_, changed) = revoke_archive("npub1a", 15).unwrap();
        assert!(!changed, "a re-archive outlives a message older than it");
    }

    #[test]
    fn an_older_copy_never_replaces_a_newer_one() {
        let (_tmp, _guard) = init_test_db();
        for pref in [Pref::Archive, Pref::Blocks, Pref::Banners, Pref::Start] {
            assert!(adopt(pref, r#"{"v":1}"#, 200).unwrap());
            assert!(!adopt(pref, r#"{"v":2}"#, 150).unwrap(), "a relay replaying last week");
            assert!(!adopt(pref, r#"{"v":2}"#, 200).unwrap(), "our own echo changes nothing");
            assert_eq!(load_local_raw(pref).as_deref(), Some(r#"{"v":1}"#));
            let (_, at, _) = claim(pref, None, 100).unwrap();
            assert!(at > 200, "our publish lands after every copy we hold");
            assert!(!adopt(pref, r#"{"v":3}"#, at - 1).unwrap(), "nor does one signed before ours");
        }
        assert!(adopt(Pref::Rail, r#"{"v":1}"#, 60).unwrap(), "each list keeps its own");
    }

    #[test]
    fn an_unsent_archive_outlives_a_relaunch_and_the_relay_copy_before_it() {
        let (_tmp, _guard) = init_test_db();
        let now = crate::clock::timestamp().as_secs();
        assert!(adopt(Pref::Archive, r#"{"v":1,"chats":{}}"#, now - 60).unwrap());
        mark_hydrated(Pref::Archive);
        set_archived("npub1a", Some(5)).unwrap();
        assert!(is_unsent(Pref::Archive), "held until a publish lands");
        // The quit lost the publish; the next login reads the copy from before the archive.
        assert!(!adopt(Pref::Archive, r#"{"v":1,"chats":{}}"#, now - 60).unwrap());
        assert_eq!(load_archive().at("npub1a"), Some(5));
        assert_eq!(unsent_projections(), vec![Pref::Archive], "and republishes it");
        let (doc, _, generation) = claim(Pref::Archive, None, now).unwrap();
        assert_eq!(ArchiveMap::from_json(&doc).at("npub1a"), Some(5));
        published(Pref::Archive, generation);
        assert!(!is_unsent(Pref::Archive));
    }

    #[test]
    fn an_edit_during_a_publish_stays_unsent_and_a_newer_sibling_copy_wins() {
        let (_tmp, _guard) = init_test_db();
        mark_hydrated(Pref::Blocks);
        mark_edited(Pref::Blocks);
        let (_, at, generation) = claim(Pref::Blocks, Some(r#"{"v":1,"ids":["a"]}"#), 0).unwrap();
        mark_edited(Pref::Blocks);
        published(Pref::Blocks, generation);
        assert!(is_unsent(Pref::Blocks), "the second edit has not gone out");
        assert!(adopt(Pref::Blocks, r#"{"v":1,"ids":["b"]}"#, at + 60).unwrap(), "a sibling's later edit");
        assert!(!is_unsent(Pref::Blocks), "supersedes ours: newest wins");
        assert!(unsent_projections().is_empty());
    }

    #[test]
    fn nothing_is_held_unsent_before_the_relay_copy_is_read() {
        let (_tmp, _guard) = init_test_db();
        mark_edited(Pref::Mutes);
        assert!(!is_unsent(Pref::Mutes), "this device's view is not the whole list yet");
        assert!(adopt(Pref::Mutes, r#"{"v":1,"ids":["x"]}"#, 100).unwrap());
        mark_edited(Pref::Settings);
        assert!(!is_unsent(Pref::Settings), "settings keep their own intent");
    }

    #[test]
    fn id_lists_add_idempotently_and_remove_tolerantly() {
        let mut l = IdList::default();
        l.add("npub1a").unwrap();
        l.add("npub1a").unwrap();
        assert_eq!(l.ids.len(), 1, "a second add is not a second entry");
        l.remove("never-present");
        l.remove("npub1a");
        assert!(l.ids.is_empty());
        assert!(l.add("  ").is_err(), "an empty id is refused, not stored");
    }

    #[test]
    fn an_empty_nickname_clears_rather_than_storing_a_blank() {
        let mut n = NicknameMap::default();
        n.set("npub1a", "Landlord").unwrap();
        assert_eq!(n.names.get("npub1a").map(String::as_str), Some("Landlord"));
        n.set("npub1a", "").unwrap();
        assert!(!n.names.contains_key("npub1a"), "clearing removes the key, not blanks it");
    }

    #[test]
    fn malformed_payloads_degrade_to_empty_instead_of_erroring() {
        assert!(IdList::from_json("not json").ids.is_empty());
        assert!(IdList::from_json("{}").ids.is_empty());
        assert!(NicknameMap::from_json("[]").names.is_empty());
        // An unknown version still yields its entries rather than being dropped.
        let future = IdList::from_json("{\"v\":99,\"ids\":[\"a\"],\"extra\":1}");
        assert_eq!(future.ids, vec!["a".to_string()]);
    }

    #[test]
    fn lists_refuse_to_grow_past_the_event_ceiling() {
        let npub = |i: usize| format!("npub1{i:0>58}");
        let mut l = IdList::default();
        let mut n = 0;
        while l.add(&npub(n)).is_ok() {
            n += 1;
        }
        assert!(n > 500, "a full list still holds hundreds of npubs, held {n}");
        assert_eq!(l.ids.len(), n, "the refused entry is not kept");
        assert!(fits(&l.to_json()));
        // Removing frees a slot again.
        l.remove(&npub(0));
        assert!(l.add(&npub(n)).is_ok());

        // Every list, at its fullest, is an event a relay takes.
        let me = nostr_sdk::prelude::Keys::generate();
        let mut names = NicknameMap::default();
        let mut i = 0;
        while names.set(&npub(i), &"\"".repeat(16)).is_ok() {
            i += 1;
        }
        let mut notify = NotifyMap::default();
        let mut j = 0;
        let widest = NotifyEntry { level: Some("mentions".into()), mute_until: i64::MAX, suppress_everyone: Some(true), suppress_roles: Some(true) };
        while notify.set(&format!("{j:0>64}"), widest.clone()).is_ok() {
            j += 1;
        }
        for json in [l.to_json(), names.to_json(), notify.to_json()] {
            let ck = nostr_sdk::prelude::nip44::v2::ConversationKey::derive(me.secret_key(), &me.public_key()).unwrap();
            let ct = crate::community::cipher::encrypt_with_random_nonce(&ck, json.as_bytes()).unwrap();
            let ev = nostr_sdk::prelude::EventBuilder::new(nostr_sdk::prelude::Kind::Custom(30078), crate::simd::base64::STANDARD.encode_to_string(&ct))
                .tag(nostr_sdk::prelude::Tag::identifier("vector/blocks"))
                .finalize(&me)
                .unwrap();
            assert!(crate::event_size::check(&ev).is_ok(), "{} bytes", ev.as_json().len());
        }
    }

    #[test]
    fn settings_keep_keys_this_build_does_not_know() {
        let mut s = SyncedSettings::from_json("{\"v\":1,\"advanced\":false,\"future\":{\"a\":1}}");
        assert!(!s.advanced);
        s.advanced = true;
        let back = SyncedSettings::from_json(&s.to_json());
        assert!(back.advanced);
        assert_eq!(back.other.get("future"), Some(&serde_json::json!({ "a": 1 })), "a newer device's key survives our republish");
        assert!(SyncedSettings::from_json("not json") == SyncedSettings::default());
        assert!(!SyncedSettings::default().to_json().contains("advanced"), "off is the absent default");
    }

    #[test]
    fn streamer_keys_this_build_does_not_know_survive_too() {
        let json = r#"{"v":1,"streamer":{"on":true,"seed":"ab","notif":"hide_all","tint":3},"future":1}"#;
        let mut s = SyncedSettings::from_json(json);
        assert!(s.streamer.on);
        assert_eq!(s.streamer.notif, "hide_all");
        s.advanced = true;
        let back = SyncedSettings::from_json(&s.to_json());
        assert_eq!(back.streamer.other.get("tint"), Some(&serde_json::json!(3)));
        assert_eq!(back.other.get("future"), Some(&serde_json::json!(1)));
        assert!(!back.other.contains_key("streamer"), "a known key is not double-carried");
    }

    #[test]
    fn streamer_defaults_stay_off_the_wire_and_on_the_view() {
        let s = SyncedSettings::from_json(r#"{"v":1}"#);
        assert_eq!(s.streamer.notif, "none");
        assert!(!s.to_json().contains("streamer"));
        assert_eq!(
            s.view(),
            serde_json::json!({ "advanced": false, "players": true, "streamer": { "on": false, "seed": "", "notif": "none", "hide_wallpapers": true } })
        );
    }

    #[test]
    fn wallpapers_hide_by_default_and_showing_them_is_kept_through_adoption() {
        let (_tmp, _guard) = init_test_db();
        assert!(SyncedSettings::from_json(r#"{"v":1,"streamer":{"on":true}}"#).streamer.hide_wallpapers);
        set_streamer_wallpapers(false).unwrap();
        assert!(SyncedSettings::from_json(&load_settings().to_json()).streamer.other.is_empty());
        assert!(load_settings().to_json().contains(r#""hide_wallpapers":false"#), "off is the one value on the wire");
        let adopted = adopt_settings(Some(&copy(r#"{"v":1,"streamer":{"on":true,"seed":"ab"}}"#, 100))).unwrap();
        assert!(adopted.publish, "the relays lack it");
        let held = load_settings().streamer;
        assert!(held.on && !held.hide_wallpapers, "theirs and ours both stand");
    }

    #[test]
    fn players_default_on_and_switching_them_off_is_kept_through_adoption() {
        let (_tmp, _guard) = init_test_db();
        assert!(!SyncedSettings::default().players_off && !SyncedSettings::from_json("not json").players_off);
        set_players(false).unwrap();
        assert!(load_settings().to_json().contains(r#""players_off":true"#), "off is the one value on the wire");
        let adopted = adopt_settings(Some(&copy(r#"{"v":1,"advanced":true}"#, 100))).unwrap();
        assert!(adopted.publish, "the relays lack it");
        let held = load_settings();
        assert!(held.advanced && held.players_off, "theirs and ours both stand");
        set_players(true).unwrap();
        assert!(!load_settings().to_json().contains("players_off"));
    }

    #[test]
    fn going_live_reseeds_and_staying_live_does_not() {
        let mut s = StreamerSettings::default();
        s.set_on(true);
        let first = s.seed.clone();
        assert_eq!(first.len(), 32);
        assert!(first.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "lowercase hex: {first}");
        s.set_on(true);
        assert_eq!(s.seed, first, "on to on keeps the colours");
        s.set_on(false);
        assert_eq!(s.seed, first, "stopping keeps the last seed");
        s.set_on(true);
        assert_ne!(s.seed, first, "each go-live reshuffles");
    }

    #[test]
    fn the_overlay_takes_only_known_levels() {
        let mut s = StreamerSettings::default();
        for level in STREAMER_NOTIF_LEVELS {
            s.set_notif(level).unwrap();
            assert_eq!(s.notif, level);
        }
        assert!(s.set_notif("hide_everything").is_err());
        assert_eq!(s.notif, "hide_all", "a refused level changes nothing");
    }

    #[test]
    fn every_synced_list_is_on_the_live_subscription() {
        let tags = live_d_tags();
        for p in ALL_PREFS {
            assert!(tags.contains(&p.d_tag().to_string()), "{} read at boot but never heard live", p.d_tag());
        }
        assert!(tags.contains(&crate::pinned_chats::PINNED_D_TAG.to_string()));
    }

    #[tokio::test]
    async fn the_two_layouts_keep_their_own_edits_and_nothing_else_is_one() {
        let (_tmp, _guard) = init_test_db();
        let (start, changed) = edit_layout(Pref::Start, |l| crate::start_menu::pin(l, "nexus").map(|_| ())).unwrap();
        assert!(changed && start.contains("nexus"));
        assert!(layout_is_dirty(Pref::Start), "unsent until the dragging stops");
        assert!(!layout_is_dirty(Pref::Rail), "the rail's state is its own");
        assert!(load_rail().nodes.is_empty());
        let (_, changed) = edit_layout(Pref::Start, |l| crate::start_menu::pin(l, "nexus").map(|_| ())).unwrap();
        assert!(!changed, "an edit that moves nothing writes nothing");
        assert!(edit_layout(Pref::Blocks, |_| Ok(())).is_err());
        assert!(save_layout_debounced(Pref::Blocks, &start).is_err(), "a layout never lands in another list");
        assert!(!layout_is_dirty(Pref::Blocks));
    }

    #[tokio::test]
    async fn a_layout_edit_is_dated_after_every_copy_held() {
        let (_tmp, _guard) = init_test_db();
        assert!(adopt(Pref::Start, r#"{"v":1,"nodes":[]}"#, 100).unwrap());
        edit_layout(Pref::Start, |l| crate::start_menu::pin(l, "nexus").map(|_| ())).unwrap();
        assert!(layout_is_dirty(Pref::Start));
        assert!(!adopt(Pref::Start, r#"{"v":1,"nodes":[]}"#, 101).unwrap(), "a copy from before the drag");
        assert!(load_start().contains("nexus"));
    }

    #[test]
    fn a_layout_repeating_a_key_loads_once_each() {
        let (_tmp, _guard) = init_test_db();
        save_local_raw(Pref::Start, r#"{"v":1,"nodes":[{"type":"item","key":"nexus"},{"type":"item","key":"nexus"},{"type":"folder","id":"f","keys":["requests","nexus","settings"]}]}"#).unwrap();
        assert_eq!(load_start().flatten(), vec!["nexus".to_string(), "requests".to_string(), "settings".to_string()]);
    }

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let tmp = tempfile::tempdir().unwrap();
        let account = Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(tmp.path().join(&account)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        (tmp, guard)
    }

    fn copy(json: &str, created_at: u64) -> RelayCopy {
        RelayCopy { json: json.to_string(), created_at }
    }

    #[test]
    fn a_go_live_before_hydration_outlasts_the_relay_copy_and_is_published() {
        let (_tmp, _guard) = init_test_db();
        assert!(!is_hydrated(Pref::Settings));
        assert!(set_advanced(true).is_err(), "Advanced Mode still waits for the relay copy");

        let live = set_streamer_on(true).expect("never refused before hydration");
        set_streamer_notif("hide_sender").unwrap();
        assert!(load_settings().streamer.on, "in effect at once");
        let seed = live.streamer.seed.clone();

        let relay = r#"{"v":1,"advanced":true,"streamer":{"on":false,"seed":"00","notif":"none"},"future":1}"#;
        let adopted = adopt_settings(Some(&copy(relay, 100))).unwrap();
        assert!(adopted.publish, "the relays lack our change");
        assert!(is_hydrated(Pref::Settings));

        let held = load_settings();
        assert!(held.streamer.on && held.advanced, "ours and theirs both stand");
        assert_eq!(held.streamer.seed, seed, "the colours on screen are kept");
        assert_eq!(held.streamer.notif, "hide_sender");
        assert_eq!(held.other.get("future"), Some(&serde_json::json!(1)));
        assert_eq!(adopted.json.as_deref(), Some(held.to_json().as_str()), "the page is shown the merge");

        assert!(load_intent().is_some(), "held until the relays have it");
        let (json, at) = claim_publish(100);
        assert!(at > 100, "signed after the copy it supersedes");
        settings_published(&json, at);
        assert!(load_intent().is_none());
        let echo = adopt_settings(Some(&copy(&json, at))).unwrap();
        assert!(!echo.publish, "our own echo is never answered");
    }

    #[test]
    fn an_echo_that_beats_the_publish_ack_retires_the_intent() {
        let (_tmp, _guard) = init_test_db();
        set_streamer_on(true).unwrap();
        let (json, at) = claim_publish(100);
        let adopted = adopt_settings(Some(&copy(&json, at))).unwrap();
        assert!(!adopted.publish);
        assert!(load_intent().is_none());
    }

    #[test]
    fn with_no_relay_copy_a_held_change_is_published_as_is() {
        let (_tmp, _guard) = init_test_db();
        set_streamer_notif("hide_all").unwrap();
        let adopted = adopt_settings(None).unwrap();
        assert!(adopted.publish);
        assert_eq!(load_settings().streamer.notif, "hide_all");
    }

    #[test]
    fn with_nothing_held_hydration_publishes_nothing() {
        let (_tmp, _guard) = init_test_db();
        assert!(!adopt_settings(None).unwrap().publish);
        assert!(!adopt_settings(Some(&copy(r#"{"v":1,"advanced":true}"#, 100))).unwrap().publish);
        assert!(load_settings().advanced);
    }

    #[test]
    fn a_change_made_while_the_publish_is_pending_rides_the_intent() {
        let (_tmp, _guard) = init_test_db();
        set_streamer_on(true).unwrap();
        adopt_settings(Some(&copy(r#"{"v":1}"#, 100))).unwrap();
        set_streamer_notif("hide_content").unwrap();
        // A relay copy without it, after a failed publish and a restart.
        let adopted = adopt_settings(Some(&copy(r#"{"v":1}"#, 100))).unwrap();
        assert!(adopted.publish);
        assert_eq!(load_settings().streamer.notif, "hide_content");
        assert!(load_settings().streamer.on);
    }

    #[test]
    fn a_go_live_after_hydration_outlasts_a_failed_publish() {
        let (_tmp, _guard) = init_test_db();
        adopt_settings(Some(&copy(r#"{"v":1}"#, 100))).unwrap();
        set_streamer_on(true).unwrap();
        // The publish never landed; the next boot reads the old copy back.
        let adopted = adopt_settings(Some(&copy(r#"{"v":1}"#, 100))).unwrap();
        assert!(adopted.publish, "the go-live is published again");
        assert!(load_settings().streamer.on, "and is not undone meanwhile");
    }

    #[test]
    fn an_older_copy_never_rolls_the_settings_back() {
        let (_tmp, _guard) = init_test_db();
        let on = r#"{"v":1,"streamer":{"on":true,"seed":"ab","notif":"hide_all"}}"#;
        adopt_settings(Some(&copy(on, 200))).unwrap();
        let off = r#"{"v":1,"streamer":{"on":false,"seed":"ab","notif":"none"}}"#;
        let late = adopt_settings(Some(&copy(off, 150))).unwrap();
        assert!(late.stale && late.json.is_none() && !late.publish);
        let held = load_settings();
        assert!(held.streamer.on);
        assert_eq!(held.streamer.notif, "hide_all");
        // A sibling's genuinely newer change still lands.
        assert!(adopt_settings(Some(&copy(off, 201))).unwrap().json.is_some());
        assert!(!load_settings().streamer.on);
    }

    #[test]
    fn publishes_inside_one_second_are_signed_in_order() {
        let (_tmp, _guard) = init_test_db();
        adopt_settings(Some(&copy(r#"{"v":1}"#, 1_000))).unwrap();
        set_streamer_on(true).unwrap();
        let (first, a) = claim_publish(1_000);
        set_streamer_on(false).unwrap();
        let (_, b) = claim_publish(1_000);
        set_streamer_on(true).unwrap();
        let (last, c) = claim_publish(1_000);
        assert!(a > 1_000 && b > a && c > b, "{a} {b} {c}");

        // The acks land in any order; only the one matching what is held retires the intent.
        settings_published(&first, a);
        assert!(load_intent().is_some(), "the first publish is not what is held now");
        settings_published(&last, c);
        assert!(load_intent().is_none());

        // The echo of the middle publish arrives last and changes nothing.
        let off = SyncedSettings::from_json(&last);
        let mut off = off.clone();
        off.streamer.on = false;
        let echo = adopt_settings(Some(&copy(&off.to_json(), b))).unwrap();
        assert!(echo.stale);
        assert!(load_settings().streamer.on, "still live after the late echo");

        // A restart re-reads an older relay copy: ignored, and hydration republishes ours.
        let reread = adopt_settings(Some(&copy(&first, a))).unwrap();
        assert!(reread.stale);
        assert_eq!(load_settings().to_json(), last);
    }

    #[test]
    fn an_earlier_go_live_echoing_back_keeps_the_latest_seed() {
        let (_tmp, _guard) = init_test_db();
        adopt_settings(Some(&copy(r#"{"v":1}"#, 100))).unwrap();
        set_streamer_on(true).unwrap();
        let (first, a) = claim_publish(100);
        set_streamer_on(false).unwrap();
        let latest = set_streamer_on(true).unwrap().streamer.seed;
        let echo = adopt_settings(Some(&copy(&first, a))).unwrap();
        assert!(echo.publish, "the relays hold an older go-live");
        let held = load_settings().streamer;
        assert!(held.on);
        assert_eq!(held.seed, latest, "the colours on screen now are kept");
    }

    #[test]
    fn advanced_mode_rides_the_intent_too() {
        let (_tmp, _guard) = init_test_db();
        adopt_settings(Some(&copy(r#"{"v":1}"#, 100))).unwrap();
        set_advanced(true).unwrap();
        let adopted = adopt_settings(Some(&copy(r#"{"v":1}"#, 100))).unwrap();
        assert!(adopted.publish);
        assert!(load_settings().advanced);
    }

    #[test]
    fn nickname_order_is_stable_across_a_round_trip() {
        // BTreeMap, so two devices building the same set emit identical bytes —
        // no spurious republish churn from map iteration order.
        let mut a = NicknameMap::default();
        a.set("npub1z", "Zed").unwrap();
        a.set("npub1a", "Ann").unwrap();
        let mut b = NicknameMap::default();
        b.set("npub1a", "Ann").unwrap();
        b.set("npub1z", "Zed").unwrap();
        assert_eq!(a.to_json(), b.to_json(), "insertion order must not change the wire form");
    }
}

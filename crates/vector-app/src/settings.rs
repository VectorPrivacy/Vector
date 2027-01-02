//! Settings (`settings/Settings.svelte` in widescreen): a `SectionNav` in the list column,
//! and the chosen category's headed blocks beside it.

use crate::kit::Tipped as _;
use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;
use std::cell::Cell;
use std::rc::Rc;

use gpui::AnimationExt;
use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, FontWeight, PathBuilder, ScrollHandle, SharedString, Window, canvas, div, px, svg};
use crate::pic::img;

use crate::composer::TextInput;
use crate::t;
use crate::theme::*;

#[path = "settings_slim.rs"]
mod slim;
pub use slim::slim_view;

/// A message, looked up each time it is shown so it follows the language.
pub type Label = fn() -> SharedString;

pub struct Anchor {
    pub id: &'static str,
    pub label: Label,
    /// Words a search finds it by.
    pub keys: Label,
    /// The release line it arrived in, for its NEW pill.
    since: Option<&'static str>,
}

pub struct Category {
    pub id: &'static str,
    pub label: Label,
    pub icon: &'static str,
    pub danger: bool,
    pub anchors: Vec<Anchor>,
}

/// The sections of the Keybinds page, each a tab of its own.
pub const KEYBOARD: &str = "keybinds";
pub const CONTROLLER: &str = "controller";

/// The Keybinds tab for whichever of the keyboard and a controller was used last.
pub fn keys_tab() -> &'static str {
    if crate::pad::in_use() { CONTROLLER } else { KEYBOARD }
}

impl Category {
    /// Whether its sections take turns behind tabs, instead of following one another.
    pub fn tabbed(&self) -> bool {
        self.id == "keybinds" && self.anchors.len() > 1
    }

    /// Its name and icon: Keybinds goes by the controller's while that tab is open, or would open.
    fn face(&self, open: Option<&str>, tab: &str) -> (Label, &'static str) {
        if self.tabbed() && (if open == Some(self.id) { tab } else { keys_tab() }) == CONTROLLER {
            return (t::settings_page_controller, "gamepad");
        }
        (self.label, self.icon)
    }

    /// The sections on show, given which a search matched.
    fn shown(&self, s: &Settings, hits: &[bool]) -> Vec<bool> {
        let all = !hits.contains(&false);
        self.anchors.iter().zip(hits).map(|(a, &hit)| if self.tabbed() && all { a.id == s.tab } else { hit }).collect()
    }
}

pub const fn anchor(id: &'static str, label: Label, keys: Label) -> Anchor {
    Anchor {
        id,
        label,
        keys,
        since: None,
    }
}

const fn fresh(id: &'static str, label: Label, since: &'static str, keys: Label) -> Anchor {
    Anchor {
        id,
        label,
        keys,
        since: Some(since),
    }
}

/// The categories this build offers, in the nav's order.
pub fn categories(offers: &Offers) -> Vec<Category> {
    let mut audio = Vec::new();
    if offers.voice {
        audio.push(anchor("voice", t::settings_section_voice, t::settings_section_voice_keys));
    }
    audio.push(fresh("calls", t::settings_section_calls, "0.5", t::settings_section_calls_keys));
    let mut privacy = vec![
        anchor("privacy", t::settings_section_privacy, t::settings_section_privacy_keys),
        fresh("presence", t::settings_section_presence, "0.6", t::settings_section_presence_keys),
        fresh("activity", t::settings_section_activity, "0.6", t::settings_section_activity_keys),
        fresh("streamer", t::settings_section_streamer, "0.5", t::settings_section_streamer_keys),
    ];
    if offers.routing {
        privacy.push(fresh("routing", t::settings_section_routing, "0.5", t::settings_section_routing_keys));
    }
    privacy.push(anchor("blocked", t::settings_section_blocked, t::settings_section_blocked_keys));
    let mut notifications =
        vec![anchor("notifications", t::settings_section_notifications, t::settings_section_notifications_keys)];
    if cfg!(target_os = "android") {
        notifications.push(anchor("battery", t::settings_section_battery, t::settings_section_battery_keys));
    }
    let mut keys = vec![fresh(KEYBOARD, t::settings_section_keybinds, "0.6", t::settings_section_keybinds_keys)];
    if crate::pad::SUPPORTED {
        keys.push(fresh(CONTROLLER, t::keys_pad_title, "0.6", t::keys_pad_title_keys));
    }
    let cat = |id, label, icon, anchors| Category {
        id,
        label,
        icon,
        danger: false,
        anchors,
    };
    let mut out = vec![
        cat(
"appearance", t::settings_page_appearance, "palette",
            vec![
                anchor("display", t::settings_section_display, t::settings_section_display_keys),
                fresh("translation", t::settings_section_translation, "0.6", t::settings_section_translation_keys),
                fresh("language", t::settings_section_language, "0.6", t::settings_section_language_keys),
            ],
        ),
        cat(
"accessibility", t::settings_page_accessibility, "eye",
            vec![fresh("motion", t::settings_section_motion, "0.6", t::settings_section_motion_keys)],
        ),
        cat(
"audio", t::settings_page_audio, "volume-max", audio),
        cat(
"keybinds", t::settings_page_keybinds, "keyboard",
            keys,
        ),
        cat(
"notifications", t::settings_page_notifications, "bell", notifications),
        cat(
"network", t::settings_page_network, "globe",
            vec![
                anchor("relays", t::settings_section_relays, t::settings_section_relays_keys),
                anchor("servers", t::settings_section_servers, t::settings_section_servers_keys),
                anchor("clock", t::settings_section_clock, t::settings_section_clock_keys),
            ],
        ),
        cat(
"storage", t::settings_page_storage, "folder",
            vec![anchor("storage", t::settings_section_storage, t::settings_section_storage_keys)],
        ),
        cat(
"privacy", t::settings_page_privacy, "eye-off", privacy),
        cat(
"security", t::settings_page_security, "locked",
            vec![anchor("security", t::settings_section_security, t::settings_section_security_keys)],
        ),
    ];
    if !crate::keybinds::available() {
        out.retain(|c| c.id != "keybinds");
    }
    if crate::overlay::SUPPORTED {
        // Beside Keybinds, which holds its shortcuts.
        let at = out.iter().position(|c| c.id == "keybinds").map_or(out.len(), |i| i + 1);
        out.insert(
            at,
            cat("overlay", t::settings_page_overlay, "overlay-layout", vec![fresh("overlay", t::settings_section_overlay, "0.6", t::settings_section_overlay_keys)]),
        );
    }
    if offers.updates {
        out.push(cat(
"updates", t::settings_page_updates, "download",
            vec![anchor("updates", t::settings_section_updates, t::settings_section_updates_keys)],
        ));
    }
    out.push(cat(
"performance", t::settings_page_performance, "speedometer",
        vec![
            fresh("frame-rate", t::settings_section_frame_rate, "0.6", t::settings_section_frame_rate_keys),
            fresh("tradeoffs", t::settings_section_tradeoffs, "0.6", t::settings_section_tradeoffs_keys),
            // The benchmark and the session's hitch report (`ui_perf.rs`).
            anchor("performance", t::settings_section_performance, t::settings_section_performance_keys),
        ],
    ));
    let mut danger = vec![anchor("advanced", t::settings_section_advanced, t::settings_section_advanced_keys)];
    danger.push(anchor("logs", t::settings_section_logs, t::settings_section_logs_keys));
    danger.push(anchor("logout", t::settings_section_logout, t::settings_section_logout_keys));
    out.push(Category {
        id: "danger",
        label: t::settings_page_danger,
        icon: "vector_warning",
        danger: true,
        anchors: danger,
    });
    out
}

/// Vector Web is updated by reloading the page; it has no Updates page.
pub const UPDATES: bool = !cfg!(target_family = "wasm");

/// What this build and platform can show.
pub struct Offers {
    pub voice: bool,
    pub routing: bool,
    pub updates: bool,
}

/// The Keyboard Shortcuts section's buttons.
#[derive(Clone, Copy, PartialEq)]
pub enum KeyAct {
    /// Start listening for the keys that will be this action's shortcut.
    Record(crate::keybinds::Action),
    Clear(crate::keybinds::Action),
    Reset(crate::keybinds::Action),
    ResetAll,
    /// Start listening for a game overlay shortcut, taken before the game sees it.
    RecordGame(crate::overlay::Key),
    ResetGame(crate::overlay::Key),
    /// Take the chord a conflict names.
    Replace,
    Dismiss,
    Sheet,
}

/// Where a toggle's value lives.
#[derive(Clone, Copy, PartialEq)]
pub enum Home {
    /// An account setting, with its default when never set.
    Sql(bool),
    /// This device's own, stored as one of two words: (on, off, default).
    Device(&'static str, &'static str, bool),
    /// The account's synced settings document.
    Synced,
    /// A field of our own profile.
    Profile,
    /// Read from and written to the platform itself.
    Native,
    /// The account's synced presence document.
    Presence,
    /// The in-game overlay's own file on this device.
    Overlay,
}

pub struct Toggle {
    pub key: &'static str,
    pub label: Label,
    pub help: &'static str,
    pub home: Home,
    group: &'static str,
}

const fn t(
    key: &'static str,
    label: Label,
    help: &'static str,
    home: Home,
    group: &'static str,
) -> Toggle {
    Toggle {
        key,
        label,
        help,
        home,
        group,
    }
}

/// `Display.svelte`'s rows in widescreen.
pub const DISPLAY: [Toggle; 8] = [
    t("ws_nav", t::settings_toggle_ws_nav, "startMenu", Home::Device("start", "navbar", true), "navigation"),
    t("display_image_types", t::settings_toggle_display_image_types, "imageTypes", Home::Sql(false), "chat"),
    t("chat_bg_enabled", t::settings_toggle_chat_bg_enabled, "chatBg", Home::Sql(true), "chat"),
    t("emoticon_suggestions", t::settings_toggle_emoticon_suggestions, "emoticons", Home::Sql(true), "composer"),
    t("time_suggestions", t::settings_toggle_time_suggestions, "timeSuggestions", Home::Sql(true), "composer"),
    t("autocorrect", t::settings_toggle_autocorrect, "autocorrect", Home::Sql(true), "composer"),
    t("send_on_enter", t::settings_toggle_send_on_enter, "sendOnEnter", Home::Device("true", "false", true), "composer"),
    t("floating_player", t::settings_toggle_floating_player, "floatingPlayer", Home::Sql(true), "media"),
];

/// Accessibility's Autoplay rows.
pub const AUTOPLAY: [Toggle; 2] = [
    t(crate::motion::GIFS_KEY, t::settings_toggle_autoplay_gifs, "autoplayGifs", Home::Device("true", "false", true), "autoplay"),
    t(crate::motion::EMOJI_KEY, t::settings_toggle_autoplay_emoji, "autoplayEmoji", Home::Device("true", "false", true), "autoplay"),
];

/// Display's slim-only row: the rail folded with nothing to pull it out.
pub const RAIL_HIDDEN: Toggle = t("cc_rail_hidden", t::settings_toggle_cc_rail_hidden, "hideRail", Home::Device("true", "false", false), "chat-list");

pub const PRIVACY: [Toggle; 4] = [
    t("web_previews", t::settings_toggle_web_previews, "webPreviews", Home::Sql(true), ""),
    t("strip_tracking", t::settings_toggle_strip_tracking, "stripTracking", Home::Sql(true), ""),
    t("privacy_proxy_media", t::settings_toggle_privacy_proxy_media, "proxyMedia", Home::Sql(true), ""),
    t("private_clipboard", t::settings_toggle_private_clipboard, "privateClipboard", Home::Sql(true), ""),
];

/// Status and Activity: Private mode, then each activity's reach, then public music.
pub const PRESENCE: [Toggle; 17] = [
    t("presence_private", t::settings_toggle_presence_private, "presence", Home::Presence, ""),
    t("presence_playing_contacts", t::settings_toggle_presence_playing_contacts, "presence", Home::Presence, ""),
    t("presence_playing_communities", t::settings_toggle_presence_playing_communities, "presence", Home::Presence, ""),
    t("presence_voice_contacts", t::settings_toggle_presence_voice_contacts, "presence", Home::Presence, ""),
    t("presence_voice_communities", t::settings_toggle_presence_voice_communities, "presence", Home::Presence, ""),
    t("presence_dmcall_contacts", t::settings_toggle_presence_dmcall_contacts, "presence", Home::Presence, ""),
    t("presence_dmcall_communities", t::settings_toggle_presence_dmcall_communities, "presence", Home::Presence, ""),
    t("presence_typing_contacts", t::settings_toggle_presence_typing_contacts, "presence", Home::Presence, ""),
    t("presence_typing_communities", t::settings_toggle_presence_typing_communities, "presence", Home::Presence, ""),
    t("presence_recording_contacts", t::settings_toggle_presence_recording_contacts, "presence", Home::Presence, ""),
    t("presence_recording_communities", t::settings_toggle_presence_recording_communities, "presence", Home::Presence, ""),
    t("presence_sending_contacts", t::settings_toggle_presence_sending_contacts, "presence", Home::Presence, ""),
    t("presence_sending_communities", t::settings_toggle_presence_sending_communities, "presence", Home::Presence, ""),
    t("presence_listening_contacts", t::settings_toggle_presence_listening_contacts, "presenceMusic", Home::Presence, ""),
    t("presence_listening_communities", t::settings_toggle_presence_listening_communities, "presenceMusic", Home::Presence, ""),
    t("presence_music_public", t::settings_toggle_presence_music_public, "presenceMusic", Home::Presence, ""),
    t("presence_device", t::settings_toggle_presence_device, "presenceDevice", Home::Presence, ""),
];

/// Each Status and Activity switch as it stands in `c`.
pub fn presence_values(c: &vector_core::presence::Config) -> [(&'static str, bool); 17] {
    let typing = c.typing_reach();
    [
        ("presence_private", c.mode == vector_core::presence::Mode::Private),
        ("presence_playing_contacts", c.act.playing.contacts),
        ("presence_playing_communities", c.act.playing.communities),
        ("presence_voice_contacts", c.act.voice.contacts),
        ("presence_voice_communities", c.act.voice.communities),
        ("presence_dmcall_contacts", c.act.dm_call.contacts),
        ("presence_dmcall_communities", c.act.dm_call.communities),
        ("presence_typing_contacts", typing.contacts),
        ("presence_typing_communities", typing.communities),
        ("presence_recording_contacts", c.act.recording.contacts),
        ("presence_recording_communities", c.act.recording.communities),
        ("presence_sending_contacts", c.act.sending.contacts),
        ("presence_sending_communities", c.act.sending.communities),
        ("presence_listening_contacts", c.act.listening.contacts),
        ("presence_listening_communities", c.act.listening.communities),
        ("presence_music_public", c.music_public),
        ("presence_device", !c.hide_device),
    ]
}

/// Flip one Status and Activity switch in the synced document.
pub fn presence_apply(key: &str, value: bool) -> Result<(), String> {
    if key == "presence_private" {
        let mode = if value { vector_core::presence::Mode::Private } else { vector_core::presence::Mode::Public };
        return vector_core::presence::set_mode(mode);
    }
    use vector_core::presence::config::Reach;
    vector_core::presence::edit(|c| match key {
        "presence_playing_contacts" => c.act.playing.contacts = value,
        "presence_playing_communities" => c.act.playing.communities = value,
        "presence_voice_contacts" => c.act.voice.contacts = value,
        "presence_voice_communities" => c.act.voice.communities = value,
        "presence_dmcall_contacts" => c.act.dm_call.contacts = value,
        "presence_dmcall_communities" => c.act.dm_call.communities = value,
        "presence_typing_contacts" => c.act.typing = Some(Reach { contacts: value, ..c.typing_reach() }),
        "presence_typing_communities" => c.act.typing = Some(Reach { communities: value, ..c.typing_reach() }),
        "presence_recording_contacts" => c.act.recording.contacts = value,
        "presence_recording_communities" => c.act.recording.communities = value,
        "presence_sending_contacts" => c.act.sending.contacts = value,
        "presence_sending_communities" => c.act.sending.communities = value,
        "presence_listening_contacts" => c.act.listening.contacts = value,
        "presence_listening_communities" => c.act.listening.communities = value,
        "presence_music_public" => c.music_public = value,
        "presence_device" => c.hide_device = !value,
        _ => {}
    })
    .map(|_| ())
}

pub const PLAYERS: Toggle = t("players", t::settings_toggle_players, "players", Home::Synced, "");

pub const OTHER: [Toggle; 4] = [
    t("streamer_on", t::settings_toggle_streamer_on, "streamerMode", Home::Synced, ""),
    t("stream_consent", t::settings_toggle_stream_consent, "streamConsent", Home::Profile, ""),
    t("streamer_wallpapers", t::settings_toggle_streamer_wallpapers, "streamerWallpapers", Home::Synced, ""),
    t("advanced", t::settings_toggle_advanced, "advancedMode", Home::Synced, ""),
];

pub const NOTIFY: [Toggle; 2] = [
    t("notif_global_mute", t::settings_toggle_notif_global_mute, "mute", Home::Sql(false), ""),
    t("notif_mute_everyone", t::settings_toggle_notif_mute_everyone, "everyone", Home::Sql(false), ""),
];

pub const STORAGE: [Toggle; 3] = [
    t("auto_download_enabled", t::settings_toggle_auto_download_enabled, "autoDownload", Home::Sql(true), ""),
    t("keep_media", t::settings_toggle_keep_media, "keepMedia", Home::Sql(false), ""),
    t("keep_unencrypted", t::settings_toggle_keep_unencrypted, "keepUnencrypted", Home::Sql(false), ""),
];

/// Android: Vector's public folders show in the gallery (no `.nomedia` marker).
pub const GALLERY: Toggle = t("gallery_shown", t::settings_toggle_gallery, "gallery", Home::Native, "");

pub const CLOCK: Toggle = t("clock_decentralised", t::settings_toggle_clock_decentralised, "clock", Home::Sql(true), "");

/// Closing the window tucks Vector into the system tray instead of quitting.
pub const TRAY: Toggle = t(crate::tray::ENABLED_KEY, t::settings_toggle_minimize_to_tray, "minimizeToTray", Home::Device("true", "false", true), "tray");

/// Vector opens by itself when you sign in to the computer; the operating system holds the answer.
pub const STARTUP: Toggle = t(crate::autostart::KEY, t::settings_toggle_open_at_startup, "openAtStartup", Home::Native, "startup");

pub const AUTO_LOCK_HIDDEN: Toggle = t(crate::autolock::HIDDEN_KEY, t::settings_toggle_auto_lock_hidden, "autoLockHidden", Home::Sql(false), "");

/// Vector's own keyboard for PINs and passwords, and whether it deals its keys out of order.
pub const TYPING: &[Toggle] = &[
    t(crate::keyboard::SECRETS_KEY, t::settings_toggle_keyboard_secrets, "keyboardSecrets", Home::Device("true", "false", false), ""),
    t(crate::keyboard::SHUFFLE_KEY, t::settings_toggle_keyboard_shuffle, "keyboardShuffle", Home::Device("true", "false", false), ""),
];

/// The in-game overlay, everywhere on this computer.
pub const GAME_OVERLAY: Toggle = t("game_overlay_on", t::settings_toggle_game_overlay, "gameOverlay", Home::Overlay, "");

pub fn toggles() -> impl Iterator<Item = &'static Toggle> {
    DISPLAY
        .iter()
        .chain(PRIVACY.iter())
        .chain(PRESENCE.iter())
        .chain(std::iter::once(&PLAYERS))
        .chain(NOTIFY.iter())
        .chain(STORAGE.iter())
        .chain(std::iter::once(&GALLERY))
        .chain(OTHER.iter())
        .chain(std::iter::once(&CLOCK))
        .chain(std::iter::once(&AUTO_LOCK_HIDDEN))
        .chain(TYPING.iter())
        .chain(std::iter::once(&RAIL_HIDDEN))
        .chain(std::iter::once(&TRAY))
        .chain(std::iter::once(&STARTUP))
        .chain(std::iter::once(&GAME_OVERLAY))
        .chain(AUTOPLAY.iter())
}

pub fn toggle_of(key: &str) -> Option<&'static Toggle> {
    toggles().find(|t| t.key == key)
}

/// One explainer per (i): a title and HTML-lite text (`SETTINGS_HELP`, `DISPLAY_EXPLAINERS`).
pub fn help(key: &str) -> Option<(SharedString, String)> {
    let (title, text) = match key {
        "themeDefault" => (t::settings_help_theme_default(), t::settings_help_theme_default_text()),
        "themeCustom" => (t::settings_help_theme_custom(), t::settings_help_theme_custom_text()),
        "themeDevice" => (t::settings_help_theme_device(), t::settings_help_theme_device_text()),
        "themeSync" => (t::settings_help_theme_sync(), t::settings_help_theme_sync_text()),
        "composerColour" => (t::settings_help_composer_colour(), t::settings_help_composer_colour_text()),
        "startMenu" => (t::settings_help_start_menu(), t::settings_help_start_menu_text()),
        "presence" => (t::settings_help_presence(), t::settings_help_presence_text()),
        "presenceMusic" => (t::settings_help_presence_music(), t::settings_help_presence_music_text()),
        "presenceDevice" => (t::settings_help_presence_device(), t::settings_help_presence_device_text()),
        "hideRail" => (t::settings_help_hide_rail(), t::settings_help_hide_rail_text()),
        "imageTypes" => (t::settings_help_image_types(), t::settings_help_image_types_text()),
        "chatBg" => (t::settings_help_chat_bg(), t::settings_help_chat_bg_text()),
        "timeSuggestions" => (t::settings_help_time_suggestions(), t::settings_help_time_suggestions_text()),
        "emoticons" => (t::settings_help_emoticons(), t::settings_help_emoticons_text()),
        "autocorrect" => (t::settings_help_autocorrect(), t::settings_help_autocorrect_text()),
        "sendOnEnter" => (t::settings_help_send_on_enter(), t::settings_help_send_on_enter_text()),
        "floatingPlayer" => (t::settings_help_floating_player(), t::settings_help_floating_player_text()),
        "autoplayGifs" => (t::settings_help_autoplay_gifs(), t::settings_help_autoplay_gifs_text()),
        "autoplayEmoji" => (t::settings_help_autoplay_emoji(), t::settings_help_autoplay_emoji_text()),
        "relays" => (t::settings_help_relays(), t::settings_help_relays_text()),
        "servers" => (t::settings_help_servers(), t::settings_help_servers_text()),
        "mute" => (t::settings_help_mute(), t::settings_help_mute_text()),
        "everyone" => (t::settings_help_everyone(), t::settings_help_everyone_text()),
        "notifPrivacy" => (t::settings_help_notif_privacy(), t::settings_help_notif_privacy_text()),
        "clock" => (t::settings_help_clock(), t::settings_help_clock_text()),
        "keepMedia" => (t::settings_help_keep_media(), t::settings_help_keep_media_text()),
        "perfFrameRate" => (t::settings_help_frame_rate(), t::settings_help_frame_rate_text()),
        "perfPictures" => (t::settings_help_perf_pictures(), t::settings_help_perf_pictures_text()),
        "perfAnimations" => (t::settings_help_perf_animations(), t::settings_help_perf_animations_text()),
        "perfRest" => (t::settings_help_perf_rest(), t::settings_help_perf_rest_text()),
        "perfModels" => (t::settings_help_perf_models(), t::settings_help_perf_models_text()),
        "gallery" => (
            t::settings_help_gallery(),
            t::settings_help_gallery_text(crate::backend::mediaport::public_folder().to_string()),
        ),
        "keepUnencrypted" => (
            t::settings_help_keep_unencrypted(),
            t::settings_help_keep_unencrypted_text(crate::backend::mediaport::public_folder().to_string()),
        ),
        "stripTracking" => (t::settings_help_strip_tracking(), t::settings_help_strip_tracking_text()),
        "typingWords" => (t::settings_help_typing_words(), t::settings_help_typing_words_text()),
        "proxyMedia" => (t::settings_help_proxy_media(), t::settings_help_proxy_media_text()),
        "privateClipboard" => (t::settings_help_private_clipboard(), t::settings_help_private_clipboard_text()),
        "gameOverlay" => (t::settings_help_game_overlay(), t::settings_help_game_overlay_text()),
        "openAtStartup" => (t::settings_help_open_at_startup(), t::settings_help_open_at_startup_text()),
        "minimizeToTray" => (t::settings_help_minimize_to_tray(), t::settings_help_minimize_to_tray_text()),
        "torMultiCircuit" => (t::settings_help_tor_multi_circuit(), t::settings_help_tor_multi_circuit_text()),
        "torExternal" => (t::settings_help_tor_external(), t::settings_help_tor_external_text()),
        "torBridges" => (t::settings_help_tor_bridges(), t::settings_help_tor_bridges_text()),
        "i2pRouter" => (t::settings_help_i2p_router(), t::settings_help_i2p_router_text()),
        "i2pAuth" => (t::settings_help_i2p_auth(), t::settings_help_i2p_auth_text()),
        "i2pIdentity" => (t::settings_help_i2p_identity(), t::settings_help_i2p_identity_text()),
        "i2pOnly" => (t::settings_help_i2p_only(), t::settings_help_i2p_only_text()),
        "i2pOutproxy" => (t::settings_help_i2p_outproxy(), t::settings_help_i2p_outproxy_text()),
        "onionAlias" => (t::settings_help_onion_alias(), t::settings_help_onion_alias_text()),
        "i2pAlias" => (t::settings_help_i2p_alias(), t::settings_help_i2p_alias_text()),
        "transport" => (t::settings_help_transport(), t::settings_help_transport_text()),
        "autoDownload" => (t::settings_help_auto_download(), t::settings_help_auto_download_text()),
        "autoDownloadLimit" => (t::settings_help_auto_download_limit(), t::settings_help_auto_download_limit_text()),
        "videoQuality" => (t::settings_help_video_quality(), t::settings_help_video_quality_text()),
        "clearStorage" => (t::settings_help_clear_storage(), t::settings_help_clear_storage_text()),
        "encryption" => (t::settings_help_encryption(), t::settings_help_encryption_text()),
        "changePin" => (t::settings_help_change_pin(), t::settings_help_change_pin_text()),
        "unlockMethod" => (t::settings_help_unlock_method(), t::settings_help_unlock_method_text()),
        "autoLock" => (t::settings_help_auto_lock(), t::settings_help_auto_lock_text()),
        "autoLockHidden" => (t::settings_help_auto_lock_hidden(), t::settings_help_auto_lock_hidden_text()),
        "keyboardSecrets" => (t::settings_help_keyboard_secrets(), t::settings_help_keyboard_secrets_text()),
        "keyboardShuffle" => (t::settings_help_keyboard_shuffle(), t::settings_help_keyboard_shuffle_text()),
        "lockNow" => (t::settings_help_lock_now(), t::settings_help_lock_now_text()),
        "changePassword" => (t::settings_help_change_password(), t::settings_help_change_password_text()),
        "exportAccount" => (t::settings_help_export_account(), t::settings_help_export_account_text()),
        "transfer" => (t::settings_help_transfer(), t::settings_help_transfer_text()),
        "updates" => (
            t::settings_help_updates(),
            match crate::backend::install::store() {
                Some(store) => t::settings_help_updates_store(store),
                None if crate::backend::install::supported() => t::settings_help_updates_self(),
                None => t::settings_help_updates_text(),
            },
        ),
        "beta" => (t::settings_help_beta(), t::settings_help_beta_text()),
        "auto_update" => (
            t::settings_help_auto_update(),
            if cfg!(target_os = "android") {
                t::settings_help_auto_update_android()
            } else if crate::backend::install::silent() {
                t::settings_help_auto_update_text()
            } else {
                t::settings_help_auto_update_asks()
            },
        ),
        "autoGain" => (t::settings_help_auto_gain(), t::settings_help_auto_gain_text()),
        "echoCancel" => (t::settings_help_echo_cancel(), t::settings_help_echo_cancel_text()),
        "noiseSuppress" => (t::settings_help_noise_suppress(), t::settings_help_noise_suppress_text()),
        "direct" => (t::settings_help_direct(), t::settings_help_direct_text()),
        "streamerMode" => (t::settings_help_streamer_mode(), t::settings_help_streamer_mode_text()),
        "streamConsent" => (t::settings_help_stream_consent(), t::settings_help_stream_consent_text()),
        "streamerWallpapers" => (t::settings_help_streamer_wallpapers(), t::settings_help_streamer_wallpapers_text()),
        "streamerNotif" => (t::settings_help_streamer_notif(), t::settings_help_streamer_notif_text()),
        "players" => (t::settings_help_players(), t::settings_help_players_text()),
        "advancedMode" => (t::settings_help_advanced_mode(), t::settings_help_advanced_mode_text()),
        "crashLog" => (t::settings_help_crash_log(), t::settings_help_crash_log_text()),
        "voiceModel" => (t::settings_help_voice_model(), t::settings_help_voice_model_text()),
        "voiceTranslate" => (t::settings_help_voice_translate(), t::settings_help_voice_translate_text()),
        "voiceTranscribe" => (t::settings_help_voice_transcribe(), t::settings_help_voice_transcribe_text()),
        "battery" => (t::settings_help_battery(), t::settings_help_battery_text()),
        "push" => (t::settings_help_push(), t::settings_help_push_text()),
        "logout" => (t::settings_help_logout(), t::settings_help_logout_text()),
        "webPreviews" => {
            // Off Clearnet every preview fetch rides the chosen network, or fails closed.
            use vector_core::transport::{Kind, prefs, supported};
            let kind = prefs::live()
                .kind()
                .filter(|k| *k != Kind::Clearnet)
                .map(Kind::label);
            let rest = match kind {
                Some(label) => t::settings_help_web_previews_routed(label),
                None => {
                    let others: Vec<&str> = supported().into_iter().filter(|k| *k != Kind::Clearnet).map(Kind::label).collect();
                    match others.split_first() {
                        None => t::settings_help_web_previews_exposed(),
                        Some((first, rest)) => {
                            let either = rest.iter().fold(first.to_string(), |a, b| t::either(&a, *b).to_string());
                            t::settings_help_web_previews_exposed_networks(either)
                        }
                    }
                }
            };
            (t::settings_help_web_previews(), format!("{}<br><br>{rest}", t::settings_help_web_previews_text()).into())
        }
        _ => return None,
    };
    Some((title, text.to_string()))
}

pub struct Theme {
    pub value: &'static str,
    pub label: &'static str,
    /// The swatch's stops, top to bottom; Vector wears its logo instead.
    swatch: &'static [u32],
}

pub const THEMES: [Theme; 7] = [
    Theme {
        value: "vector",
        label: "Vector", // i18n-exempt: a theme is named, not described
        swatch: &[],
    },
    Theme {
        value: "pivx",
        label: "Keep it Purple", // i18n-exempt: a theme is named, not described
        swatch: &[0x560ec4, 0x1c0244],
    },
    Theme {
        value: "satoshi",
        label: "サトシ", // i18n-exempt: a theme is named, not described
        swatch: &[0xe5953c, 0xae712c],
    },
    Theme {
        value: "chatstr",
        label: "Chatstr", // i18n-exempt: a theme is named, not described
        swatch: &[0xb949cd, 0x5949db],
    },
    Theme {
        value: "gifverse",
        label: "Cosmic", // i18n-exempt: a theme is named, not described
        swatch: &[0xeab1d3, 0xf0febd],
    },
    Theme {
        value: "monero",
        label: "XMR", // i18n-exempt: a theme is named, not described
        swatch: &[0xed702d, 0xed702d],
    },
    Theme {
        value: "cyberpunk",
        label: "Neon", // i18n-exempt: a theme is named, not described
        swatch: &[0x8bf2f0, 0xe46aad],
    },
];

pub struct Settings {
    pub cat: &'static str,
    /// The fastest rate of the screen Settings opened on.
    pub screen_hz: u32,
    /// Which of the Keybinds page's tabs is open.
    pub tab: &'static str,
    /// The chat box itself, under the composer's settings, to try them in.
    pub composer_demo: gpui::AnyView,
    pub search: Entity<TextInput>,
    pub scroll: ScrollHandle,
    pub offers: Offers,
    pub look: crate::appearance::Look,
    /// The look is shared by every device of the account.
    pub sync_theme: bool,
    /// The dropdown open, by its id.
    pub open_select: Option<&'static str>,
    /// Every toggle's value, by its key.
    pub on: std::collections::HashMap<&'static str, bool>,
    /// Toggles flipped while open: only those slide.
    pub flipped: HashSet<&'static str>,
    /// What notifications also hide while streaming, and the base privacy that already hides.
    pub streamer_notif: String,
    pub notif_privacy: String,
    /// Auto-lock's timeout in minutes, "0" for Off.
    pub auto_lock: String,
    /// `notif_sound` as stored: default, techno, none, or `custom:<path>`.
    pub notif_sound: String,
    /// Custom is chosen but no file is picked yet.
    pub sound_custom: bool,
    /// Bytes by type, once reported.
    pub storage: Option<HashMap<String, u64>>,
    pub donut: Donut,
    /// The auto-download size limit, in bytes.
    pub auto_limit: u64,
    /// `video_quality`; the row shows only where an encoder is.
    pub video_quality: String,
    pub clearing: bool,
    /// Kept files moving, as "N of M", and whether out to plain files.
    pub moving: Option<(String, bool)>,
    pub relays: Option<Vec<crate::backend::network::RelayRow>>,
    pub servers: Option<Vec<vector_core::blossom_servers::BlossomServerInfo>>,
    pub clock: Option<vector_core::clock::Status>,
    pub dialog: Option<crate::netdialog::NetDialog>,
    /// The credential Local Encryption uses: `pin`, `password` or `biometric`.
    pub sec_kind: String,
    /// The phone can unlock with its fingerprint or screen lock.
    pub bio_supported: bool,
    /// A remote-signer account: the signer's npub and its connection state.
    pub signer: Option<(String, &'static str)>,
    /// That signer is an app on this phone (NIP-55), not one reached over relays.
    pub signer_offline: bool,
    /// What that signer needs from the person.
    pub signer_needs: Option<gpui::SharedString>,
    /// The fold over Private Keys.
    pub sec_advanced: bool,
    /// The release check, mirrored from the app's own.
    pub updates: Updates,
    /// Calls: the devices and switches once read, the test's state.
    pub audio: Option<AudioView>,
    /// A phone's Run in Background, where there is one.
    pub battery: Option<Battery>,
    /// Notify When Closed, where this phone can receive a push.
    pub push: Option<crate::backend::push::Push>,
    /// Each slider's track, from its last paint, and the one being dragged.
    pub sliders: Rc<std::cell::RefCell<HashMap<&'static str, gpui::Bounds<gpui::Pixels>>>>,
    pub dragging: Rc<std::cell::Cell<Option<&'static str>>>,
    /// Blocked users, once loaded.
    pub blocked: Option<Vec<Blocked>>,
    /// Voice: the models and switches once read.
    pub voice: Option<VoiceView>,
    /// Anchors whose NEW pill has been seen.
    pub seen: HashSet<String>,
    /// The anchor a nav click scrolled to, until the reader scrolls.
    pub jumped: Option<&'static str>,
    pub net: crate::routing::Routing,
    /// How each listed relay and server is reached on the network in use.
    pub book: crate::routes::RouteBook,
    /// Laid out for a phone: one card of categories that fold open.
    pub slim: bool,
    pub slim_open: Option<&'static str>,
    /// Categories a search matched that the reader folded shut.
    pub slim_shut: Vec<&'static str>,
    pub slim_scroll: ScrollHandle,
    /// The window is 600px or less: paired controls stack.
    pub narrow: bool,
    /// 520px or less: hero cards stack.
    pub phone: bool,
    pub slim_geo: Rc<std::cell::RefCell<SlimGeo>>,
    pub langs: LangView,
    pub translate: TranslateView,
    pub keys: Rc<std::cell::RefCell<crate::keybinds::Keymap>>,
    /// The Keybinds section's own filter field.
    pub key_filter: Entity<TextInput>,
    /// The controller part of the Keybinds page, which draws itself.
    pub pad_panel: gpui::AnyView,
    /// The language list's search field.
    pub lang_filter: Entity<TextInput>,
    /// The overlay's game list's search field, and what is in it.
    pub overlay_filter: Entity<TextInput>,
    /// The account's perk tier, which decides the words it may show for typing.
    pub typing_tier: u8,
    pub typing_says: String,
    /// Our own name, for how others see the words.
    pub typing_name: String,
    pub typing_own: Entity<TextInput>,
    /// What that field holds.
    pub typing_own_text: String,
    pub overlay_query: String,
    /// Steam games installed here, by overlay key and name, once read.
    pub overlay_steam: Vec<(String, String)>,
    /// Each listed game's icon on disk, by its overlay key: looked up once, as the list loads.
    pub overlay_art: std::collections::HashMap<String, std::path::PathBuf>,
}

/// The Message Translation section's own state; the rest is read from the models folder.
/// The app holds the live copy, so a download outlives the Settings page it started on.
#[derive(Clone, Default)]
pub struct TranslateView {
    /// A language being added, and how far, 0 to 1000.
    pub busy: Option<(&'static str, std::sync::Arc<std::sync::atomic::AtomicU32>)>,
    /// Why the last one failed.
    pub failed: Option<String>,
    /// Hy's model on its way, 0 to 1000; at 1000 the device is being measured.
    pub hy_busy: Option<std::sync::Arc<std::sync::atomic::AtomicU32>>,
    pub hy_failed: Option<String>,
    /// The same for the Highest Quality model.
    pub best_busy: Option<std::sync::Arc<std::sync::atomic::AtomicU32>>,
    pub best_failed: Option<String>,
}

/// The Language section's own state; the list itself is the index and the installed packs.
#[derive(Default)]
pub struct LangView {
    /// The list of languages is open under the current one.
    pub open: bool,
    /// The list's search text.
    pub filter: String,
    pub checking: bool,
    pub error: Option<String>,
    /// The language downloading, and how far, 0 to 1000.
    pub busy: Option<(String, std::sync::Arc<std::sync::atomic::AtomicU32>)>,
    /// A download that failed: its tag and why.
    pub failed: Option<(String, String)>,
}

/// Where the phone list's rows and open bodies landed last frame, so a fold can hold the
/// tapped row still and then lift it to show its settings.
#[derive(Default)]
pub struct SlimGeo {
    pub rows: HashMap<&'static str, gpui::Bounds<gpui::Pixels>>,
    pub bodies: HashMap<&'static str, f32>,
    /// A category just opened: lift it once its body has a height.
    pub follow: Option<&'static str>,
    /// `(start, offset y at start, distance)` of the lift under way.
    pub glide: Option<(web_time::Instant, f32, f32)>,
}

impl SlimGeo {
    /// `hold` + `follow`: 320ms, cubic ease-out.
    pub fn step(&mut self, scroll: &ScrollHandle) -> bool {
        let Some((t0, from, by)) = self.glide else { return false };
        let t = (t0.elapsed().as_secs_f32() / 0.32).min(1.);
        let e = 1. - (1. - t).powi(3);
        let x = scroll.offset().x;
        scroll.set_offset(gpui::point(x, px(from - by * e)));
        if t >= 1. {
            self.glide = None;
        }
        t < 1.
    }
}

/// The chart's pointer state: a slice previewed, one picked, a Delete running.
#[derive(Default)]
pub struct Donut {
    pub hover: Option<usize>,
    pub picked: Option<usize>,
    pub busy: bool,
    /// Where it last painted, for hit-testing by angle.
    pub bounds: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// When the slices first drew, for `storage-slice-in`.
    pub since: Rc<std::cell::Cell<Option<web_time::Instant>>>,
}

pub struct Blocked {
    pub npub: String,
    pub name: String,
    /// The name is a streamer veil, not one to qualify with the key.
    pub veiled: bool,
    pub avatar: Option<std::path::PathBuf>,
}

pub enum Act {
    /// Turn one game's overlay on (`true`) or off: its key and name.
    OverlayGame(String, String, bool),
    AddProgram,
    RemoveProgram(String),
    RenameProgram(String),
    /// Copy the Vector link to `category/anchor`.
    CopyPlace(&'static str, &'static str),
    Category(&'static str),
    /// A phone's category row: fold it open or shut.
    Fold(&'static str),
    Anchor(&'static str, &'static str),
    Toggle(&'static str, bool),
    /// Cut everyone off from this account's presence and grant the audience again.
    Help(&'static str),
    /// Vector's ground, light to black.
    ThemeVariant(&'static str),
    ComposerColour(&'static str),
    /// Follow the device's light or dark mode.
    ThemeDevice(bool),
    ThemeSync(bool),
    /// Open or close a dropdown.
    Select(&'static str),
    Pick(&'static str, &'static str),
    Unblock(String),
    CopyLogs,
    CopyGrant(String),
    /// Test builds: Performance's two buttons.
    PerfBench,
    PerfSession,
    /// Android test builds: try, keep or drop drawing into hardware buffers.
    PerfHandoff,
    /// Android test builds: the steady-pace switch.
    PerfSteady,
    Logout,
    AddRelay,
    AddServer,
    OpenRelay(String),
    OpenServer(String),
    DonutHover(Option<usize>),
    DonutPick(usize),
    DonutDelete,
    ClearStorage,
    PreviewSound,
    PickSound,
    ClearSound,
    ChangeCredential,
    SwitchUnlock,
    ShowKeys,
    LockNow,
    Reauthorize,
    Transfer,
    SecAdvanced,
    CheckUpdates,
    RestartUpdate,
    OverRestart(bool),
    Beta(bool),
    AutoUpdate(bool),
    /// `mic` or `speaker`, 0..1, while a slider moves.
    Volume(&'static str, f32),
    /// A voice processing switch: `autoGain`, `echoCancel` or `noiseSuppress`.
    AudioSwitch(&'static str, bool),
    Direct(bool),
    /// Run in Background, and the warning that the phone may still stop it.
    Background(bool),
    BatteryWarning,
    Push(bool),
    MicTest,
    /// `input` or `output`; None is the system default.
    Device(&'static str, Option<String>),
    Link(&'static str),
    /// Voice: fetch the chosen model, stop fetching it, or delete it.
    VoiceDownload,
    VoiceCancel,
    VoiceDelete,
    VoiceDeleteLanguage(&'static str),
    VoiceDeleteHelper,
    VoiceGetHelper,
    ClearSearch,
    /// The reader scrolled the page: the spy takes over from a jump.
    Scrolled,
    Net(crate::routing::NetAct),
    /// Switch to a language, downloading it first when it isn't here yet.
    Language(String),
    LanguagesRetry,
    /// Opens or closes the list of languages.
    LanguageList,
    HelpTranslate,
    /// Remove a language's translation models.
    TranslateRemove(&'static str),
    /// Fetch Hy-MT3, or remove it.
    TranslateHyGet,
    TranslateHyRemove,
    /// Fetch the Highest Quality model, remove it, or switch it on or off.
    TranslateHyBestGet,
    TranslateHyBestRemove,
    TranslateHyBest(bool),
    Key(KeyAct),
    /// Hy-MT3 (true) or Firefox Translations does the translating; the other only stands in.
    TranslateEngine(bool),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
pub struct Battery {
    pub enabled: bool,
    /// On, but the phone may still stop the service to save battery.
    pub warning: bool,
    /// Away at the system's battery dialog, and what its answer is for.
    pub asked: Option<BatteryAsk>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub enum BatteryAsk {
    Enable,
    Warning,
}

impl Battery {
    #[cfg(target_os = "android")]
    pub fn read() -> Option<Self> {
        let enabled = crate::android::background_enabled();
        Some(Self { enabled, warning: enabled && !crate::android::battery_exempt(), asked: None })
    }

    #[cfg(not(target_os = "android"))]
    pub fn read() -> Option<Self> {
        None
    }
}

fn click(
    on: &OnAct,
    act: impl Fn() -> Act + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(act(), w, cx)
}

impl Settings {
    /// The release line NEW pills belong to.
    fn line() -> &'static str {
        let v = env!("CARGO_PKG_VERSION");
        let mut parts = v.splitn(3, '.');
        let (major, minor) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        &v[..major.len() + 1 + minor.len()]
    }

    /// Ids flagged NEW: at most three, past which the pill stops meaning "look here".
    pub fn fresh_ids(&self, cats: &[Category]) -> Vec<&'static str> {
        let line = Self::line();
        cats.iter()
            .flat_map(|c| &c.anchors)
            .filter(|a| a.since == Some(line) && !self.seen.contains(a.id))
            .take(3)
            .map(|a| a.id)
            .collect()
    }

    /// The block being read: the last whose top has passed the pane's midline, or the last of
    /// all once the scroll bottoms out, however short its block.
    pub fn active_anchor(&self, cat: &Category) -> &'static str {
        if cat.tabbed() {
            return self.tab;
        }
        if let Some(j) = self.jumped {
            return j;
        }
        let last = cat.anchors.len().saturating_sub(1);
        let h = &self.scroll;
        let (view, y) = (h.bounds(), -h.offset().y);
        let mid = view.top() + y + view.size.height / 2.;
        let mut at = (0..=last).take_while(|&i| h.bounds_for_item(i).is_some_and(|b| b.top() <= mid)).last().unwrap_or(0);
        let max = h.max_offset().y;
        if max > px(0.) && y >= max - px(2.) {
            at = last;
        }
        cat.anchors.get(at).map(|a| a.id).unwrap_or("")
    }
}

fn click_wheel(on: &OnAct) -> impl Fn(&gpui::ScrollEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(Act::Scrolled, w, cx)
}

/// The `.neon-toggle` switch.
pub fn toggle(
    id: impl Into<SharedString>,
    on: bool,
    slide: bool,
    click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let id = id.into();
    let knob = |x: f32, white: bool| {
        div()
            .absolute()
            .top(px(2.))
            .left(px(2. + x))
            .size(px(20.))
            .rounded_full()
            // Black shades to paper, so the knob stays white on a light ground.
            .bg(if crate::theme::on_paper() { c(0x030303) } else if white { c(crate::theme::TOGGLE_KNOB) } else { c(0x333333) })
            .shadow(vec![gpui::BoxShadow {
                color: ca(0, 0, 0, 0.4),
                offset: gpui::point(px(0.), px(1.)),
                blur_radius: px(3.),
                spread_radius: px(0.),
                inset: false,
            }])
    };
    let track = div()
        .id(SharedString::from(format!("{id}-switch")))
        .role(gpui::Role::Switch)
        .aria_toggled(on.into())
        .relative()
        .w(px(50.))
        .h(px(24.))
        .flex_shrink_0()
        .rounded(px(12.))
        .cursor_pointer()
        // Rows that flip on a click of their own hold this switch: one press is one flip.
        .on_click(move |e, w, cx| {
            cx.stop_propagation();
            click(e, w, cx);
        })
        .bg(if on {
            gpui::linear_gradient(
                90.,
                gpui::linear_color_stop(c(crate::theme::TOGGLE_FROM), 0.),
                gpui::linear_color_stop(c(crate::theme::TOGGLE_TO), 1.),
            )
        } else {
            c(if crate::theme::on_paper() { 0x3a3a3a } else { 0x1a1a1a }).into()
        });
    if !slide {
        return track
            .child(knob(if on { 26. } else { 0. }, on))
            .into_any_element();
    }
    track
        .child(
            knob(0., on).with_animation(
                SharedString::from(format!("{id}-{on}")),
                gpui::Animation::new(std::time::Duration::from_millis(300))
                    .with_easing(crate::kit::bezier(0.25, 0.1, 0.25, 1.)),
                move |d, t| d.left(px(2. + 26. * if on { t } else { 1. - t })),
            ),
        )
        .into_any_element()
}

/// The (i) explainer, which only ever opens its popup.
pub fn info(
    id: impl Into<SharedString>,
    click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .aria_label(t::settings_more_info())
        .size(px(16.))
        .flex_shrink_0()
        .cursor_pointer()
        .on_click(click)
        .child(
            svg()
                .path("icons/info.svg")
                .size_full()
                .text_color(c(0xffffff))
                .opacity(0.5),
        )
}

/// `.toggle-container` in a settings page: a 16px label, its explainer, the switch flush right.
pub fn toggle_row(
    id: &str,
    label: impl Into<SharedString>,
    explain: Option<Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>>,
    switch: AnyElement,
    grouped: bool,
) -> impl IntoElement {
    let label = label.into();
    let mut name = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(16.))
        .line_height(px(19.))
        .text_color(c(0xffffff))
        .min_w_0()
        .flex_shrink(1.)
        .child(div().min_w_0().flex_shrink(1.).child(label.clone()));
    if let Some(explain) = explain {
        name = name.child(info(SharedString::from(format!("{id}-info")), explain).aria_label(t::settings_about(&label)));
    }
    div()
        .min_h(px(36.))
        .mb(px(if grouped { 5. } else { 10. }))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(name)
        .child(div().flex_none().child(switch))
}

/// `.st-group.section-label`. Its 36px top margin collapses with the 5px under the row above.
/// A Display switch group's heading, by its id.
fn group_name(id: &str) -> SharedString {
    match id {
        "navigation" => t::settings_group_navigation(),
        "chat" => t::settings_group_chat(),
        "composer" => t::settings_group_composer(),
        "media" => t::settings_group_media(),
        "chat-list" => t::settings_group_chat_list(),
        "tray" => t::settings_group_tray(),
        "startup" => t::settings_group_startup(),
        "autoplay" => t::settings_group_autoplay(),
        "text-size" => t::settings_group_text_size(),
        _ => SharedString::default(),
    }
}

fn group_label(text: &str, first: bool) -> impl IntoElement {
    div()
        .mt(px(if first { 0. } else { 31. }))
        .mb(px(7.))
        .h(px(14.))
        .flex()
        .text_size(px(11.))
        .line_height(px(14.))
        .font_weight(FontWeight::BOLD)
        .text_color(c(0x8a8a8a))
        .child(crate::kit::spaced(text.to_uppercase(), 11. * 0.09))
}

/// A theme's swatch (or Vector's mark) at `size`.
fn swatch(t: &Theme, size: f32) -> AnyElement {
    if t.swatch.is_empty() {
        return img("icons/vector-mark.svg")
            .size(px(size))
            .flex_shrink_0()
            .into_any_element();
    }
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .bg(gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(c(t.swatch[0]), 0.),
            gpui::linear_color_stop(c(t.swatch[1]), 1.),
        ))
        .into_any_element()
}

/// The theme picker: a `.vselect` whose rows wear each theme's swatch.
fn theme_picker(s: &Settings, on: &OnAct) -> AnyElement {
    let choices: Vec<crate::kit::Choice> = THEMES.iter().map(|t| crate::kit::Choice { value: t.value, label: t.label }).collect();
    let lead = |v: &'static str| {
        let t = THEMES.iter().find(|t| t.value == v).unwrap_or(&THEMES[0]);
        div().size(px(18.)).flex_shrink_0().flex().items_center().justify_center().child(swatch(t, 16.)).into_any_element()
    };
    let look = crate::kit::SelectLook { lead: Some(std::rc::Rc::new(lead)), check: ACCENT, priority: 2, ..Default::default() };
    let (toggle, pick) = (on.clone(), on.clone());
    pick_box(natural(&choices, 16., true, 230.), crate::kit::select_look(
        "theme-picker",
        f32::INFINITY,
        16.,
        &choices,
        &[],
        &s.look.theme,
        s.open_select == Some("theme"),
        look,
        move |w, cx| toggle(Act::Select("theme"), w, cx),
        move |v, w, cx| pick(Act::Pick("theme", v), w, cx),
    ))
    .into_any_element()
}

/// A setting's name with its (i), and a line under it when it needs one.
fn explained(label: SharedString, help: &'static str, note: Option<SharedString>, on: &OnAct) -> gpui::Div {
    let name = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(16.))
        .line_height(px(19.))
        .text_color(c(0xffffff))
        .child(label.clone())
        .child(info(SharedString::from(format!("{help}-info")), click(on, move || Act::Help(help))).aria_label(t::settings_about(&label)));
    div().flex().flex_col().gap(px(2.)).child(name).when_some(note, |d, n| {
        d.child(div().text_size(px(12.)).line_height(px(15.)).text_color(c(0x6f6f6f)).child(n))
    })
}

/// A square of colour to choose, ringed when chosen.
fn colour_chip(id: SharedString, label: SharedString, colour: u32, true_colour: bool, chosen: bool, pick: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static) -> impl IntoElement {
    let face = div().size(px(20.)).rounded(px(5.)).bg(c(colour));
    let face = if true_colour { crate::kit::true_colors(face).into_any_element() } else { face.into_any_element() };
    div()
        .id(id)
        .aria_label(label.clone())
        .tooltip(crate::kit::tooltip(label))
        .size(px(28.))
        .flex_shrink_0()
        .rounded(px(8.))
        .border_2()
        .border_color(if chosen { c(PRIMARY) } else { white_a(0.1) })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(pick)
        .child(face)
}

fn variant_name(id: &str) -> SharedString {
    match id {
        "light" => t::settings_theme_light(),
        "grey" => t::settings_theme_grey(),
        "slate" => t::settings_theme_slate(),
        "charcoal" => t::settings_theme_charcoal(),
        "pitch" => t::settings_theme_pitch(),
        _ => t::settings_theme_black(),
    }
}

/// How strongly each neutral stands out, which holds on every ground.
fn composer_name(id: &str) -> SharedString {
    match id {
        "green" => t::settings_composer_colour_green(),
        "white" => t::settings_composer_colour_strong(),
        "grey" => t::settings_composer_colour_medium(),
        "slate" => t::settings_composer_colour_soft(),
        "charcoal" => t::settings_composer_colour_faint(),
        _ => t::settings_composer_colour_none(),
    }
}

/// `Default Theme`, `Custom Theme`, the device's mode and sharing across devices.
fn theme_rows(s: &Settings, on: &OnAct) -> AnyElement {
    let look = &s.look;
    let custom = look.theme != "vector";
    let chips = crate::appearance::VARIANTS.iter().map(|(id, swatch, _)| {
        let chosen = !custom && !look.device && look.variant == *id;
        colour_chip(
            format!("theme-variant-{id}").into(),
            variant_name(id),
            *swatch,
            true,
            chosen,
            click(on, move || Act::ThemeVariant(id)),
        )
    });
    let device = toggle("tg-theme-device", look.device, s.flipped.contains("theme_device"), {
        let value = look.device;
        click(on, move || Act::ThemeDevice(!value))
    });
    let sync = toggle("tg-theme-sync", s.sync_theme, s.flipped.contains("theme_sync"), {
        let value = s.sync_theme;
        click(on, move || Act::ThemeSync(!value))
    });
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .mb(px(5.))
        .child(fit(
            explained(t::settings_theme_default(), "themeDefault", None, on),
            div().flex().flex_shrink_0().gap(px(8.)).children(chips),
        ))
        .child(fit(
            explained(t::settings_theme_custom(), "themeCustom", Some(t::settings_theme_custom_note()), on),
            theme_picker(s, on),
        ))
        .child(fit(explained(t::settings_theme_device(), "themeDevice", None, on), device))
        .child(fit(explained(t::settings_theme_sync(), "themeSync", None, on), sync))
        .into_any_element()
}

fn composer_row(s: &Settings, on: &OnAct) -> AnyElement {
    let chips = crate::theme::COMPOSERS.iter().map(|(id, colour)| {
        colour_chip(
            format!("composer-colour-{id}").into(),
            composer_name(id),
            *colour,
            *id == "green",
            s.look.composer == *id,
            click(on, move || Act::ComposerColour(id)),
        )
    });
    fit(
        explained(t::settings_composer_colour(), "composerColour", None, on),
        div().flex().flex_shrink_0().gap(px(6.)).children(chips),
    )
    .mb(px(10.))
    .into_any_element()
}

/// A row for the toggle `key`, grouped or not.
fn row(s: &Settings, key: &'static str, on: &OnAct, grouped: bool) -> AnyElement {
    let Some(t) = toggle_of(key) else {
        return div().into_any_element();
    };
    let value = s.on.get(key).copied().unwrap_or(false);
    let help = t.help;
    let switch = toggle(
        SharedString::from(format!("tg-{key}")),
        value,
        s.flipped.contains(key),
        click(on, move || Act::Toggle(key, !value)),
    );
    toggle_row(
        key,
        (t.label)(),
        Some(Box::new(click(on, move || Act::Help(help)))),
        switch,
        grouped,
    )
    .into_any_element()
}

/// A language the section lists: built in, downloaded, or in the index to download.
pub struct LangRow {
    pub tag: String,
    pub name: String,
    pub english_name: String,
    pub coverage: u32,
    /// Bytes to download; `None` once it is here.
    pub size: Option<u64>,
}

/// English (UK) first, then every other language by its own name.
pub fn lang_rows() -> Vec<LangRow> {
    let mut rows: Vec<LangRow> = vector_i18n::languages()
        .into_iter()
        .map(|l| LangRow { tag: l.tag, name: l.name, english_name: l.english_name, coverage: l.coverage, size: None })
        .collect();
    if let Some(index) = crate::backend::langpacks::index() {
        for e in index.usable() {
            match rows.iter_mut().find(|r| r.tag == e.tag) {
                Some(r) if r.english_name.is_empty() => r.english_name = e.english_name.clone(),
                Some(_) => {}
                None => rows.push(LangRow {
                    tag: e.tag.clone(),
                    name: e.name.clone(),
                    english_name: e.english_name.clone(),
                    coverage: e.coverage,
                    size: Some(e.size),
                }),
            }
        }
    }
    rows[1..].sort_by_key(|r| r.name.to_lowercase());
    rows
}

fn spinner(id: &'static str) -> impl IntoElement {
    svg()
        .path("icons/loading.svg")
        .size(px(16.))
        .flex_shrink_0()
        .text_color(c(PRIMARY))
        .with_animation(id, gpui::Animation::new(std::time::Duration::from_millis(800)).repeat(), |s, t| {
            s.with_transformation(gpui::Transformation::rotate(gpui::percentage(t)))
        })
}

fn language_block(s: &Settings, on: &OnAct) -> AnyElement {
    let active = vector_i18n::language();
    let l = &s.langs;
    let mut list = div().flex().flex_col().gap(px(2.));
    let all = lang_rows();
    let needle = l.filter.trim().to_lowercase();
    let mut rows: Vec<LangRow> = if !l.open {
        all.into_iter().filter(|r| r.tag == active).collect()
    } else {
        all.into_iter()
            .filter(|r| needle.is_empty() || r.name.to_lowercase().contains(&needle) || r.english_name.to_lowercase().contains(&needle) || r.tag.to_lowercase().contains(&needle))
            .collect()
    };
    // The built-in languages lead, then the installed ones, then the downloads.
    let built_in = |tag: &str| tag == vector_i18n::BUILT_IN || crate::lang::is_built_in(tag);
    if l.open {
        rows.sort_by_key(|r| (r.tag != vector_i18n::BUILT_IN, !built_in(&r.tag), r.size.is_some()));
    }
    let none = l.open && rows.is_empty();
    for row in rows {
        let is_active = row.tag == active;
        let busy = l.busy.as_ref().filter(|(t, _)| *t == row.tag).map(|(_, p)| p.load(std::sync::atomic::Ordering::Relaxed).min(1000));
        // A name English writes the same way isn't repeated under itself.
        let english = Some(&row.english_name).filter(|e| !e.is_empty() && **e != row.name);
        let size = row.size.map(|n| crate::media::format_bytes_with(n as f64, 0, false));
        let detail: SharedString = if let Some(p) = busy {
            t::language_downloading(p / 10)
        } else if built_in(&row.tag) {
            t::language_built_in()
        } else {
            match (english, size) {
                (Some(e), Some(size)) => t::language_detail(row.coverage, e.as_str(), size),
                (Some(e), None) => t::language_detail_installed(row.coverage, e.as_str()),
                (None, Some(size)) => t::language_detail_unnamed(row.coverage, size),
                (None, None) => t::language_detail_coverage(row.coverage),
            }
        };
        let lacks = crate::fontcheck::cached(&row.name).flatten();
        let trailing: AnyElement = if let Some(p) = busy {
            div()
                .w(px(64.))
                .h(px(4.))
                .flex_shrink_0()
                .rounded_full()
                .bg(white_a(0.1))
                .child(div().h_full().rounded_full().bg(c(ACCENT)).w(px(64. * p as f32 / 1000.)))
                .into_any_element()
        } else if is_active && !l.open {
            div()
                .h(px(32.))
                .px(px(14.))
                .flex()
                .items_center()
                .rounded(px(6.))
                .border_1()
                .border_color(c(0x333333))
                .bg(c(0x262626))
                .text_size(px(12.))
                .text_color(c(0xffffff))
                .child(t::language_change())
                .into_any_element()
        } else if is_active {
            svg().path("icons/check.svg").size(px(18.)).flex_shrink_0().text_color(c(ACCENT)).into_any_element()
        } else if row.size.is_some() {
            svg().path("icons/download.svg").size(px(18.)).flex_shrink_0().text_color(c(0x8a8a8a)).into_any_element()
        } else {
            div().into_any_element()
        };
        let tag = row.tag.clone();
        let toggles = is_active && !l.open;
        list = list.child(
            div()
                .id(SharedString::from(format!("lang-{}", row.tag)))
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(12.))
                .py(px(9.))
                .rounded(px(8.))
                .when(is_active, |d| d.bg(c(0x1b1b1b)))
                .when(!is_active || toggles, |d| d.hover(|d| d.bg(c(0x151515))).cursor_pointer())
                .on_click(click(on, move || if toggles { Act::LanguageList } else { Act::Language(tag.clone()) }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(div().text_size(px(16.)).line_height(px(19.)).text_color(c(0xffffff)).child(row.name))
                        .child(div().text_size(px(13.)).line_height(px(16.)).text_color(c(0x8a8a8a)).child(detail))
                        .children(lacks.map(|m| {
                            div()
                                .mt(px(2.))
                                .flex()
                                .items_start()
                                .gap(px(8.))
                                .text_size(px(13.))
                                .line_height(px(17.))
                                .text_color(c(0xb2b2b2))
                                .child(div().size(px(7.)).mt(px(5.)).rounded_full().flex_shrink_0().bg(c(0xFCA559)))
                                .child(div().flex_1().min_w_0().child(t::language_fonts_missing(m.package)))
                        })),
                )
                .child(trailing),
        );
    }
    let warn = |text: SharedString| {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_color(c(0xb2b2b2))
            .child(div().size(px(7.)).rounded_full().flex_shrink_0().bg(c(0xFCA559)))
            .child(div().flex_1().min_w_0().child(text))
    };
    let status: Option<AnyElement> = if l.checking {
        Some(div().flex().items_center().gap(px(8.)).text_color(c(0xb2b2b2)).child(spinner("lang-check")).child(div().flex_1().min_w_0().child(t::language_checking())).into_any_element())
    } else if let Some(e) = &l.error {
        Some(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(warn(t::language_check_failed(e.as_str())).flex_1().min_w_0())
                .child(small_button("lang-retry", t::language_retry(), || Act::LanguagesRetry, on))
                .into_any_element(),
        )
    } else {
        l.failed.as_ref().map(|(_, e)| warn(t::language_download_failed(e.as_str())).into_any_element())
    };
    let search = l.open.then(|| {
        div()
            .mb(px(10.))
            .h(px(34.))
            .px(px(12.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .bg(c(0x141414))
            .border_1()
            .border_color(c(0x262626))
            .child(s.lang_filter.clone())
    });
    let list = if l.open {
        div()
            .id("lang-scroll")
            .max_h(px(420.))
            .overflow_y_scroll()
            .child(list.children(none.then(|| div().px(px(12.)).py(px(9.)).text_size(px(14.)).text_color(c(0x8a8a8a)).child(t::language_search_none()))))
            .into_any_element()
    } else {
        list.into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .children(search)
        .child(list)
        .children(status.map(|st| div().mt(px(12.)).text_size(px(14.)).line_height(px(20.)).child(st)))
        .child(
            div()
                .id("lang-help-translate")
                .mt(px(16.))
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(14.))
                .text_color(c(PRIMARY))
                .cursor_pointer()
                .hover(|d| d.text_color(c(ACCENT)))
                .on_click(click(on, || Act::HelpTranslate))
                .child(svg().path("icons/globe.svg").size(px(16.)).flex_shrink_0().text_color(c(PRIMARY)))
                .child(div().min_w_0().child(t::language_help_translate())),
        )
        .into_any_element()
}

fn translation_block(s: &Settings, on: &OnAct) -> AnyElement {
    use crate::backend::translate as tr;
    if tr::store().is_none() {
        return div().text_size(px(14.)).text_color(c(0x8a8a8a)).child(t::translate_unsaved()).into_any_element();
    }
    let to = tr::target();
    let size = |n: u64| crate::media::format_bytes_with(n as f64, 0, false);
    let into = crate::kit::choices(if tr::hy_on() { "translate-into-hy" } else { "translate-into" }, || {
        tr::by_name(tr::targets()).into_iter().map(|(label, l)| crate::kit::Choice { value: l, label: crate::kit::interned(&label) }).collect()
    });
    let mut col = div()
        .flex()
        .flex_col()
        .child(div().mb(px(14.)).text_size(px(14.)).line_height(px(20.)).text_color(c(0xb2b2b2)).child(t::settings_translate_intro()))
        .child(line("translate-into", t::settings_translate_into(), None, dropdown("translate-into", into, &to, s, on), on));

    let typical = vector_translate::catalog::direction("de", "en", tr::phone()).map_or(0, |d| d.size());
    #[cfg(hy)]
    let (hy_shown, hy_chosen, hy_recommended) = (
        tr::hy_offered(),
        tr::hy_chosen() && tr::hy_on(),
        tr::hy_fit() == Some(vector_translate::hy::Fit::Recommended),
    );
    #[cfg(not(hy))]
    let (hy_shown, hy_chosen, hy_recommended) = (false, false, false);
    col = col.child(group_label(&t::settings_translate_engine(), false)).child(engine_row(
        "translate-engine-firefox",
        t::settings_translate_engine_fast(),
        !hy_recommended,
        t::settings_translate_engine_fast_detail(size(typical)),
        None,
        hy_shown.then(|| check_mark(!hy_chosen)),
        (hy_shown && hy_chosen).then_some((Act::TranslateEngine as fn(bool) -> Act, false)),
        on,
    ));
    #[cfg(hy)]
    if hy_shown {
        // A device too slow for High Quality isn't offered the larger model.
        let best_shown = tr::hy_best_offered() && (tr::hy_best_installed() || tr::hy_fit() != Some(vector_translate::hy::Fit::No));
        let best_chosen = best_shown && hy_chosen && tr::hy_best_ready();
        col = col.child(div().mt(px(6.)).child(hy_card(s, hy_chosen && !best_chosen, hy_recommended, on)));
        if best_shown {
            col = col.child(div().mt(px(6.)).child(best_card(s, best_chosen, on)));
        }
    }
    #[cfg(target_family = "wasm")]
    {
        col = col.child(div().mt(px(6.)).opacity(0.6).child(engine_row(
            "translate-engine-hy",
            t::settings_translate_engine_high_quality(),
            false,
            t::settings_translate_hy_web(),
            None,
            None,
            None,
            on,
        )));
    }


    col = col.child(group_label(&t::settings_translate_languages(), false));
    let ready = tr::ready_from(&to);
    if ready.is_empty() {
        col = col.child(div().px(px(12.)).text_size(px(14.)).line_height(px(20.)).text_color(c(0x8a8a8a)).child(t::settings_translate_none()));
    }
    let mut list = div().flex().flex_col().gap(px(2.));
    for lang in ready {
        let bytes = tr::installed_size(lang, &to).unwrap_or(0);
        list = list.child(
            div()
                .id(SharedString::from(format!("translate-lang-{lang}")))
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(12.))
                .py(px(9.))
                .rounded(px(8.))
                .hover(|d| d.bg(c(0x151515)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(div().text_size(px(16.)).line_height(px(19.)).text_color(c(0xffffff)).child(tr::name(lang)))
                        .child(div().text_size(px(13.)).line_height(px(16.)).text_color(c(0x8a8a8a)).child(t::settings_translate_ready(size(bytes)))),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("translate-rm-{lang}")))
                        .tip(t::settings_translate_remove())
                        .size(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .rounded(px(6.))
                        .cursor_pointer()
                        .opacity(0.6)
                        .hover(|d| d.opacity(1.).bg(white_a(0.06)))
                        .on_click(click(on, move || Act::TranslateRemove(lang)))
                        .child(svg().path("icons/trash.svg").size(px(16.)).text_color(c(0xffffff))),
                ),
        );
    }
    col = col.child(list);

    let add: AnyElement = match &s.translate.busy {
        Some((lang, p)) => {
            let p = p.load(std::sync::atomic::Ordering::Relaxed).min(1000);
            let bytes = tr::need_for(lang, &to).map_or(0, |n| tr::need_bytes(&n));
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(div().text_size(px(13.)).text_color(c(0x8a8a8a)).child(t::translate_downloading(tr::name(lang), p / 10, size(bytes))))
                .child(
                    div()
                        .w(px(64.))
                        .h(px(4.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(white_a(0.1))
                        .child(div().h_full().rounded_full().bg(white_a(0.6)).w(px(64. * p as f32 / 1000.))),
                )
                .into_any_element()
        }
        None => {
            let choose = crate::kit::Choice { value: "", label: crate::kit::interned(&t::settings_translate_choose()) };
            let choices: Vec<crate::kit::Choice> = std::iter::once(choose)
                .chain(tr::by_name(tr::languages()).into_iter()
                .filter(|(_, l)| *l != to && tr::installed_size(l, &to).is_none())
                .filter_map(|(name, l)| {
                    let need = tr::need_for(l, &to)?;
                    let label = t::settings_translate_add_detail(name, size(tr::need_bytes(&need)));
                    Some(crate::kit::Choice { value: l, label: crate::kit::interned(&label) })
                }))
                .collect();
            pick_box(natural(&choices, 12., false, 230.), crate::kit::select_with(
                "translate-add",
                f32::INFINITY,
                12.,
                &choices,
                &[],
                "",
                s.open_select == Some("translate-add"),
                {
                    let on = on.clone();
                    move |w, cx| on(Act::Select("translate-add"), w, cx)
                },
                {
                    let on = on.clone();
                    move |v, w, cx| on(Act::Pick("translate-add", v), w, cx)
                },
            ))
            .into_any_element()
        }
    };
    col = col.child(div().mt(px(10.)).child(line("translate-add", t::settings_translate_add(), None, add, on)));
    if let Some(e) = &s.translate.failed {
        col = col.child(div().mt(px(8.)).text_size(px(13.)).text_color(c(0xff5e5e)).child(t::translate_download_failed(e.as_str())));
    }
    col.into_any_element()
}

/// One engine in the picker; `pick` (Hy or not) switches to it when it's not in use.
#[allow(clippy::too_many_arguments)]
fn engine_row(
    id: &'static str,
    name: SharedString,
    recommended: bool,
    detail: SharedString,
    note: Option<SharedString>,
    right: Option<AnyElement>,
    pick: Option<(fn(bool) -> Act, bool)>,
    on: &OnAct,
) -> AnyElement {
    let row = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .bg(c(0x1b1b1b))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().text_size(px(16.)).line_height(px(19.)).text_color(c(0xffffff)).child(name))
                        .when(recommended, |d| {
                            d.child(
                                div()
                                    .px(px(6.))
                                    .py(px(1.))
                                    .rounded(px(4.))
                                    .bg(white_a(0.08))
                                    .text_size(px(11.))
                                    .line_height(px(15.))
                                    .text_color(c(0xb2b2b2))
                                    .child(t::settings_translate_recommended()),
                            )
                        }),
                )
                .child(div().text_size(px(13.)).line_height(px(17.)).text_color(c(0x8a8a8a)).child(detail))
                .when_some(note, |d, n| d.child(div().text_size(px(13.)).line_height(px(17.)).text_color(c(0xb2b2b2)).child(n))),
        )
        .when_some(right, |d, r| d.child(r));
    match pick {
        Some((act, value)) => row.cursor_pointer().hover(|d| d.bg(c(0x222222))).on_click(click(on, move || act(value))).into_any_element(),
        None => row.into_any_element(),
    }
}

/// The picker's mark: a check on the engine in use, an empty space the same size on the other.
fn check_mark(chosen: bool) -> AnyElement {
    if chosen {
        div().size(px(18.)).flex_shrink_0().flex().items_center().justify_center().child(svg().path("icons/check.svg").size(px(14.)).text_color(c(ACCENT))).into_any_element()
    } else {
        div().size(px(18.)).flex_shrink_0().into_any_element()
    }
}

/// Hy-MT3 in the picker: get it, watch it arrive and measure, then pick it or remove it.
#[cfg(hy)]
fn hy_card(s: &Settings, chosen: bool, recommended: bool, on: &OnAct) -> AnyElement {
    use crate::backend::translate as tr;
    use vector_translate::hy::{FILE, Fit};
    let size = crate::media::format_bytes_with(FILE.size as f64, 1, false);
    let fit = tr::hy_fit();
    let installed = tr::hy_installed();
    let mut note: Option<SharedString> = match fit {
        Some(Fit::Slower) if installed => Some(t::settings_translate_hy_slower()),
        Some(Fit::No) => Some(t::settings_translate_hy_too_slow()),
        _ => None,
    };
    if let Some(e) = &s.translate.hy_failed {
        note = Some(t::translate_download_failed(e.as_str()));
    }
    let remove = || model_bin("translate-hy-rm", || Act::TranslateHyRemove, on);
    let usable = installed && s.translate.hy_busy.is_none() && fit != Some(Fit::No);
    let right: AnyElement = match &s.translate.hy_busy {
        Some(p) => model_progress(p),
        None if !installed => small_button("translate-hy-get", t::settings_translate_hy_get(size.clone()), || Act::TranslateHyGet, on),
        None => div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_shrink_0()
            .child(remove())
            .when(usable, |d| d.child(check_mark(chosen)))
            .into_any_element(),
    };
    engine_row(
        "translate-engine-hy",
        t::settings_translate_engine_high_quality(),
        recommended,
        t::settings_translate_engine_high_quality_detail(size),
        note,
        Some(right),
        (usable && !chosen).then_some((Act::TranslateEngine as fn(bool) -> Act, true)),
        on,
    )
}

/// The bin that removes a downloaded model.
#[cfg(hy)]
fn model_bin(id: &'static str, act: fn() -> Act, on: &OnAct) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .tip(t::settings_translate_remove())
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .rounded(px(6.))
        .cursor_pointer()
        .opacity(0.6)
        .hover(|d| d.opacity(1.).bg(white_a(0.06)))
        // The bin sits on a row that a click chooses.
        .on_click({
            let remove = click(on, act);
            move |e, w, cx| {
                cx.stop_propagation();
                remove(e, w, cx)
            }
        })
        .child(svg().path("icons/trash.svg").size(px(16.)).text_color(c(0xffffff)))
}

/// A model on its way, 0 to 1000; at 1000 the device is being measured.
#[cfg(hy)]
fn model_progress(p: &std::sync::atomic::AtomicU32) -> AnyElement {
    let p = p.load(std::sync::atomic::Ordering::Relaxed).min(1000);
    let text = if p >= 1000 { t::settings_translate_hy_measuring() } else { t::settings_translate_hy_downloading(p / 10) };
    div().flex_shrink_0().text_size(px(13.)).text_color(c(0x8a8a8a)).child(text).into_any_element()
}

/// The Highest Quality model, the third engine: get it, then choose it or remove it.
#[cfg(hy)]
fn best_card(s: &Settings, chosen: bool, on: &OnAct) -> AnyElement {
    use crate::backend::translate as tr;
    use vector_translate::hy::{BEST, Fit};
    let size = crate::media::format_bytes_with(BEST.size as f64, 1, false);
    let installed = tr::hy_best_installed();
    let fit = tr::hy_best_fit();
    let mut note: Option<SharedString> = match fit {
        Some(Fit::Slower) if installed => Some(t::settings_translate_hy_slower()),
        Some(Fit::No) => Some(t::settings_translate_hy_too_slow()),
        _ => None,
    };
    if let Some(e) = &s.translate.best_failed {
        note = Some(t::translate_download_failed(e.as_str()));
    }
    let usable = installed && s.translate.best_busy.is_none() && fit != Some(Fit::No);
    let right: AnyElement = match &s.translate.best_busy {
        Some(p) => model_progress(p),
        None if !installed => small_button("translate-hy-best-get", t::settings_translate_hy_get(size.clone()), || Act::TranslateHyBestGet, on),
        None => div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_shrink_0()
            .child(model_bin("translate-hy-best-rm", || Act::TranslateHyBestRemove, on))
            .when(usable, |d| d.child(check_mark(chosen)))
            .into_any_element(),
    };
    engine_row(
        "translate-engine-hy-best",
        t::settings_translate_hy_best(),
        false,
        t::settings_translate_hy_best_detail(size),
        note,
        Some(right),
        (usable && !chosen).then_some((Act::TranslateHyBest as fn(bool) -> Act, true)),
        on,
    )
}

fn display_block(s: &Settings, on: &OnAct) -> AnyElement {
    let mut col = div()
        .flex()
        .flex_col()
        .child(group_label(&t::settings_theme(), true))
        .child(theme_rows(s, on));
    let mut last = "";
    let rows: Vec<&Toggle> = if s.slim {
        std::iter::once(&RAIL_HIDDEN).chain(DISPLAY.iter().filter(|t| t.key != "ws_nav")).collect()
    } else {
        DISPLAY.iter().collect()
    };
    for t in rows {
        if t.group != last {
            col = col.child(group_label(&group_name(t.group), false));
            last = t.group;
        }
        col = col.child(row(s, t.key, on, true));
        if t.key == "send_on_enter" {
            if s.look.theme == "vector" {
                col = col.child(composer_row(s, on));
            }
            col = col.child(div().mt(px(8.)).mb(px(14.)).child(s.composer_demo.clone()));
        }
    }
    col = col.child(text_size_block(s, on));
    if crate::tray::SUPPORTED {
        col = col.child(tray_block(s, on));
    }
    if crate::autostart::supported() {
        col = col.child(group_label(&group_name("startup"), false)).child(row(s, STARTUP.key, on, true));
    }
    col.into_any_element()
}

fn perf_choices(id: &'static str) -> &'static [crate::kit::Choice] {
    use crate::kit::{Choice, choices, interned};
    let ch = |value: &'static str, label: SharedString| Choice { value, label: interned(&label) };
    match id {
        "perf-pictures" => choices(id, || vec![
            ch("lean", t::settings_perf_pictures_lean()),
            ch("balanced", t::settings_perf_pictures_balanced()),
            ch("generous", t::settings_perf_pictures_generous()),
        ]),
        "perf-animations" => choices(id, || vec![
            ch("hold", t::settings_perf_animations_hold()),
            ch("stream", t::settings_perf_animations_stream()),
        ]),
        "perf-rest" => choices(id, || vec![
            ch("60", t::settings_perf_rest_60()),
            ch("300", t::settings_perf_rest_300()),
            ch("900", t::settings_perf_rest_900()),
        ]),
        _ => choices(id, || vec![
            ch("soon", t::settings_perf_models_soon()),
            ch("default", t::settings_perf_models_default()),
            ch("later", t::settings_perf_models_later()),
        ]),
    }
}

/// Memory and Speed: each place Vector trades memory for speed, as this device chooses.
/// Every shortcut as a quiet row: click it to record another; reset and remove show on hover.
fn keybinds_block(s: &Settings, on: &OnAct) -> AnyElement {
    use crate::keybinds::{DEFS, Group, Notice, Refusal};
    let km = s.keys.borrow();
    let act = |a: KeyAct| {
        let on = on.clone();
        move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            on(Act::Key(a), w, cx)
        }
    };
    let all_default = km.all_default();
    let mut col = div().flex().flex_col().child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .mb(px(6.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(180.))
                    .h(px(34.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .rounded(px(8.))
                    .bg(c(0x141414))
                    .border_1()
                    .border_color(c(0x262626))
                    .child(s.key_filter.clone()),
            )
            .child(small_button("keys-sheet", t::keys_show_sheet(), || Act::Key(KeyAct::Sheet), on))
            .child(
                div()
                    .id("keys-reset-all")
                    .h(px(32.))
                    .px(px(14.))
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(c(0x333333))
                    .bg(c(0x262626))
                    .text_size(px(12.))
                    .text_color(c(0xffffff))
                    .when(all_default, |d| d.opacity(0.4))
                    .when(!all_default, |d| d.cursor_pointer().hover(|d| d.bg(c(0x333333))).on_click(act(KeyAct::ResetAll)))
                    .child(t::keys_reset_all()),
            ),
    )
    .child(div().mb(px(6.)).text_size(px(13.)).text_color(white_a(0.4)).child(t::keys_hint()));
    let mut notice_box = km.notice.as_ref().map(|notice| {
        let (text, replace) = match notice {
            Notice::Conflict { chord, other, .. } => {
                (t::keys_conflict((crate::keybinds::def(*other).label)().to_string(), chord.text().to_string()), true)
            }
            Notice::Refused(_, Refusal::Plain) if km.recording_game.is_some() => (t::keys_refused_plain_game(), false),
            Notice::Refused(_, Refusal::Plain) => (t::keys_refused_plain(), false),
            Notice::Refused(chord, Refusal::Reserved) => (t::keys_refused_reserved(chord.text().to_string()), false),
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .my(px(6.))
            .p(px(12.))
            .rounded(px(8.))
            .bg(c(0x171717))
            .child(div().flex_1().min_w(px(180.)).text_size(px(13.)).text_color(c(0xffffff)).child(text))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .when(replace, |d| d.child(small_button("keys-replace", t::keys_replace(), || Act::Key(KeyAct::Replace), on)))
                    .child(small_button("keys-dismiss", t::dialog_cancel(), || Act::Key(KeyAct::Dismiss), on)),
            )
    });
    // A refusal while recording an overlay key shows by its rows, which sit below the fold.
    if km.recording_game.is_none() {
        col = col.children(notice_box.take());
    }
    let query = km.filter.trim().to_lowercase();
    let mut shown = 0;
    for g in Group::ALL {
        let rows: Vec<_> = DEFS
            .iter()
            .filter(|d| d.group == g)
            .filter(|d| {
                query.is_empty()
                    || (d.label)().to_lowercase().contains(&query)
                    || km.chord(d.action).is_some_and(|c| c.text().to_lowercase().contains(&query))
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        col = col.child(
            div()
                .mt(px(14.))
                .mb(px(4.))
                .text_size(px(12.))
                .font_weight(FontWeight::BOLD)
                .text_color(white_a(0.4))
                .child(g.label().to_uppercase()),
        );
        for d in rows {
            shown += 1;
            let recording = km.recording == Some(d.action);
            let group = SharedString::from(format!("key-row-{}", d.id));
            let keys: AnyElement = if recording {
                div()
                    .id(SharedString::from(format!("key-pill-{}", d.id)))
                    .h(px(22.))
                    .pl(px(8.))
                    .pr(px(3.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .rounded(px(5.))
                    .border_1()
                    .text_size(px(11.))
                    .text_color(white_a(0.75))
                    .child(t::keys_press())
                    .child(
                        div()
                            .id(SharedString::from(format!("key-cancel-{}", d.id)))
                            .size(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .text_color(white_a(0.5))
                            .hover(|d| d.bg(white_a(0.1)).text_color(c(0xffffff)))
                            .cursor_pointer()
                            .on_click(act(KeyAct::Record(d.action)))
                            // i18n-exempt: glyph
                            .child("✕"),
                    )
                    .with_animation(
                        SharedString::from(format!("key-pulse-{}", d.id)),
                        gpui::Animation::new(std::time::Duration::from_millis(1100)).repeat().with_easing(gpui::ease_in_out),
                        |d, t| d.border_color(white_a(0.12 + 0.3 * (1. - (2. * t - 1.).abs()))),
                    )
                    .into_any_element()
            } else if let Some(chord) = km.chord(d.action) {
                crate::keysheet::caps(chord).into_any_element()
            } else {
                div().text_size(px(12.)).text_color(white_a(0.35)).child(t::keys_unbound()).into_any_element()
            };
            let hover_btn = |id: String, glyph: &'static str, tip: SharedString, show: bool, a: KeyAct| {
                div()
                    .id(SharedString::from(id))
                    .size(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .text_size(px(14.))
                    .text_color(white_a(0.5))
                    .tip(tip)
                    .when(!show, |d| d.invisible())
                    .when(show, |d| d.cursor_pointer().hover(|d| d.bg(white_a(0.08)).text_color(c(0xffffff))).on_click(act(a)))
                    .child(glyph)
            };
            let modified = !km.is_default(d.action);
            col = col.child(
                div()
                    .id(SharedString::from(format!("key-{}", d.id)))
                    .group(group.clone())
                    .min_h(px(44.))
                    .px(px(8.))
                    .mx(px(-8.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .rounded(px(8.))
                    .border_b_1()
                    .border_color(c(0x1c1c1c))
                    .cursor_pointer()
                    .hover(|d| d.bg(white_a(0.03)))
                    .on_click(act(KeyAct::Record(d.action)))
                    .child(
                        div()
                            .min_w_0()
                            .flex_shrink(1.)
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .text_size(px(15.))
                            .text_color(c(0xffffff))
                            .child((d.label)())
                            .when(modified, |d| d.child(div().size(px(5.)).rounded_full().flex_shrink_0().bg(white_a(0.45)))),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex()
                                    .opacity(0.)
                                    .when(recording, |d| d.hidden())
                                    .group_hover(group.clone(), |d| d.opacity(1.))
                                    // i18n-exempt: glyphs
                                    .child(hover_btn(format!("key-reset-{}", d.id), "↺", t::keys_reset(), modified, KeyAct::Reset(d.action)))
                                    // i18n-exempt: glyphs
                                    .child(hover_btn(format!("key-clear-{}", d.id), "✕", t::keys_clear(), km.chord(d.action).is_some(), KeyAct::Clear(d.action))),
                            )
                            .child(div().min_w(px(120.)).flex().justify_end().child(keys)),
                    ),
            );
        }
    }
    // Taken before the game sees them, so they bind physical keys and never a plain one.
    let game: Vec<_> = if cfg!(any(target_os = "linux", target_os = "macos", windows)) {
        crate::overlay::game_keys().into_iter().filter(|(_, label)| query.is_empty() || label.to_lowercase().contains(&query)).collect()
    } else {
        Vec::new()
    };
    if !game.is_empty() {
        col = col.child(div().mt(px(14.)).mb(px(4.)).text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(white_a(0.4)).child(t::keys_group_game().to_uppercase()));
        col = col.children(notice_box.take());
    }
    for (i, (key, label)) in game.into_iter().enumerate() {
        shown += 1;
        let recording = km.recording_game == Some(key);
        let modified = !crate::overlay::key_is_default(key);
        let group = SharedString::from(format!("game-key-row-{i}"));
        let keys: AnyElement = if recording {
            div().h(px(22.)).px(px(8.)).flex().items_center().rounded(px(5.)).border_1().border_color(white_a(0.3)).text_size(px(11.)).text_color(white_a(0.75)).child(t::keys_press()).into_any_element()
        } else {
            crate::keysheet::caps_of(crate::overlay::key_caps(key)).into_any_element()
        };
        col = col.child(
            div()
                .id(SharedString::from(format!("game-key-{i}")))
                .group(group.clone())
                .min_h(px(44.))
                .px(px(8.))
                .mx(px(-8.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .rounded(px(8.))
                .border_b_1()
                .border_color(c(0x1c1c1c))
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.03)))
                .on_click(act(KeyAct::RecordGame(key)))
                .child(
                    div()
                        .min_w_0()
                        .flex_shrink(1.)
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(15.))
                        .text_color(c(0xffffff))
                        .child(label)
                        .when(modified, |d| d.child(div().size(px(5.)).rounded_full().flex_shrink_0().bg(white_a(0.45)))),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .id(SharedString::from(format!("game-key-reset-{i}")))
                                .size(px(24.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.))
                                .text_size(px(14.))
                                .text_color(white_a(0.5))
                                .tip(t::keys_reset())
                                .opacity(0.)
                                .when(modified && !recording, |d| {
                                    d.group_hover(group.clone(), |d| d.opacity(1.))
                                        .cursor_pointer()
                                        .hover(|d| d.bg(white_a(0.08)).text_color(c(0xffffff)))
                                        .on_click(act(KeyAct::ResetGame(key)))
                                })
                                // i18n-exempt: glyph
                                .child("↺"),
                        )
                        .child(div().min_w(px(120.)).flex().justify_end().child(keys)),
                ),
        );
        let held = crate::overlay::keys().into_iter().find(|(k, _)| *k == key).map(|(_, h)| h);
        if !recording && let Some((h, trouble)) = held.and_then(|h| crate::programs::key_trouble(&h).map(|t| (h, t))) {
            col = col.child(div().my(px(4.)).text_size(px(12.5)).text_color(c(crate::theme::DANGER)).child(trouble.message(&h)));
        }
    }
    let elsewhere = if query.is_empty() { 0 } else { crate::pad::matching(&query) };
    if shown + elsewhere == 0 {
        col = col.child(div().mt(px(16.)).text_size(px(14.)).text_color(white_a(0.45)).child(t::keys_no_match()));
    }
    if elsewhere > 0 {
        col = col.child(
            div()
                .id("keys-in-controller")
                .mt(px(16.))
                .mx(px(-8.))
                .px(px(8.))
                .h(px(40.))
                .flex()
                .items_center()
                .gap(px(10.))
                .rounded(px(8.))
                .text_size(px(14.))
                .text_color(c(0xb2b2b2))
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.05)).text_color(c(0xffffff)))
                .on_click(click(on, || Act::Anchor("keybinds", CONTROLLER)))
                .child(nav_icon("gamepad", c(0xb2b2b2)))
                .child(t::keys_in_controller(elsewhere as i64)),
        );
    }
    col.into_any_element()
}

/// The picks up to what this screen shows, by its fastest rate.
fn frame_rates(top: u32) -> &'static [crate::kit::Choice] {
    use crate::kit::{Choice, choices, interned};
    let key = match crate::tradeoffs::rates(top).count() {
        0..=2 => "perf-frames-60",
        3 => "perf-frames-90",
        4 => "perf-frames-120",
        5 => "perf-frames-144",
        6 => "perf-frames-165",
        _ => "perf-frames-240",
    };
    choices(key, || {
        std::iter::once(Choice { value: "auto", label: interned(&t::settings_frame_rate_auto()) })
            .chain(crate::tradeoffs::rates(top).map(|r| Choice {
                value: interned(&r.to_string()),
                label: interned(&t::settings_frame_rate_fps(r)),
            }))
            .collect()
    })
}

fn frame_rate_block(s: &Settings, on: &OnAct) -> AnyElement {
    let value = crate::tradeoffs::get(crate::tradeoffs::FRAMES);
    let select = dropdown("perf-frames", frame_rates(s.screen_hz), value, s, on);
    div().child(line("perf-frames", t::settings_frame_rate(), Some("perfFrameRate"), select, on)).into_any_element()
}

fn tradeoffs_block(s: &Settings, on: &OnAct) -> AnyElement {
    use crate::tradeoffs as tr;
    let rows: [(&'static str, &'static str, SharedString, &'static str); 4] = [
        ("perf-pictures", tr::PICTURES, t::settings_perf_pictures(), "perfPictures"),
        ("perf-animations", tr::ANIMATIONS, t::settings_perf_animations(), "perfAnimations"),
        ("perf-rest", tr::REST, t::settings_perf_rest(), "perfRest"),
        ("perf-models", tr::MODELS, t::settings_perf_models(), "perfModels"),
    ];
    let mut col = div().flex().flex_col();
    for (id, key, label, help) in rows {
        let select = dropdown(id, perf_choices(id), tr::get(key), s, on);
        col = col.child(line(id, label, Some(help), select, on));
    }
    col.into_any_element()
}

fn tray_styles() -> &'static [crate::kit::Choice] {
    crate::kit::choices("tray_styles", || vec![
        crate::kit::Choice { value: "mono", label: crate::kit::interned(&t::settings_tray_icon_mono()) },
        crate::kit::Choice { value: "colour", label: crate::kit::interned(&t::settings_tray_icon_colour()) },
    ])
}

/// System Tray: Minimise to Tray, and the icon's look while it is on.
fn tray_block(s: &Settings, on: &OnAct) -> AnyElement {
    let enabled = s.on.get(TRAY.key).copied().unwrap_or(true);
    let select = pick_box(natural(tray_styles(), 12., false, 150.), crate::kit::select_with(
        "tray-icon",
        f32::INFINITY,
        12.,
        tray_styles(),
        &[],
        crate::tray::style().value(),
        enabled && s.open_select == Some("tray-icon"),
        {
            let on = on.clone();
            move |w, cx| on(Act::Select("tray-icon"), w, cx)
        },
        {
            let on = on.clone();
            move |v, w, cx| on(Act::Pick("tray-icon", v), w, cx)
        },
    ))
    .into_any_element();
    div()
        .flex()
        .flex_col()
        .child(group_label(&group_name("tray"), false))
        .child(row(s, TRAY.key, on, true))
        .child(
            div()
                .when(!enabled, |d| d.opacity(0.45).block_mouse_except_scroll())
                .child(line("tray-icon", t::settings_tray_icon(), None, select, on)),
        )
        .into_any_element()
}

fn percent_choices(id: &'static str, values: &'static [&'static str]) -> &'static [crate::kit::Choice] {
    crate::kit::choices(id, || {
        values
            .iter()
            .map(|v| crate::kit::Choice {
                value: v,
                label: crate::kit::interned(&if *v == "system" { t::settings_motion_reduce_system() } else { t::settings_percent(v.to_string()) }),
            })
            .collect()
    })
}

/// Interface Zoom and Chat Text Size.
fn text_size_block(s: &Settings, on: &OnAct) -> AnyElement {
    let pick = |id: &'static str, values: &'static [&'static str], now: String| {
        let choices = percent_choices(id, values);
        pick_box(natural(choices, 12., false, 90.), crate::kit::select_with(
            id,
            f32::INFINITY,
            12.,
            choices,
            &[],
            values.iter().find(|v| **v == now).copied().unwrap_or("system"),
            s.open_select == Some(id),
            {
                let on = on.clone();
                move |w, cx| on(Act::Select(id), w, cx)
            },
            {
                let on = on.clone();
                move |v, w, cx| on(Act::Pick(id, v), w, cx)
            },
        ))
        .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .child(group_label(&group_name("text-size"), false))
        .child(line("ui-zoom", t::settings_ui_zoom(), None, pick("ui-zoom", crate::scale::zoom_values(), crate::scale::zoom_choice()), on))
        .child(line("chat-text", t::settings_chat_text(), None, pick("chat-text", crate::scale::chat_values(), crate::scale::chat_choice()), on))
        .into_any_element()
}

fn motion_choices() -> &'static [crate::kit::Choice] {
    crate::kit::choices("motion_choices", || vec![
        crate::kit::Choice { value: "system", label: crate::kit::interned(&t::settings_motion_reduce_system()) },
        crate::kit::Choice { value: "on", label: crate::kit::interned(&t::settings_motion_reduce_on()) },
        crate::kit::Choice { value: "off", label: crate::kit::interned(&t::settings_motion_reduce_off()) },
    ])
}

/// Reduce Motion, and the Autoplay rows it holds still.
fn motion_block(s: &Settings, on: &OnAct) -> AnyElement {
    let select = pick_box(natural(motion_choices(), 12., false, 150.), crate::kit::select_with(
        "reduce-motion",
        f32::INFINITY,
        12.,
        motion_choices(),
        &[],
        crate::motion::choice_value(),
        s.open_select == Some("reduce-motion"),
        {
            let on = on.clone();
            move |w, cx| on(Act::Select("reduce-motion"), w, cx)
        },
        {
            let on = on.clone();
            move |v, w, cx| on(Act::Pick("reduce-motion", v), w, cx)
        },
    ))
    .into_any_element();
    let held = crate::motion::reduced();
    div()
        .flex()
        .flex_col()
        .child(line("reduce-motion", t::settings_motion_reduce(), None, select, on))
        .child(group_label(&group_name("autoplay"), false))
        .child(
            div()
                .flex()
                .flex_col()
                .when(held, |d| d.opacity(0.45).block_mouse_except_scroll())
                .children(AUTOPLAY.iter().map(|t| row(s, t.key, on, true))),
        )
        .when(held, |d| {
            d.child(div().mt(px(8.)).text_size(px(12.)).text_color(c(0x8a8a8a)).child(t::settings_motion_autoplay_held()))
        })
        .into_any_element()
}

fn presence_audiences() -> &'static [crate::kit::Choice] {
    crate::kit::choices("presence_audience", || vec![
        crate::kit::Choice { value: "public", label: crate::kit::interned(&t::settings_presence_audience_public()) },
        crate::kit::Choice { value: "private", label: crate::kit::interned(&t::settings_presence_audience_private()) },
    ])
}

/// A grid cell's tick box, dimmed and inert when its column is off.
fn tick(id: &'static str, on: bool, enabled: bool, key: &'static str, bag: &OnAct) -> AnyElement {
    div()
        .id(id)
        .role(gpui::Role::CheckBox)
        .aria_toggled(on.into())
        .size(px(22.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| d.bg(c(ACCENT)))
        .when(!on, |d| d.border_2().border_color(c(0x3a3a3a)))
        .when(!enabled, |d| d.opacity(0.3))
        .when(enabled, |d| d.cursor_pointer().on_click(click(bag, move || Act::Toggle(key, !on))))
        .children(on.then(|| svg().path("icons/check.svg").size(px(14.)).text_color(c(0x000000))))
        .into_any_element()
}

/// A row of the audience grid: its label, the note under it, and the two switches it ticks.
type ReachRow = (SharedString, SharedString, [(&'static str, &'static str); 2]);

/// An allowlist of what Contacts and Communities each see, a row per thing.
fn reach_grid<const N: usize>(title: SharedString, rows: [ReachRow; N], s: &Settings, on: &OnAct) -> AnyElement {
    let private = s.on.get("presence_private").copied().unwrap_or(false);
    let heads = [t::settings_presence_contacts(), t::settings_presence_communities()];
    // Phones: each column only as wide as its heading, so a row's label and its note keep their room.
    let cw: [f32; 2] = if crate::theme::is_slim() {
        heads.clone().map(|h| (h.chars().count() as f32 * 12. * 0.6 + 14.).ceil().clamp(56., 110.))
    } else {
        [110.; 2]
    };
    let col = move |k: usize, text: SharedString| div().w(px(cw[k])).flex_shrink_0().flex().justify_center().child(text);
    let header = div()
        .flex()
        .items_center()
        .pb(px(8.))
        .border_b_1()
        .border_color(c(DIVIDER))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(0x8a8a8a))
        .child(div().flex_1().min_w_0().child(title.to_uppercase()))
        .child(col(0, heads[0].clone()))
        .child(col(1, heads[1].clone()));
    let mut grid = div().flex().flex_col().px(px(14.)).pt(px(10.)).pb(px(4.)).rounded(px(12.)).bg(c(0x0f0f0f)).child(header);
    let last = rows.len() - 1;
    for (i, (label, hint, cells)) in rows.into_iter().enumerate() {
        // Each row's note sits under its label, so the tick columns line up on every row.
        let name = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(div().text_size(px(16.)).line_height(px(20.)).text_color(c(0xffffff)).child(label))
            .child(div().text_size(px(12.)).line_height(px(16.)).text_color(c(0x8a8a8a)).child(hint));
        let mut row =
            div().min_h(px(54.)).py(px(8.)).flex().items_center().when(i < last, |d| d.border_b_1().border_color(c(DIVIDER))).child(name);
        for (k, (id, key)) in cells.into_iter().enumerate() {
            let value = s.on.get(key).copied().unwrap_or(false);
            let enabled = k == 0 || !private;
            row = row.child(div().w(px(cw[k])).flex_shrink_0().flex().justify_center().child(tick(id, value, enabled, key, on)));
        }
        grid = grid.child(row);
    }
    grid.into_any_element()
}

/// Status: who sees it, then what each audience sees you doing.
fn presence_block(s: &Settings, on: &OnAct) -> AnyElement {
    let private = s.on.get("presence_private").copied().unwrap_or(false);
    let audience = dropdown("presence-audience", presence_audiences(), if private { "private" } else { "public" }, s, on);
    let rows = [
        (t::settings_presence_playing(), t::settings_presence_playing_hint(), [("pres-playing-c", "presence_playing_contacts"), ("pres-playing-m", "presence_playing_communities")]),
        (t::settings_presence_voice(), t::settings_presence_voice_hint(), [("pres-voice-c", "presence_voice_contacts"), ("pres-voice-m", "presence_voice_communities")]),
        (t::settings_presence_dmcall(), t::settings_presence_dmcall_hint(), [("pres-dmcall-c", "presence_dmcall_contacts"), ("pres-dmcall-m", "presence_dmcall_communities")]),
        (t::settings_presence_listening(), t::settings_presence_listening_hint(), [("pres-listening-c", "presence_listening_contacts"), ("pres-listening-m", "presence_listening_communities")]),
    ];
    div()
        .flex()
        .flex_col()
        .child(line("presence-audience", t::settings_presence_audience(), Some("presence"), audience, on))
        .child(reach_grid(t::settings_presence_doing(), rows, s, on))
        .child(div().mt(px(8.)).mb(px(18.)).text_size(px(12.)).text_color(c(0x8a8a8a)).child(t::settings_presence_dot_note()))
        .child(row(s, "presence_device", on, false))
        // Names Nostr: only for those who asked to see the plumbing.
        .when(s.on.get("advanced").copied().unwrap_or(false), |d| d.child(row(s, "presence_music_public", on, false)))
        .into_any_element()
}

/// Activity Indicators: what a chat sees you doing in it, and the words for typing.
fn activity_block(s: &Settings, on: &OnAct) -> AnyElement {
    let private = s.on.get("presence_private").copied().unwrap_or(false);
    let rows = [
        (t::settings_presence_typing(), t::settings_presence_typing_hint(), [("pres-typing-c", "presence_typing_contacts"), ("pres-typing-m", "presence_typing_communities")]),
        (t::settings_presence_recording(), t::settings_presence_recording_hint(), [("pres-recording-c", "presence_recording_contacts"), ("pres-recording-m", "presence_recording_communities")]),
        (t::settings_presence_sending(), t::settings_presence_sending_hint(), [("pres-sending-c", "presence_sending_contacts"), ("pres-sending-m", "presence_sending_communities")]),
    ];
    div()
        .flex()
        .flex_col()
        .child(reach_grid(t::settings_activity_show(), rows, s, on))
        .when(private, |d| d.child(div().mt(px(8.)).text_size(px(12.)).text_color(c(0x8a8a8a)).child(t::settings_activity_private_note())))
        .child(div().mt(px(18.)).child(typing_words(s, on)))
        .into_any_element()
}

/// The words shown in place of "typing": ready-made ones with any badge, our own at the top tier.
fn typing_words(s: &Settings, on: &OnAct) -> AnyElement {
    use vector_core::activity::{OWN_TIER, PRESET_TIER, PRESETS, Says};
    let label = t::settings_typing_words();
    if s.typing_tier < PRESET_TIER {
        let locked = div().text_size(px(13.)).text_color(c(0x8a8a8a)).child(t::settings_typing_words_locked()).into_any_element();
        return line("typing-words", label, Some("typingWords"), locked, on).into_any_element();
    }
    let owns = s.typing_tier >= OWN_TIER;
    let choices = crate::kit::choices(if owns { "typing_words_own" } else { "typing_words" }, || {
        let choice = |value, label: SharedString| crate::kit::Choice { value, label: crate::kit::interned(&label) };
        std::iter::once(choice("", t::doing_words_typing()))
            .chain(owns.then(|| choice("own", t::settings_typing_words_own())))
            .chain(PRESETS.iter().map(|id| choice(id, crate::doing::preset(id))))
            .collect()
    });
    let picked = if choices.iter().any(|c| c.value == s.typing_says) { s.typing_says.as_str() } else { "" };
    let pick = line("typing-words", label, Some("typingWords"), dropdown("typing-words", choices, picked, s, on), on);
    let own = picked == "own";
    div()
        .flex()
        .flex_col()
        .child(pick)
        .when(own, |d| {
            // How it reads to everyone else, or the example until something is written.
            let lang = vector_i18n::language();
            let says = Says::own(&s.typing_own_text, &lang).or_else(|| Says::own(&t::doing_own_hint(), &lang));
            let shown = says.map(|w| crate::doing::own_line(&crate::kit::escape(&s.typing_name), &w)).unwrap_or_default();
            let strong = gpui::HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), color: Some(c(0xffffff).into()), ..Default::default() };
            d.child(
                div()
                    .mb(px(8.))
                    .h(px(36.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .rounded(px(8.))
                    .bg(c(0x141414))
                    .border_1()
                    .border_color(c(0x262626))
                    .child(s.typing_own.clone()),
            )
            .child(div().mb(px(18.)).truncate().text_size(px(13.)).text_color(c(0x8a8a8a)).child(crate::kit::rich_with(&shown, strong)))
        })
        .into_any_element()
}

fn privacy_block(s: &Settings, on: &OnAct) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .child(row(s, PRIVACY[0].key, on, false))
        .child(row(s, PLAYERS.key, on, false))
        .children(PRIVACY[1..].iter().map(|t| row(s, t.key, on, false)))
        .into_any_element()
}

/// A `.st-line`: a label, its explainer, and a control flush right.
fn line(
    id: &str,
    label: impl Into<SharedString>,
    help: Option<&'static str>,
    control: AnyElement,
    on: &OnAct,
) -> impl IntoElement {
    let mut name = div()
        .flex()
        .items_center()
        .min_w_0()
        .flex_shrink(1.)
        .gap(px(6.))
        .text_size(px(16.))
        .line_height(px(19.))
        .text_color(c(0xffffff))
        .child(div().min_w_0().flex_shrink(1.).child(label.into()));
    if let Some(help) = help {
        name = name.child(info(
            SharedString::from(format!("{id}-info")),
            click(on, move || Act::Help(help)),
        ));
    }
    fit(name, control).mb(px(10.))
}

/// A label beside its control while both fit whole; past that the control drops under the label
/// instead of squeezing it, and a [`pick_box`] there spans the row.
fn fit(name: gpui::Div, control: impl IntoElement) -> gpui::Div {
    div()
        .min_h(px(36.))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(12.))
        .gap_y(px(8.))
        .child(name.flex_grow(LABEL_GROW).flex_shrink(1.).min_w_0())
        .child(control)
}

/// Beside a label a [`pick_box`]'s grow of 1 takes a share too small to see; alone, the whole row.
const LABEL_GROW: f32 = 1000.;

/// A select at the width its longest choice needs, spanning its row once [`fit`] wraps it.
fn pick_box(width: f32, select: impl IntoElement) -> gpui::Div {
    div().flex_basis(px(width)).flex_grow(1.).flex_shrink(1.).min_w(px(120.)).child(select)
}

/// The width a select needs to show its longest choice whole, and never under `floor`.
fn natural(choices: &[crate::kit::Choice], font: f32, lead: bool, floor: f32) -> f32 {
    let em = |ch: char| if ch as u32 >= 0x1100 && !matches!(ch as u32, 0x2000..=0x2BFF) { 1.0 } else { 0.6 };
    let longest = choices.iter().map(|c| c.label.chars().map(em).sum::<f32>()).fold(0., f32::max);
    // Padding, border, caret and their gaps; a lead mark adds its own and a gap.
    let need = (longest * font + if lead { 70. } else { 44. }).ceil();
    // Phones size to the choices, so a short set stays beside its label.
    if crate::theme::is_slim() { need.max(120.) } else { need.max(floor) }
}

/// Notification privacy as two bits: 1 hides the sender, 2 hides the message.
fn notif_bits(level: &str) -> u8 {
    match level {
        "hide_sender" => 1,
        "hide_content" => 2,
        "hide_all" => 3,
        _ => 0,
    }
}

fn streamer_levels() -> &'static [crate::kit::Choice] {
    crate::kit::choices("streamer_levels", || vec![
        crate::kit::Choice { value: "none", label: crate::kit::interned(&t::settings_streamer_hide_none()) },
        crate::kit::Choice { value: "hide_content", label: crate::kit::interned(&t::settings_streamer_hide_content()) },
        crate::kit::Choice { value: "hide_sender", label: crate::kit::interned(&t::settings_streamer_hide_sender()) },
        crate::kit::Choice { value: "hide_all", label: crate::kit::interned(&t::settings_streamer_hide_all()) },
    ])
}

fn streamer_block(s: &Settings, on: &OnAct) -> AnyElement {
    let live = s.on.get("streamer_on").copied().unwrap_or(false);
    let base = notif_bits(&s.notif_privacy);
    let bits = base | notif_bits(&s.streamer_notif);
    let caption = t::settings_streamer_caption(
        &if bits & 2 != 0 { t::settings_streamer_message_hidden() } else { t::settings_streamer_message_shown() },
        &if bits & 1 != 0 { t::settings_streamer_name_hidden() } else { t::settings_streamer_name_shown() },
    );
    let disabled: Vec<&'static str> = streamer_levels()
        .iter()
        .filter(|o| o.value != "none" && notif_bits(o.value) & !base == 0)
        .map(|o| o.value)
        .collect();
    let card = div()
        .mb(px(18.))
        .flex()
        .items_center()
        .when(s.phone, |d| d.flex_col().gap(px(10.)).py(px(16.)).px(px(14.)))
        .when(!s.phone, |d| d.gap(px(16.)).py(px(14.)).px(px(16.)))
        .rounded(px(14.))
        .bg(white_a(0.03))
        .border_1()
        .border_color(if live {
            c(ACCENT).opacity(0.35)
        } else {
            white_a(0.06)
        })
        .child(
            div()
                .size(px(72.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path("icons/video.svg")
                        .size(px(37.44))
                        .text_color(if live { c(ACCENT) } else { white_a(0.35) }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .justify_center()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(white_a(0.92))
                        .child(t::settings_streamer()),
                )
                .child(info(
                    "streamer-card-info",
                    click(on, || Act::Help("streamerMode")),
                )),
        )
        .child(div().mb(px(10.)).child(toggle(
            "tg-streamer_on",
            live,
            s.flipped.contains("streamer_on"),
            click(on, move || Act::Toggle("streamer_on", !live)),
        )));
    let select = pick_box(natural(streamer_levels(), 12., false, 180.), crate::kit::select_with(
        "streamer-notif",
        f32::INFINITY,
        12.,
        streamer_levels(),
        &disabled,
        &s.streamer_notif,
        s.open_select == Some("streamer-notif"),
        {
            let on = on.clone();
            move |w, cx| on(Act::Select("streamer-notif"), w, cx)
        },
        {
            let on = on.clone();
            move |v, w, cx| on(Act::Pick("streamer-notif", v), w, cx)
        },
    ))
    .into_any_element();
    div()
        .flex()
        .flex_col()
        .child(card)
        .child(row(s, "stream_consent", on, false))
        .child(row(s, "streamer_wallpapers", on, false))
        .child(line(
            "streamer-notif",
            t::settings_streamer_also_hide(),
            Some("streamerNotif"),
            select,
            on,
        ))
        // Its 6px top margin collapses into the row's 10.
        .child(
            div()
                .mb(px(16.))
                .text_size(px(12.))
                .line_height(px(12. * 1.4))
                .text_color(white_a(0.5))
                .child(caption),
        )
        .into_any_element()
}

fn blocked_block(s: &Settings, on: &OnAct) -> AnyElement {
    let Some(list) = &s.blocked else {
        return div().into_any_element();
    };
    if list.is_empty() {
        return div()
            .my(px(13.))
            .text_size(px(13.))
            .text_color(c(0x666666))
            .child(t::settings_blocked_none())
            .into_any_element();
    }
    let scroll = if s.slim { &s.slim_scroll } else { &s.scroll };
    crate::nearview::rows("settings-blocked", scroll, list.len(), 50., |i| {
            let u = &list[i];
            let npub = u.npub.clone();
            let avatar = match &u.avatar {
                Some(p) => img(p.clone()).object_fit(gpui::ObjectFit::Cover)
                    .size(px(30.))
                    .rounded_full()
                    .flex_shrink_0()
                    .into_any_element(),
                None => img(crate::theme::user_face())
                    .size(px(30.))
                    .rounded_full()
                    .flex_shrink_0()
                    .into_any_element(),
            };
            let name: AnyElement = if u.veiled {
                div().child(u.name.clone()).into_any_element()
            } else if !u.name.is_empty() {
                div()
                    .flex()
                    .gap(px(4.))
                    .child(u.name.clone())
                    .child(
                        div()
                            .opacity(0.4)
                            .text_size(px(12.))
                            .child(format!("({})", &u.npub[..8.min(u.npub.len())])),
                    )
                    .into_any_element()
            } else {
                div()
                    .child(format!("{}...", &u.npub[..20.min(u.npub.len())]))
                    .into_any_element()
            };
            div()
                .h(px(50.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_between()
                .px(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .min_w_0()
                        .flex_1()
                        .child(avatar)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(14.))
                                .text_color(c(0xdddddd))
                                .child(name),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("unblock-{}", u.npub)))
                        .px(px(10.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(c(crate::timeline::DANGER))
                        .text_size(px(13.))
                        .text_color(c(crate::timeline::DANGER))
                        .hover(|d| d.bg(c(crate::timeline::DANGER).opacity(0.15)))
                        .cursor_pointer()
                        .on_click(click(on, move || Act::Unblock(npub.clone())))
                        .child(t::settings_unblock()),
                )
                .into_any_element()
        })
        .into_any_element()
}

/// `.st-page .cancel-btn`: the small grey button.
fn small_button(
    id: &'static str,
    label: impl Into<SharedString>,
    act: impl Fn() -> Act + 'static,
    on: &OnAct,
) -> AnyElement {
    div()
        .id(id)
        .h(px(32.))
        .px(px(14.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .border_1()
        .border_color(c(0x333333))
        .bg(c(0x262626))
        .hover(|d| d.bg(c(0x333333)))
        .text_size(px(12.))
        .text_color(c(0xffffff))
        .cursor_pointer()
        .on_click(click(on, act))
        .child(label.into())
        .into_any_element()
}

fn danger_button(on: &OnAct) -> AnyElement {
    div()
        .id("logout-btn")
        .h(px(32.))
        .px(px(14.))
        .pt(px(2.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(6.))
        .border_1()
        .border_color(c(crate::timeline::DANGER))
        .text_size(px(12.))
        .text_color(c(0xffffff))
        .cursor_pointer()
        .hover(|d| d.opacity(0.75))
        .on_click(click(on, || Act::Logout))
        .child(
            svg()
                .path("icons/vector_warning.svg")
                .size(px(18.))
                .mt(px(-2.))
                .text_color(c(crate::timeline::DANGER)),
        )
        .child(t::settings_logout())
        .into_any_element()
}

fn notif_privacy() -> &'static [crate::kit::Choice] {
    crate::kit::choices("notif_privacy", || vec![
        crate::kit::Choice { value: "full", label: crate::kit::interned(&t::settings_notif_privacy_full()) },
        crate::kit::Choice { value: "hide_content", label: crate::kit::interned(&t::settings_notif_privacy_hide_content()) },
        crate::kit::Choice { value: "hide_sender", label: crate::kit::interned(&t::settings_notif_privacy_hide_sender()) },
        crate::kit::Choice { value: "hide_all", label: crate::kit::interned(&t::settings_notif_privacy_hide_all()) },
    ])
}

fn auto_lock_choices() -> &'static [crate::kit::Choice] {
    crate::kit::choices("auto_lock", || {
        crate::autolock::MINUTES
            .iter()
            .map(|&m| crate::kit::Choice {
                value: crate::kit::interned(&m.to_string()),
                label: crate::kit::interned(&match m {
                    0 => t::settings_auto_lock_off(),
                    m if m % 60 == 0 => t::time_hours(u64::from(m / 60)),
                    m => t::time_minutes(u64::from(m)),
                }),
            })
            .collect()
    })
}

fn sounds() -> &'static [crate::kit::Choice] {
    crate::kit::choices("sounds", || vec![
        crate::kit::Choice { value: "default", label: "Prélude" /* i18n-exempt: a sound is named */ },
        crate::kit::Choice { value: "techno", label: "Techno" /* i18n-exempt */ },
        crate::kit::Choice { value: "none", label: crate::kit::interned(&t::settings_notif_sound_none()) },
        crate::kit::Choice { value: "custom", label: crate::kit::interned(&t::settings_notif_sound_custom()) },
    ])
}

impl Settings {
    /// The sound dropdown's value: Custom while a file is still being picked.
    pub fn sound_choice(&self) -> &'static str {
        match self.notif_sound.as_str() {
            _ if self.sound_custom => "custom",
            "techno" => "techno",
            "none" => "none",
            s if s.starts_with("custom:") => "custom",
            _ => "default",
        }
    }
}

fn dropdown(
    id: &'static str,
    choices: &'static [crate::kit::Choice],
    value: &str,
    s: &Settings,
    on: &OnAct,
) -> AnyElement {
    dropdown_w(id, 230., choices, value, s, on)
}

/// At least `width`, wider when a choice needs it; see [`pick_box`].
fn dropdown_w(
    id: &'static str,
    width: f32,
    choices: &'static [crate::kit::Choice],
    value: &str,
    s: &Settings,
    on: &OnAct,
) -> AnyElement {
    pick_box(natural(choices, 12., false, width), crate::kit::select_with(
        id,
        f32::INFINITY,
        12.,
        choices,
        &[],
        value,
        s.open_select == Some(id),
        {
            let on = on.clone();
            move |w, cx| on(Act::Select(id), w, cx)
        },
        {
            let on = on.clone();
            move |v, w, cx| on(Act::Pick(id, v), w, cx)
        },
    ))
    .into_any_element()
}

fn notifications_block(s: &Settings, on: &OnAct) -> AnyElement {
    let privacy = dropdown("notif-privacy", notif_privacy(), &s.notif_privacy, s, on);
    let choice = s.sound_choice();
    let preview = div()
        .id("notif-preview")
        .tip(t::settings_notif_sound_preview())
        .w(px(28.))
        .h(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .opacity(0.75)
        .hover(|d| d.opacity(1.))
        .cursor_pointer()
        .on_click(click(on, || Act::PreviewSound))
        .child(
            svg()
                .path("icons/speaker_volume.svg")
                .size(px(18.))
                .text_color(c(0xffffff)),
        );
    let push = s.push.map(|state| {
        use crate::backend::push::Push;
        let enabled = state == Push::On;
        let switch = toggle("tg-push", enabled, s.flipped.contains("push"), click(on, move || Act::Push(!enabled)));
        toggle_row(
            "push",
            t::settings_toggle_push(),
            Some(Box::new(click(on, || Act::Help("push")))),
            div().when(state == Push::Busy, |d| d.opacity(0.5).block_mouse_except_scroll()).child(switch).into_any_element(),
            false,
        )
    });
    let mut col = div()
        .flex()
        .flex_col()
        .children(push)
        .children(NOTIFY.iter().map(|t| row(s, t.key, on, false)))
        .child(
            // `#notif-privacy-group` keeps the form group's 15px.
            fit(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(16.))
                    .line_height(px(19.))
                    .text_color(c(0xffffff))
                    .child(div().min_w_0().flex_shrink(1.).child(t::settings_notif_privacy()))
                    .child(info(
                        "notif-privacy-info",
                        click(on, || Act::Help("notifPrivacy")),
                    )),
                privacy,
            )
            .mb(px(15.)),
        )
        .child(
            fit(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_grow(1.)
                            .min_w_0()
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .text_color(c(0xffffff))
                            .child(t::settings_notif_sound()),
                    )
                    .child(preview),
                dropdown("notif-sound", sounds(), choice, s, on),
            )
            .gap_x(px(8.))
            .when(choice == "custom", |d| d.mb(px(15.))),
        );
    if choice == "custom" {
        let name = s
            .notif_sound
            .strip_prefix("custom:")
            .map(|p| {
                let file = std::path::Path::new(p)
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_else(|| t::settings_notif_sound_unknown().into());
                // `name_48000.raw` is the cache form; show the name as picked.
                match file
                    .strip_suffix(".raw")
                    .and_then(|f| f.rsplit_once('_'))
                    .filter(|(_, rate)| rate.bytes().all(|b| b.is_ascii_digit()))
                {
                    Some((stem, _)) => stem.to_string(),
                    None => file,
                }
            })
            .unwrap_or_else(|| t::settings_notif_sound_unpicked().into());
        // `.notif-custom-container`: its 20px top margin swallows the row's 15.
        col = col.child(
            div()
                .id("notif-sound-chip")
                .tip(t::settings_notif_sound_change())
                .mt(px(5.))
                .mb(px(15.))
                .flex()
                .items_center()
                .gap(px(10.))
                .py(px(12.))
                .pl(px(15.))
                .pr(px(12.))
                .rounded(px(25.))
                .border_1()
                .border_color(white_a(0.12))
                .bg(white_a(0.08))
                .hover(|d| d.bg(white_a(0.12)).border_color(white_a(0.2)))
                .cursor_pointer()
                .on_click(click(on, || Act::PickSound))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(20.))
                        .opacity(0.7)
                        .text_color(c(0xffffff))
                        .child("♪"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(14.))
                        .text_color(white_a(0.85))
                        .child(name),
                )
                .child(
                    div()
                        .id("notif-sound-clear")
                        .tip(t::settings_notif_sound_remove())
                        .size(px(20.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(white_a(0.15))
                        .text_size(px(14.))
                        .text_color(white_a(0.7))
                        .hover(|d| {
                            d.bg(c(crate::timeline::DANGER).opacity(0.1))
                                .text_color(c(crate::timeline::DANGER))
                        })
                        .on_click({
                            let on = on.clone();
                            move |_, w, cx| {
                                cx.stop_propagation();
                                on(Act::ClearSound, w, cx)
                            }
                        })
                        .child("×"),
                ),
        );
    }
    col.into_any_element()
}

pub struct StoreCat {
    pub name: Label,
    pub exts: &'static [&'static str],
    /// A synthetic bucket: `/cache` or `/ai_models`.
    pub key: Option<&'static str>,
    pub title: Label,
    /// The delete popup's first paragraph, given the slice's size.
    pub text: fn(&str) -> SharedString,
    pub again: Label,
}

pub const STORE_CATS: [StoreCat; 7] = [
    StoreCat {
        name: t::settings_storage_images,
        exts: &[
            "jpg", "jpeg", "png", "gif", "bmp", "webp", "jxl", "svg", "avif", "heic", "heif", "tif",
            "tiff", "ico",
        ],
        key: None,
        title: t::settings_storage_images_ask,
        text: |size| t::settings_storage_images_text(size),
        again: t::settings_storage_images_again,
    },
    StoreCat {
        name: t::settings_storage_video,
        exts: &[
            "mp4", "mov", "avi", "mkv", "flv", "wmv", "3gp", "webm", "m4v", "mpeg", "mpg",
        ],
        key: None,
        title: t::settings_storage_video_ask,
        text: |size| t::settings_storage_video_text(size),
        again: t::settings_storage_video_again,
    },
    StoreCat {
        name: t::settings_storage_audio,
        exts: &[
            "mp3", "wav", "ogg", "oga", "opus", "flac", "m4a", "aac", "weba", "wma", "aiff",
        ],
        key: None,
        title: t::settings_storage_audio_ask,
        text: |size| t::settings_storage_audio_text(size),
        again: t::settings_storage_audio_again,
    },
    StoreCat {
        name: t::settings_storage_apps,
        exts: &["xdc", "jsdos"],
        key: None,
        title: t::settings_storage_apps_ask,
        text: |size| t::settings_storage_apps_text(size),
        again: t::settings_storage_apps_again,
    },
    StoreCat {
        name: t::settings_storage_ai,
        exts: &[],
        key: Some("/ai_models"),
        title: t::settings_storage_ai_ask,
        text: |size| t::settings_storage_ai_text(size),
        again: t::settings_storage_ai_again,
    },
    StoreCat {
        name: t::settings_storage_cache,
        exts: &[],
        key: Some("/cache"),
        title: t::settings_storage_cache_ask,
        text: |size| t::settings_storage_cache_text(size),
        again: t::settings_storage_cache_again,
    },
    StoreCat {
        name: t::settings_storage_files,
        exts: &[],
        key: None,
        title: t::settings_storage_files_ask,
        text: |size| t::settings_storage_files_text(size),
        again: t::settings_storage_files_again,
    },
];

/// Slice colours rank by size: the largest is always purple.
const RAMP: [u32; 7] = [
    0x9d5df9, 0x5ec4f7, 0x4ad99d, 0xfba35b, 0xfbc85b, 0xfc595c, 0xb2b2b2,
];
const R_OUT: f32 = 96.;
const R_IN: f32 = 57.;
const GAP: f32 = 5.;
/// Slivers keep this floor so they stay visible, paid for by the largest slice.
const MIN_SWEEP: f32 = 0.13;

pub struct Segment {
    pub cat: usize,
    pub size: u64,
    pub color: u32,
    pub a0: f32,
    pub a1: f32,
    pub pct: f32,
}

fn owner(key: &str) -> usize {
    STORE_CATS
        .iter()
        .position(|c| c.key == Some(key) || c.exts.contains(&key))
        .unwrap_or(STORE_CATS.len() - 1)
}

pub fn segments(dist: &HashMap<String, u64>) -> Vec<Segment> {
    let mut sizes = [0u64; 7];
    for (k, b) in dist {
        sizes[owner(k)] += b;
    }
    let mut segs: Vec<(usize, u64)> = sizes
        .iter()
        .enumerate()
        .filter(|(_, s)| **s > 0)
        .map(|(i, s)| (i, *s))
        .collect();
    segs.sort_by(|a, b| b.1.cmp(&a.1));
    let total: u64 = segs.iter().map(|s| s.1).sum();
    let mut stolen = 0.;
    let mut sweeps: Vec<f32> = segs
        .iter()
        .map(|(_, s)| {
            let a = TAU * (*s as f32 / total as f32);
            if a < MIN_SWEEP {
                stolen += MIN_SWEEP - a;
                MIN_SWEEP
            } else {
                a
            }
        })
        .collect();
    if let Some(first) = sweeps.first_mut() {
        *first -= stolen;
    }
    let mut angle = 0.;
    segs.iter()
        .enumerate()
        .map(|(i, (cat, size))| {
            let a0 = angle;
            angle += sweeps[i];
            Segment {
                cat: *cat,
                size: *size,
                color: RAMP[i.min(RAMP.len() - 1)],
                a0,
                a1: angle,
                pct: *size as f32 / total as f32 * 100.,
            }
        })
        .collect()
}

/// The extensions a slice clears: its own, or for the rest bucket, exactly those it counted.
pub fn slice_exts(cat: usize, dist: &HashMap<String, u64>) -> Vec<String> {
    let c = &STORE_CATS[cat];
    if !c.exts.is_empty() {
        return c.exts.iter().map(|e| e.to_string()).collect();
    }
    dist.keys().filter(|k| owner(k) == cat).cloned().collect()
}

/// The slice under a window point, by angle, so a gap belongs to its neighbour.
pub fn slice_at(
    bounds: gpui::Bounds<gpui::Pixels>,
    at: gpui::Point<gpui::Pixels>,
    segs: &[Segment],
) -> Option<usize> {
    let scale = 200. / f32::from(bounds.size.width).max(1.);
    let vx = f32::from(at.x - bounds.origin.x) * scale - 100.;
    let vy = f32::from(at.y - bounds.origin.y) * scale - 100.;
    let dist = vx.hypot(vy);
    if dist < R_IN - 2. || dist > R_OUT + 6. || segs.is_empty() {
        return None;
    }
    let mut a = vx.atan2(-vy);
    if a < 0. {
        a += TAU;
    }
    Some(segs.iter().rposition(|s| a >= s.a0).unwrap_or(0))
}

/// Binary units, with three whole digits trimmed to none after the point: the ring is full.
fn ring_size(n: u64) -> String {
    let s = crate::media::format_bytes(n);
    if s.split(' ')
        .next()
        .and_then(|v| v.parse::<f32>().ok())
        .is_some_and(|v| v >= 100.)
    {
        crate::media::format_bytes_with(n as f64, 0, false)
    } else {
        s
    }
}

fn donut(s: &Settings, on: &OnAct) -> AnyElement {
    let dist = s.storage.clone().unwrap_or_default();
    let segs = segments(&dist);
    let total: u64 = segs.iter().map(|g| g.size).sum();
    let view = s.donut.hover.or(s.donut.picked).filter(|i| *i < segs.len());
    let delete = s.donut.picked.is_some() && view == s.donut.picked;
    let (value, label) = match view {
        Some(i) => {
            let g = &segs[i];
            let name = (STORE_CATS[g.cat].name)();
            let label = if g.pct < 1. {
                t::settings_storage_slice(&name, "<1")
            } else {
                t::settings_storage_slice(&name, g.pct.round() as u32)
            };
            (ring_size(g.size), label)
        }
        None => (ring_size(total), t::settings_storage_total()),
    };
    let paint: Vec<(f32, f32, u32, bool, bool)> = segs
        .iter()
        .enumerate()
        .map(|(i, g)| {
            (
                g.a0,
                g.a1,
                g.color,
                view == Some(i),
                view.is_some() && view != Some(i),
            )
        })
        .collect();
    let loaded = s.storage.is_some();
    let cell = s.donut.bounds.clone();
    let since = s.donut.since.clone();
    let chart = canvas(
        move |bounds, _, _| cell.set(Some(bounds)),
        move |bounds: gpui::Bounds<gpui::Pixels>, _, window, _| {
            let k = f32::from(bounds.size.width) / 200.;
            let o = bounds.origin;
            let ring =
                |a0: f32, a1: f32, gap: bool, pop: f32| -> Option<gpui::Path<gpui::Pixels>> {
                    let (g_out, g_in) = if gap {
                        (GAP / 2. / R_OUT, GAP / 2. / R_IN)
                    } else {
                        (0., 0.)
                    };
                    let at = |r: f32, a: f32| {
                        gpui::point(
                            o.x + px((100. + r * pop * a.sin()) * k),
                            o.y + px((100. - r * pop * a.cos()) * k),
                        )
                    };
                    let arc = |r: f32, from: f32, to: f32| -> Vec<gpui::Point<gpui::Pixels>> {
                        let steps = (((to - from).abs() / TAU) * 128.).ceil().max(2.) as usize;
                        (0..=steps)
                            .map(|j| at(r, from + (to - from) * j as f32 / steps as f32))
                            .collect()
                    };
                    let mut pts = arc(R_OUT, a0 + g_out, a1 - g_out);
                    let mut inner = arc(R_IN, a0 + g_in, a1 - g_in);
                    inner.reverse();
                    pts.extend(inner);
                    let mut b = PathBuilder::fill();
                    b.add_polygon(&pts, true);
                    b.build().ok()
                };
            if !loaded {
                return;
            }
            if paint.is_empty() {
                if let Some(p) = ring(0., TAU, false, 1.) {
                    window.paint_path(p, white_a(0.07));
                }
                return;
            }
            let lone = paint.len() == 1;
            let at = since.get().unwrap_or_else(|| {
                let now = web_time::Instant::now();
                since.set(Some(now));
                now
            });
            let gone = at.elapsed().as_secs_f32();
            let ease = crate::kit::bezier(0.22, 1., 0.36, 1.);
            for (i, (a0, a1, color, pop, dim)) in paint.iter().enumerate() {
                let t = ((gone - i as f32 * 0.055) / 0.5).clamp(0., 1.);
                if t < 1. {
                    window.request_animation_frame();
                }
                let grow = ease(t);
                let pop_k = if *pop { 1.05 } else { 1. } * (0.55 + 0.45 * grow);
                let mut col = c(*color);
                if *pop {
                    col.l = (col.l * 1.12).min(1.);
                }
                if *dim {
                    col = col.opacity(0.35);
                }
                col = col.opacity(grow.min(1.));
                if let Some(p) = ring(*a0, if lone { TAU } else { *a1 }, !lone, pop_k) {
                    window.paint_path(p, col);
                }
            }
        },
    )
    .size_full();
    let hovering = view.is_some() && s.donut.hover.is_some();
    let hover = s.donut.hover;
    let bounds = s.donut.bounds.clone();
    let seg_angles: Vec<Segment> = segments(&dist);
    let seg_click: Vec<Segment> = segments(&dist);
    let ring_el = div()
        .id("storage-donut")
        .size(px(220.))
        .flex_shrink_0()
        .relative()
        .when(hovering, |d| d.cursor_pointer())
        .on_mouse_move({
            let on = on.clone();
            let bounds = bounds.clone();
            move |e: &gpui::MouseMoveEvent, w, cx| {
                let at = bounds
                    .get()
                    .and_then(|b| slice_at(b, e.position, &seg_angles));
                if at != hover {
                    on(Act::DonutHover(at), w, cx);
                }
            }
        })
        .on_hover({
            let on = on.clone();
            move |inside: &bool, w, cx| {
                if !*inside {
                    on(Act::DonutHover(None), w, cx)
                }
            }
        })
        .on_click({
            let on = on.clone();
            move |e: &gpui::ClickEvent, w, cx| {
                if let Some(i) = bounds
                    .get()
                    .and_then(|b| slice_at(b, e.position(), &seg_click))
                {
                    on(Act::DonutPick(i), w, cx)
                }
            }
        })
        .child(chart)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_size(px(24.))
                        .line_height(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0xffffff))
                        .child(value),
                )
                .when(!delete, |d| {
                    d.child(
                        div()
                            .mt(px(1.))
                            .max_w(px(100.))
                            .text_size(px(12.))
                            .line_height(px(14.))
                            .text_color(c(0x5b6060))
                            .child(label),
                    )
                })
                .when(delete, |d| {
                    let danger = c(crate::timeline::DANGER);
                    d.child(
                        div()
                            .id("storage-donut-delete")
                            .mt(px(5.))
                            .px(px(14.))
                            .py(px(4.))
                            .rounded_full()
                            .border_1()
                            .border_color(danger.opacity(0.55))
                            .bg(danger.opacity(0.18))
                            .hover(|h| h.bg(danger.opacity(0.4)).border_color(danger))
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(0xffffff))
                            .when(s.donut.busy, |b| b.opacity(0.5))
                            .when(!s.donut.busy, |b| {
                                b.cursor_pointer().on_click(click(on, || Act::DonutDelete))
                            })
                            .child(if s.donut.busy {
                                t::settings_storage_deleting()
                            } else {
                                t::settings_storage_delete()
                            }),
                    )
                }),
        );
    // Four rows a column, filled top to bottom.
    let legend = div()
        .flex()
        .gap(px(40.))
        .children(segs.chunks(4).enumerate().map(|(col, chunk)| {
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .children(chunk.iter().enumerate().map(|(row, g)| {
                    let i = col * 4 + row;
                    let on_enter = on.clone();
                    div()
                        .id(SharedString::from(format!("legend-{i}")))
                        .h(px(24.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .cursor_pointer()
                        .text_size(px(16.))
                        .text_color(c(0xffffff))
                        .when(view.is_some() && view != Some(i), |d| d.opacity(0.4))
                        .on_hover(move |inside: &bool, w, cx| {
                            on_enter(Act::DonutHover(if *inside { Some(i) } else { None }), w, cx)
                        })
                        .on_click(click(on, move || Act::DonutPick(i)))
                        .child(
                            div()
                                .size(px(14.))
                                .rounded(px(4.))
                                .flex_shrink_0()
                                .bg(c(g.color)),
                        )
                        .child((STORE_CATS[g.cat].name)())
                }))
        }));
    div()
        .mb(px(20.))
        .pb(px(28.))
        .border_b_1()
        .border_color(c(0x262626))
        .flex()
        // `.sm-page` stacks the chart over its legend.
        .when(crate::theme::is_slim(), |d| d.flex_col())
        .items_center()
        .justify_between()
        .gap(px(48.))
        .child(ring_el)
        .child(legend)
        .into_any_element()
}

/// The auto-download limits on offer, in MB.
fn limits() -> &'static [crate::kit::Choice] {
    crate::kit::choices("limits", || {
        [("1048576", 1), ("5242880", 5), ("10485760", 10), ("26214400", 25), ("52428800", 50), ("104857600", 100)]
            .into_iter()
            .map(|(value, mb)| crate::kit::Choice { value, label: crate::kit::interned(&t::settings_storage_megabytes(mb)) })
            .collect()
    })
}

fn video_qualities() -> &'static [crate::kit::Choice] {
    crate::kit::choices("video_qualities", || {
        let q = |value, label: SharedString| crate::kit::Choice { value, label: crate::kit::interned(&label) };
        vec![
            q("small", t::settings_video_quality_small()),
            q("balanced", t::settings_video_quality_balanced()),
            q("high", t::settings_video_quality_high()),
            q("original", t::settings_video_quality_original()),
        ]
    })
}

fn storage_block(s: &Settings, on: &OnAct) -> AnyElement {
    let auto = s.on.get("auto_download_enabled").copied().unwrap_or(true);
    let limit = s.auto_limit.to_string();
    let select = pick_box(natural(limits(), 12., false, 120.), crate::kit::select_with(
        "auto-limit",
        f32::INFINITY,
        12.,
        limits(),
        &[],
        &limit,
        auto && s.open_select == Some("auto-limit"),
        {
            let on = on.clone();
            move |w, cx| on(Act::Select("auto-limit"), w, cx)
        },
        {
            let on = on.clone();
            move |v, w, cx| on(Act::Pick("auto-limit", v), w, cx)
        },
    ))
    .into_any_element();
    let clear = small_button(
        "clear-storage",
        if s.clearing { t::settings_storage_clearing() } else { t::settings_storage_clear() },
        || Act::ClearStorage,
        on,
    );
    div()
        .flex()
        .flex_col()
        .child(donut(s, on))
        .child(row(s, "auto_download_enabled", on, false))
        .child(
            div()
                .when(!auto, |d| d.opacity(0.45).block_mouse_except_scroll())
                .child(line(
                    "auto-limit",
                    t::settings_auto_download_limit(),
                    Some("autoDownloadLimit"),
                    select,
                    on,
                )),
        )
        // The next group's 15px top margin outweighs the line's 10.
        .child(div().mt(px(5.)).child(row(s, "keep_media", on, false)))
        .when(shows_plain(s), |d| d.child(div().mt(px(5.)).child(row(s, "keep_unencrypted", on, false))))
        .when(cfg!(target_os = "android"), |d| d.child(div().mt(px(5.)).child(row(s, "gallery_shown", on, false))))
        .when(crate::message::video_compression::available(), |d| {
            let select = pick_box(natural(video_qualities(), 12., false, 120.), crate::kit::select_with(
                "video-quality",
                f32::INFINITY,
                12.,
                video_qualities(),
                &[],
                &s.video_quality,
                s.open_select == Some("video-quality"),
                {
                    let on = on.clone();
                    move |w, cx| on(Act::Select("video-quality"), w, cx)
                },
                {
                    let on = on.clone();
                    move |v, w, cx| on(Act::Pick("video-quality", v), w, cx)
                },
            ))
            .into_any_element();
            d.child(line("video-quality", t::settings_video_quality(), Some("videoQuality"), select, on))
        })
        .when_some(s.moving.as_ref(), |d, (count, plain)| {
            d.child(line(
                "moving",
                if *plain { t::settings_storage_decrypting() } else { t::settings_storage_moving() },
                None,
                div().child(count.clone()).into_any_element(),
                on,
            ))
        })
        .child(line(
            "clear",
            t::settings_clear_storage(),
            Some("clearStorage"),
            clear,
            on,
        ))
        .into_any_element()
}

/// Keep Unencrypted shows under Keep Files, for Advanced Mode or once it is on.
fn shows_plain(s: &Settings) -> bool {
    let on = |k| s.on.get(k).copied().unwrap_or(false);
    on("keep_media") && (on("advanced") || on("keep_unencrypted"))
}

/// `.st-btn`: the small grey button.
fn st_btn(
    id: &'static str,
    label: impl Into<SharedString>,
    act: impl Fn() -> Act + 'static,
    on: &OnAct,
) -> AnyElement {
    small_button(id, label, act, on)
}

/// `.st-row`: a label with its explainer, an action flush right.
fn st_row(
    id: &'static str,
    label: impl Into<SharedString>,
    help: &'static str,
    action: AnyElement,
    on: &OnAct,
) -> AnyElement {
    let name = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(16.))
        .line_height(px(24.))
        .text_color(c(0xffffff))
        .child(div().min_w_0().flex_shrink(1.).child(label.into()))
        .child(info(
            SharedString::from(format!("{id}-info")),
            click(on, move || Act::Help(help)),
        ));
    fit(name, action).mb(px(10.)).into_any_element()
}

/// A connection's state in words, with its icon: `.st-page .relay-status`.
pub fn relay_status(tone: &str, text: impl Into<SharedString>) -> AnyElement {
    let (color, icon) = match tone {
        "connected" => (c(ACCENT), "icons/check-circle.svg"),
        "disconnected" | "terminated" | "banned" => {
            (c(crate::timeline::DANGER), "icons/cancel.svg")
        }
        "disabled" => (c(0xb2b2b2), "icons/disable.svg"),
        "connecting" => (c(0xffc107), "icons/clock.svg"),
        "pending" => (c(0x9c27b0), "icons/clock.svg"),
        "sleeping" => (c(0x6495ed), "icons/clock.svg"),
        _ => (c(0x808080), "icons/clock.svg"),
    };
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(6.))
        .text_size(px(16.))
        .line_height(px(19.))
        .text_color(color)
        .child(
            svg()
                .path(icon)
                .size(px(16.))
                .flex_shrink_0()
                .text_color(color),
        )
        .child(text.into())
        .into_any_element()
}

/// The relay list's word for a socket state.
pub fn said(status: &str) -> SharedString {
    match status {
        "initialized" => return t::settings_relay_initialized(),
        "pending" => return t::settings_relay_pending(),
        "connecting" => return t::settings_relay_connecting(),
        "connected" => return t::settings_relay_connected(),
        "disconnected" => return t::settings_relay_disconnected(),
        "terminated" => return t::settings_relay_terminated(),
        "shutdown" => return t::settings_relay_shutdown(),
        "banned" => return t::settings_relay_banned(),
        "sleeping" => return t::settings_relay_sleeping(),
        "disabled" => return t::settings_relay_disabled(),
        _ => {}
    }
    let mut ch = status.chars();
    ch.next()
        .map(|f| f.to_uppercase().collect::<String>() + ch.as_str())
        .unwrap_or_default()
        .into()
}

/// A media server's state in words; core's own label for one this doesn't know.
fn server_said(state: &str, label: &str) -> SharedString {
    match state {
        "online" => t::settings_server_online(),
        "offline" => t::settings_server_offline(),
        "maxed" => t::settings_server_maxed(),
        "no_access" => t::settings_server_no_access(),
        "untested" => t::settings_server_untested(),
        "disabled" => t::settings_server_disabled(),
        _ => label.to_string().into(),
    }
}

/// Where a row came from: `default` outlined, `custom` filled.
fn origin_pill(default: bool) -> impl IntoElement {
    div()
        .min_w(px(64.))
        .h(px(32.))
        .px(px(10.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .when(default, |d| d.border_color(c(0x474747)))
        .when(!default, |d| d.border_color(c(0x333333)).bg(c(0x333333)))
        .text_size(px(12.))
        .text_color(c(0xb2b2b2))
        .child(if default { t::settings_origin_default() } else { t::settings_origin_custom() })
}

pub fn host(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.trim_end_matches('/').to_string()
}

/// `.st-page .relay-item`: flat, full width past the column's edges, lit on hover.
fn net_row(
    id: SharedString,
    enabled: bool,
    act: impl Fn() -> Act + 'static,
    on: &OnAct,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .mx(px(-8.))
        .mb(px(2.))
        .h(px(44.))
        .px(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .rounded(px(6.))
        .cursor_pointer()
        .hover(|d| d.bg(c(0x171717)))
        .when(!enabled, |d| d.opacity(0.55))
        .on_click(click(on, act))
}

fn relays_block(s: &Settings, on: &OnAct) -> AnyElement {
    let mut col = div().flex().flex_col().child(st_row(
        "relays",
        t::settings_add_relay(),
        "relays",
        st_btn("add-relay", t::settings_add_relay_button(), || Act::AddRelay, on),
        on,
    ));
    for r in s.relays.iter().flatten() {
        let mut content = div()
            .map(|d| if s.phone { d.flex_grow(1.).flex_shrink(1.).flex_basis(gpui::relative(0.4)).min_w(gpui::relative(0.4)) } else { d.flex_1().min_w_0() })
            .flex()
            .items_center()
            .gap(px(12.));
        if !r.is_default && r.mode != "both" {
            content = content.child(
                div()
                    .px(px(6.))
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(ca(139, 92, 246, 0.2))
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(0x8b5cf6))
                    .child(if r.mode == "read" { "R" } else { "W" }),
            );
        }
        let info = crate::relayinfo::get(&r.url);
        content = content
            .child(origin_pill(r.is_default))
            .child(
                div()
                    .size(px(22.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(match info.as_ref().and_then(|m| m.icon.clone()) {
                        Some(pic) => crate::pic::img(pic)
                            .size_full()
                            .rounded(px(5.))
                            .object_fit(gpui::ObjectFit::Cover)
                            .into_any_element(),
                        None => svg()
                            .path("icons/globe.svg")
                            .size(px(16.))
                            .text_color(c(0x7a7a7a))
                            .into_any_element(),
                    }),
            )
            .child(
                div()
                    .id("relay-url")
                    .tip(r.url.clone())
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .mr(px(15.))
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .text_color(c(0xffffff))
                    .child(info.and_then(|m| m.name).unwrap_or_else(|| host(&r.url))),
            );
        col = col.child(
            net_row(
                SharedString::from(format!("relay-{}", r.url)),
                r.enabled,
                {
                    let u = r.url.clone();
                    move || Act::OpenRelay(u.clone())
                },
                on,
            )
            .child(content)
            .child({
                let right = div().ml(px(10.)).flex().items_center();
                match s.book.tag(&r.url).filter(|_| r.enabled) {
                    Some(t) => right.child(crate::routes::tag_status(&t, s.phone)),
                    None => right
                        .children(s.book.badge(&r.url).filter(|_| r.enabled).map(|b| div().mr(px(8.)).child(crate::routes::badge(&b, s.phone))))
                        .child(relay_status(r.status, said(r.status))),
                }
            }),
        );
    }
    col.into_any_element()
}

fn servers_block(s: &Settings, on: &OnAct) -> AnyElement {
    let mut col = div().flex().flex_col().child(st_row(
        "servers",
        t::settings_add_server(),
        "servers",
        st_btn("add-server", t::settings_add_server_button(), || Act::AddServer, on),
        on,
    ));
    for sv in s.servers.iter().flatten() {
        let content = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(origin_pill(sv.is_default))
            .child(
                div()
                    .id("server-url")
                    .tip(sv.url.clone())
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .mr(px(15.))
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .text_color(c(0xffffff))
                    .child(host(&sv.url)),
            );
        let mut right = div().flex().items_center();
        let tag = s.book.tag(&sv.url).filter(|_| sv.enabled);
        if let Some(t) = &tag {
            right = right.child(crate::routes::tag_status(t, s.phone));
        } else if let Some(b) = s.book.badge(&sv.url).filter(|_| sv.enabled) {
            right = right.child(crate::routes::badge(&b, s.phone));
        }
        if let Some(ms) = sv.status.latency_ms.filter(|_| sv.enabled && tag.is_none()) {
            right = right.child(
                div()
                    .mr(px(8.))
                    .text_size(px(11.))
                    .line_height(px(24.))
                    .opacity(0.45)
                    .text_color(c(0xffffff))
                    .child(t::settings_latency(ms)),
            );
        }
        if tag.is_none() {
            right = right.child(relay_status(sv.status.tone, server_said(sv.status.state, sv.status.label)));
        }
        col = col.child(
            net_row(
                SharedString::from(format!("server-{}", sv.url)),
                sv.enabled,
                {
                    let u = sv.url.clone();
                    move || Act::OpenServer(u.clone())
                },
                on,
            )
            .child(content)
            .child(right),
        );
    }
    col.into_any_element()
}

fn span(ms: i64) -> SharedString {
    let s = (ms.unsigned_abs() as f64 / 1000.).round() as u64;
    if s < 90 {
        t::time_seconds(s)
    } else if s < 5400 {
        t::time_minutes((s as f64 / 60.).round() as u64)
    } else {
        t::time_hours((s as f64 / 3600.).round() as u64)
    }
}

fn clock_block(s: &Settings, on: &OnAct) -> AnyElement {
    let note = match &s.clock {
        Some(c) if c.checked_at == 0 => t::settings_clock_checking(),
        None => t::settings_clock_checking(),
        Some(c) if c.agreeing < 3 => t::settings_clock_too_few(),
        Some(c) if c.measured_offset_ms == 0 => t::settings_clock_matches(),
        Some(c) => {
            let apart = span(c.measured_offset_ms);
            match (c.measured_offset_ms > 0, c.decentralised) {
                (true, true) => t::settings_clock_slow_fixed(&apart),
                (false, true) => t::settings_clock_fast_fixed(&apart),
                (true, false) => t::settings_clock_slow(&apart),
                (false, false) => t::settings_clock_fast(&apart),
            }
        }
    };
    div()
        .flex()
        .flex_col()
        .child(row(s, "clock_decentralised", on, false))
        // `.notif-note`: its -4px pulls it under the row's margin.
        .child(
            div()
                .mt(px(-4.))
                .mb(px(14.))
                .text_size(px(13.))
                .line_height(px(17.))
                .text_color(c(0x8a8a8a))
                .child(note),
        )
        .into_any_element()
}

/// `.sec-advanced-toggle`: the fold that keeps the raw keys out of the way.
fn advanced_fold(open: bool, on: &OnAct) -> AnyElement {
    div()
        .id("sec-advanced")
        .w_full()
        .h(px(33.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(0xb2b2b2))
        .hover(|d| d.text_color(c(0xffffff)))
        .cursor_pointer()
        .on_click(click(on, || Act::SecAdvanced))
        .child(
            svg()
                .path("icons/chevron-down.svg")
                .size(px(14.))
                .text_color(c(0xb2b2b2))
                .with_transformation(crate::kit::turn("sec-advanced-chevron", open, std::f32::consts::PI, 0.2, crate::kit::css_ease())),
        )
        .child(t::settings_security_advanced())
        .into_any_element()
}

/// `remote-signer-dot-pulse`: the connecting dot's glow breathes, as a sprite strip so a long
/// wait re-renders nothing.
fn connecting_dot() -> impl IntoElement {
    const SPAN: f32 = 1.2;
    let strip = crate::sprite::strip("signer-connecting", 2., 26, &crate::sprite::times(SPAN, 20.), SPAN, |t, buf, k| {
        let p = t / SPAN;
        let w = if p < 0.5 { p * 2. } else { (1. - p) * 2. };
        let w = w * w * (3. - 2. * w);
        crate::sprite::glow(buf, 13. * k, 13. * k, 4. * k, 3. * k, 0xf1c40f, 0.6 * w);
        crate::sprite::disc(buf, 13. * k, 13. * k, 4. * k, 0xf1c40f, 1.);
    });
    div().relative().flex_none().size(px(8.)).child(
        gpui::img(gpui::ImageSource::Render(strip)).id("signer-connecting").absolute().left(px(-9.)).top(px(-9.)).size(px(26.)),
    )
}

/// `.remote-signer-card`: who signs for this account, and a way to re-pair it.
fn signer_card(npub: &str, dot: &str, offline: bool, needs: Option<gpui::SharedString>, on: &OnAct) -> AnyElement {
    let short = if npub.len() > 18 { format!("{}…{}", &npub[..12], &npub[npub.len() - 6..]) } else { npub.to_string() };
    let (fill, glow) = match dot {
        "online" => (c(0x2ecc71), Some(ca(46, 204, 113, 0.55))),
        "offline" | "unpaired" => (c(0xe74c3c), Some(ca(231, 76, 60, 0.45))),
        "connecting" | "needs_auth" => (c(0xf1c40f), Some(ca(241, 196, 15, 0.6))),
        _ => (c(0x9aa0a6), None),
    };
    let dot = if dot == "connecting" {
        connecting_dot().into_any_element()
    } else {
        div()
            .size(px(8.))
            .flex_none()
            .rounded_full()
            .bg(fill)
            .when_some(glow, |d, g| {
                d.shadow(vec![gpui::BoxShadow { color: g, offset: gpui::point(px(0.), px(0.)), blur_radius: px(6.), spread_radius: px(0.), inset: false }])
            })
            .into_any_element()
    };
    // Its top margin collapses into the heading's.
    div()
        .mb(px(16.))
        .py(px(12.))
        .px(px(14.))
        .rounded(px(10.))
        .bg(white_a(0.03))
        .border_1()
        .border_color(white_a(0.08))
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(15.2))
                        .child(dot)
                        .child(if offline { t::settings_signer_offline() } else { t::settings_signer() }),
                )
                .child(
                    st_btn("signer-reauth", t::settings_signer_reauthorize(), || Act::Reauthorize, on),
                ),
        )
        .child(
            div()
                .mt(px(10.))
                .flex()
                .items_baseline()
                .gap(px(10.))
                .text_size(px(13.6))
                .line_height(px(24.))
                .child(div().w(px(70.)).flex_none().text_color(white_a(0.45)).child(t::settings_signer_key()))
                .child(
                    div()
                        .id("signer-npub")
                        .tip(npub.to_string())
                        .flex_1()
                        .font_family(crate::markdown::MONO)
                        .text_size(px(10.6))
                        .text_color(white_a(0.85))
                        .child(short),
                ),
        )
        .child(
            div()
                .mt(px(10.))
                .text_size(px(12.5))
                .line_height(px(17.5))
                .text_color(white_a(0.45))
                .child(if offline { t::settings_signer_offline_note() } else { t::settings_signer_note() }),
        )
        .children(needs.map(|needs| {
            div().id("signer-needs").mt(px(8.)).text_size(px(12.5)).line_height(px(17.5)).text_color(c(0xf1c40f)).child(needs)
        }))
        .into_any_element()
}

/// Vector's keyboard for secrets.
fn typing_rows(s: &Settings, on: &OnAct) -> Option<AnyElement> {
    if !crate::keyboard::SECRETS_HERE {
        return None;
    }
    let rows = TYPING.iter().map(|t| row(s, t.key, on, false));
    Some(div().flex().flex_col().child(group_label(&t::settings_group_keyboard(), false)).children(rows).into_any_element())
}

/// Auto-lock: the timeout, hidden locking and Lock Now. Without Local Encryption there is no
/// PIN to lock behind, so the rows stand greyed out under a note saying so.
fn auto_lock_rows(s: &Settings, enabled: bool, on: &OnAct) -> AnyElement {
    let hidden = s.on.get(crate::autolock::HIDDEN_KEY).copied().unwrap_or(false);
    let switch = toggle(
        "tg-auto-lock-hidden",
        hidden,
        s.flipped.contains(crate::autolock::HIDDEN_KEY),
        click(on, move || Act::Toggle(crate::autolock::HIDDEN_KEY, !hidden)),
    );
    let rows = div()
        .flex()
        .flex_col()
        .child(st_row("auto-lock", t::settings_auto_lock(), "autoLock", dropdown("auto-lock", auto_lock_choices(), &s.auto_lock, s, on), on))
        .child(toggle_row(
            "auto-lock-hidden",
            t::settings_toggle_auto_lock_hidden(),
            Some(Box::new(click(on, || Act::Help("autoLockHidden")))),
            switch.into_any_element(),
            false,
        ))
        .child(st_row("lock-now", t::settings_lock_now(), "lockNow", st_btn("lock-now-btn", t::settings_lock_now_btn(), || Act::LockNow, on), on));
    let mut group = div().flex().flex_col().child(group_label(&t::settings_group_auto_lock(), false));
    if !enabled {
        group = group
            .child(
                div()
                    .mb(px(10.))
                    .text_size(px(13.6))
                    .line_height(px(19.))
                    .text_color(white_a(0.45))
                    .child(t::settings_auto_lock_needs_encryption()),
            )
            .child(div().opacity(0.4).block_mouse_except_scroll().child(rows));
    } else {
        group = group.child(rows);
    }
    group.into_any_element()
}

fn security_block(s: &Settings, on: &OnAct) -> AnyElement {
    let enabled = s.on.get("encryption").copied().unwrap_or(false);
    let switch = toggle(
        "tg-encryption",
        enabled,
        s.flipped.contains("encryption"),
        click(on, move || Act::Toggle("encryption", !enabled)),
    );
    let mut col = div()
        .flex()
        .flex_col()
        .children(s.signer.as_ref().map(|(npub, dot)| signer_card(npub, dot, s.signer_offline, s.signer_needs.clone(), on)))
        .child(toggle_row(
        "encryption",
        t::settings_encryption(),
        Some(Box::new(click(on, || Act::Help("encryption")))),
        switch,
        false,
    ));
    // No keystore to hold a passwordless account's key: say so, quietly.
    #[cfg(not(target_family = "wasm"))]
    if !enabled && s.signer.is_none() && vector_core::device_key::keystore().is_none() {
        col = col.child(
            div()
                .mb(px(10.))
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(white_a(0.4))
                .child(t::settings_no_keystore()),
        );
    }
    let bio = s.sec_kind == "biometric";
    if enabled && (s.bio_supported || bio) {
        let (label, button) = match s.sec_kind.as_str() {
            "biometric" => (t::settings_unlock_biometrics(), t::settings_use_pin()),
            "password" => (t::settings_unlock_password(), t::settings_use_biometrics()),
            _ => (t::settings_unlock_pin(), t::settings_use_biometrics()),
        };
        col = col.child(st_row(
            "unlock-method",
            label,
            "unlockMethod",
            st_btn("unlock-method-btn", button, || Act::SwitchUnlock, on),
            on,
        ));
    }
    // A biometrics-only account has nothing to type; the unlock row switches it.
    if enabled && !bio {
        let (label, help) = if s.sec_kind == "password" {
            (t::settings_change_password(), "changePassword")
        } else {
            (t::settings_change_pin(), "changePin")
        };
        col = col.child(st_row(
            "change-cred",
            label,
            help,
            st_btn("change-cred-btn", t::settings_change(), || Act::ChangeCredential, on),
            on,
        ));
    }
    // An external signer keeps the identity key off this device, so Export and transfer go.
    if s.signer.is_some() {
        return col.child(auto_lock_rows(s, enabled, on)).children(typing_rows(s, on)).into_any_element();
    }
    col = col.child(st_row(
        "transfer",
        t::settings_transfer(),
        "transfer",
        st_btn("transfer-btn", t::settings_transfer_start(), || Act::Transfer, on),
        on,
    ));
    col = col.child(auto_lock_rows(s, enabled, on)).children(typing_rows(s, on));
    col = col.child(advanced_fold(s.sec_advanced, on));
    if s.sec_advanced {
        // `blockedFadeIn`
        col = col.child(crate::kit::rise(
            "sec-advanced-row",
            st_row("keys", t::settings_private_keys(), "exportAccount", st_btn("keys-btn", t::settings_private_keys_show(), || Act::ShowKeys, on), on),
            200,
            (0., -8., 1.),
            crate::kit::bezier(0.25, 0.1, 0.25, 1.),
        ));
    }
    col.into_any_element()
}

#[derive(Clone, Default, PartialEq)]
pub enum UpdPhase {
    #[default]
    Idle,
    Checking,
    /// A manual check that found nothing; it fades back to idle.
    NoUpdates,
    Available,
    /// The bundle coming down, in percent.
    Downloading(u8),
    /// Downloaded and verified: Restart Now puts it in place.
    Ready,
    /// Going into place.
    Installing,
    Error(String),
}

#[derive(Clone, Default)]
pub struct Updates {
    pub phase: UpdPhase,
    /// A check found nothing newer: outlives its status line until the next check.
    pub latest: bool,
    pub found: Option<(String, String)>,
    pub beta: bool,
    /// New releases are downloaded and installed without being asked for.
    pub auto: bool,
    /// What the system installer wants of the user, while it holds the update.
    pub note: Option<String>,
    pub over_restart: bool,
}

/// `.upd-card`: the standing, its lead coloured.
fn upd_card(lead: Option<(&str, gpui::Hsla)>, rest: &str) -> AnyElement {
    let mut text = String::new();
    let mut runs = Vec::new();
    if let Some((lead, color)) = lead {
        text.push_str(lead);
        runs.push((
            0..lead.len(),
            gpui::HighlightStyle {
                color: Some(color),
                ..Default::default()
            },
        ));
        text.push(' ');
    }
    text.push_str(rest);
    div()
        .w_full()
        .mb(px(16.))
        .px(px(20.))
        .py(px(14.))
        .border_1()
        .border_color(c(0x2c2c2c))
        .rounded(px(8.))
        .text_size(px(14.))
        .line_height(px(20.3))
        .text_color(c(0xb2b2b2))
        .child(gpui::StyledText::new(text).with_highlights(runs))
        .into_any_element()
}

impl Updates {
    /// An update was found and isn't installed yet: the phone keeps it in a card of its own.
    pub(crate) fn waiting(&self) -> bool {
        self.found.is_some() && self.phase != UpdPhase::NoUpdates
    }
}

/// One slot for the whole update, the same size from the button through the download and
/// verification to the restart, so nothing around it moves.
fn update_slot(u: &Updates, on: &OnAct) -> AnyElement {
    let android = cfg!(target_os = "android");
    let store = crate::backend::install::store();
    let button = |label: SharedString, glyph: Option<AnyElement>, act: fn() -> Act| {
        div()
            .id("update-btn")
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .rounded(px(10.))
            .bg(c(PRIMARY))
            .cursor_pointer()
            .hover(|d| d.opacity(0.88))
            .on_click(click(on, act))
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c(BADGE_INK))
            .children(glyph)
            .child(label)
    };
    let progress = |mark: AnyElement, title: SharedString, pct: Option<u8>| {
        div()
            .size_full()
            .px(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(10.))
            .border_1()
            .border_color(white_a(0.1))
            .text_size(px(15.))
            .text_color(c(0xffffff))
            .child(mark)
            .child(div().flex_1().min_w_0().truncate().child(title))
            .children(pct.map(|p| div().flex_shrink_0().text_color(white_a(0.6)).child(t::percent(p))))
            .into_any_element()
    };
    let busy = || crate::attachments::spinner(24., 3., 0.9, 0.25, white_a(0.15), c(PRIMARY));
    let slot = match u.phase {
        // All of it is in: the signature check and the write come before Ready.
        UpdPhase::Downloading(pct) if pct >= 100 => progress(busy(), t::file_stage_verifying(), None),
        UpdPhase::Downloading(pct) => progress(crate::attachments::ring(24., Some(pct as f32)), t::settings_update_downloading(), Some(pct)),
        // Android only reads the APK's certificate here; the system installs it.
        UpdPhase::Installing if android => progress(busy(), t::file_stage_verifying(), None),
        UpdPhase::Installing => progress(busy(), t::store_installing(), None),
        UpdPhase::Checking => progress(busy(), t::settings_update_checking(), None),
        UpdPhase::Ready => {
            let turned = crate::kit::turn("restart-glyph", u.over_restart, std::f32::consts::PI, 0.45, crate::kit::css_ease());
            let glyph = svg().path("icons/refresh.svg").size(px(16.)).flex_shrink_0().text_color(c(BADGE_INK)).with_transformation(turned);
            let hovered = on.clone();
            let label = if android { t::settings_update_install() } else { t::settings_update_restart() };
            button(label, Some(glyph.into_any_element()), || Act::RestartUpdate)
                .on_hover(move |over, window, cx| hovered(Act::OverRestart(*over), window, cx))
                .into_any_element()
        }
        // A failed download or install is tried again from here, not looked for again.
        UpdPhase::Available | UpdPhase::Error(_) => {
            let label = match store {
                Some(store) => t::settings_update_via(store),
                None if android => t::settings_update_download_install(),
                None => t::settings_update_download(),
            };
            button(label, None, || Act::CheckUpdates).into_any_element()
        }
        _ => button(t::settings_update_check(), None, || Act::CheckUpdates).into_any_element(),
    };
    let when = (u.auto && android).then(t::settings_update_on_idle).or_else(|| (u.auto && crate::backend::install::silent()).then(t::settings_update_on_quit));
    let under: Option<SharedString> = (u.phase == UpdPhase::Ready).then(|| u.note.clone().map(Into::into).or(when)).flatten();
    div()
        .w_full()
        .max_w(px(420.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(div().h(px(48.)).child(slot))
        .children(under.map(|text| div().text_size(px(13.)).line_height(px(18.)).text_color(white_a(0.6)).child(text)))
        .into_any_element()
}

fn auto_row(s: &Settings, on: &OnAct) -> impl IntoElement {
    let auto = s.updates.auto;
    toggle_row(
        "auto_update",
        t::settings_update_auto(),
        Some(Box::new(click(on, || Act::Help("auto_update")))),
        toggle("tg-auto-update", auto, s.flipped.contains("auto_update"), click(on, move || Act::AutoUpdate(!auto))),
        false,
    )
}

/// What the found release changes, shown the same way at every step.
fn update_notes(u: &Updates) -> Option<gpui::Div> {
    let (version, notes) = u.found.clone().filter(|f| !f.1.is_empty())?;
    Some(
        div()
            .w_full()
            .max_w(px(420.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).text_color(c(0xf6f6f6)).child(t::settings_update_whats_new()))
            .child(
                div()
                    .id(SharedString::from(format!("changelog-{version}")))
                    .max_h(px(14. + 21. * 10. + 2.))
                    .overflow_y_scroll()
                    .p(px(14.))
                    .rounded(px(8.))
                    .bg(ca(0, 0, 0, 0.3))
                    .border_1()
                    .border_color(crate::theme::ta(crate::theme::ACCENT, 0.2))
                    .text_size(px(14.))
                    .line_height(px(21.))
                    .text_color(white_a(0.8))
                    .child(notes),
            ),
    )
}

/// Why the last attempt failed, placed after the notes so they stay put when it appears.
fn update_error(u: &Updates) -> Option<gpui::Div> {
    let UpdPhase::Error(e) = &u.phase else { return None };
    Some(div().text_size(px(13.)).line_height(px(18.)).text_color(c(0xff5252)).child(e.clone()))
}

/// The phone's update card, opened.
pub(crate) fn update_sheet(s: &Settings, on: &OnAct) -> AnyElement {
    let u = &s.updates;
    let store = crate::backend::install::store();
    let current = crate::backend::updates::Version::current();
    let beta = u.beta;
    div()
        .px(px(16.))
        .pb(px(14.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(update_slot(u, on))
        .children(update_notes(u))
        .children(update_error(u))
        .child(
            div()
                .pt(px(10.))
                .border_t_1()
                .border_color(white_a(0.08))
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .gap(px(12.))
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .text_color(white_a(0.6))
                        .child(t::settings_update_current())
                        .child(current.display()),
                )
                .when(crate::backend::autoupdate::available(), |d| d.child(div().mb(px(-10.)).child(auto_row(s, on))))
                .when(store.is_none() && crate::flatpak::beta_branch().is_none(), |d| {
                    d.child(div().mb(px(-10.)).child(toggle_row(
                        "beta",
                        t::settings_update_beta(),
                        Some(Box::new(click(on, || Act::Help("beta")))),
                        toggle("tg-beta", beta, s.flipped.contains("beta"), click(on, move || Act::Beta(!beta))),
                        false,
                    )))
                }),
        )
        .into_any_element()
}

/// `Updates.svelte`: the version and its standing, what a check found, the one action.
fn updates_block(s: &Settings, on: &OnAct) -> AnyElement {
    let u = &s.updates;
    let current = crate::backend::updates::Version::current();
    let found = u.found.as_ref().filter(|_| u.waiting());
    let standing = if found.is_some() {
        "outdated"
    } else if current.preview.is_some() {
        "preview"
    } else if u.latest {
        "latest"
    } else {
        ""
    };
    let badge = match standing {
        "outdated" => Some(
            img("ui/upd-outdated.svg")
                .size(px(22.))
                .flex_shrink_0()
                .into_any_element(),
        ),
        "latest" => Some(
            img("ui/upd-latest.svg")
                .size(px(22.))
                .flex_shrink_0()
                .into_any_element(),
        ),
        "preview" => Some(
            svg()
                .path("ui/upd-preview.svg")
                .w(px(21.))
                .h(px(20.))
                .flex_shrink_0()
                .text_color(c(crate::timeline::DANGER))
                .into_any_element(),
        ),
        _ => None,
    };
    let version_row = fit(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(t::settings_update_current())
            .child(info("upd-info", click(on, || Act::Help("updates")))),
        div().flex().items_center().gap(px(8.)).children(badge).child(current.display()),
    )
    .mb(px(10.))
    .text_size(px(16.))
    .line_height(px(24.))
    .text_color(c(0xffffff));
    let mut col = div()
        .flex()
        .flex_col()
        .items_start()
        .child(div().w_full().child(version_row));
    col = match standing {
        "outdated" => col.child(upd_card(None, &t::settings_update_outdated(found.map(|f| f.0.as_str()).unwrap_or("")))),
        "latest" => col.child(upd_card(Some((&t::settings_update_latest(), c(ACCENT))), &t::settings_update_latest_more())),
        "preview" => col.child(upd_card(
            Some((&t::settings_update_preview(), c(crate::timeline::DANGER))),
            &t::settings_update_preview_more(),
        )),
        _ => col,
    };
    if found.is_some() {
        col = col
            .child(update_slot(u, on))
            .children(update_notes(u).map(|d| d.mt(px(16.)).mb(px(16.))))
            .children(update_error(u).map(|d| d.mb(px(12.))));
    }
    let beta = u.beta;
    let store = crate::backend::install::store();
    col = col.when(crate::backend::autoupdate::available(), |col| col.child(div().w_full().mb(px(5.)).child(auto_row(s, on))));
    // A store only ever carries releases, and a Flatpak follows the branch it was installed from.
    col = col.when(store.is_none() && crate::flatpak::beta_branch().is_none(), |col| col.child(
        // `.form-group`'s 15px under the row, which brings its own 10.
        div().w_full().mb(px(5.)).child(toggle_row(
            "beta",
            t::settings_update_beta(),
            Some(Box::new(click(on, || Act::Help("beta")))),
            toggle(
                "tg-beta",
                beta,
                s.flipped.contains("beta"),
                click(on, move || Act::Beta(!beta)),
            ),
            false,
        )),
    ));
    let (label, enabled) = match u.phase {
        UpdPhase::Checking => (t::settings_update_button_checking(), false),
        _ => (t::settings_update_check(), true),
    };
    col = col.when(found.is_none(), |col| col.child(
        div()
            .id("check-updates-btn")
            .h(px(37.))
            .px(px(24.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .border_1()
            .border_color(crate::theme::ta(crate::theme::ACCENT, 0.65))
            .bg(crate::theme::ta(crate::theme::ACCENT, 0.1))
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c(0xffffff))
            .child(label)
            .when(!enabled, |d| d.opacity(0.5))
            .when(enabled, |d| {
                d.cursor_pointer().on_click(click(on, || Act::CheckUpdates))
            }),
    ));
    let status = match &u.phase {
        _ if found.is_some() => None,
        UpdPhase::Checking => Some((t::settings_update_checking(), white_a(0.8))),
        UpdPhase::Error(e) => Some((e.clone().into(), c(0xff5252))),
        UpdPhase::NoUpdates if current.preview.is_some() => Some((t::settings_update_no_newer(), c(ACCENT))),
        _ => None,
    };
    if let Some((text, color)) = status {
        col = col.child(
            div()
                .mt(px(10.))
                .mb(px(15.))
                .text_size(px(14.))
                .line_height(px(24.))
                .text_color(color)
                .child(text),
        );
    }
    col.into_any_element()
}

pub struct VoiceView {
    pub models: Vec<crate::backend::transcribe::Model>,
    pub memory_mb: u64,
    /// Whether this device is quick enough to be recommended the largest model.
    pub large: bool,
    pub selected: &'static str,
    pub auto_translate: bool,
    pub auto_transcribe: bool,
    /// The fetch under way: its percentage, and how much of it is in.
    pub download: Option<(u32, String)>,
    pub error: String,
    /// TinyASR's downloaded languages, and the Whisper model for the ones it lacks.
    pub languages: Vec<crate::backend::transcribe::Language>,
    pub helper: Option<crate::backend::transcribe::Helper>,
    /// What TinyASR is fetching on its own.
    pub fetching: Option<Fetching>,
}

#[derive(Clone)]
pub struct Fetching {
    /// The file's or model's name.
    pub name: String,
    pub language: Option<String>,
    pub pct: u32,
}

impl VoiceView {
    /// The largest model on a device quick enough for it, else TinyASR; the first this memory can run.
    pub fn recommended(&self) -> &'static str {
        self.large
            .then_some("large-v3")
            .into_iter()
            .chain(["tinyasr", "small", "base"])
            .find(|n| self.models.iter().any(|m| m.name == *n && self.memory_mb >= m.ram as u64))
            .or(self.models.first().map(|m| m.name))
            .unwrap_or("small")
    }

    pub fn current(&self) -> Option<&crate::backend::transcribe::Model> {
        self.models.iter().find(|m| m.name == self.selected)
    }

    /// `findBestFallbackModel`: when `gone` is no longer usable, the nearest downloaded model
    /// above it, then below, then small, then the largest downloaded.
    pub fn fallback(&self, gone: &str) -> &'static str {
        let mut order: Vec<_> = self.models.iter().collect();
        order.sort_by_key(|m| m.size);
        let has = |n: &str| self.models.iter().any(|m| m.name == n && m.downloaded);
        if let Some(i) = order.iter().position(|m| m.name == gone) {
            if let Some(m) = order[i + 1..].iter().chain(order[..i].iter().rev()).find(|m| has(m.name)) {
                return m.name;
            }
        }
        // With nothing here yet, TinyASR where it is offered: it is small.
        if !self.models.iter().any(|m| m.downloaded) && self.models.iter().any(|m| m.name == "tinyasr") {
            return "tinyasr";
        }
        if has("small") || !self.models.iter().any(|m| m.downloaded) {
            return "small";
        }
        order.iter().rev().find(|m| has(m.name)).map_or("small", |m| m.name)
    }
}

fn voice_block(s: &Settings, on: &OnAct) -> AnyElement {
    let Some(v) = s.voice.as_ref() else {
        return div().into_any_element();
    };
    let current = v.current();
    let can_translate = crate::backend::translate::store().is_some();
    let busy = v.download.is_some();
    let switch = |key: &'static str, value: bool, enabled: bool| {
        toggle(key, value, s.flipped.contains(key), {
            let on = on.clone();
            move |_, w, cx| {
                if enabled {
                    on(Act::Toggle(key, !value), w, cx)
                }
            }
        })
    };
    let translate = div()
        .when(!can_translate, |d| d.opacity(0.45))
        .child(toggle_row(
            "voice-translate",
            t::settings_voice_translate(),
            Some(Box::new(click(on, || Act::Help("voiceTranslate")))),
            switch("voiceTranslate", can_translate && v.auto_translate, can_translate),
            false,
        ));
    let warning = (!can_translate).then(|| {
        div()
            .h(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .text_size(px(13.))
            .text_color(c(0xFCE459))
            .child(svg().path("icons/vector_warning.svg").size(px(16.)).flex_shrink_0().text_color(c(0xFCE459)))
            .child(t::translate_unsaved())
            .mb(px(10.))
    });
    let transcribe = toggle_row(
        "voice-transcribe",
        t::settings_voice_transcribe(),
        Some(Box::new(click(on, || Act::Help("voiceTranscribe")))),
        switch("voiceTranscribe", v.auto_transcribe, true),
        false,
    );
    let recommended = v.recommended();
    let choices: Vec<crate::kit::Choice> = v
        .models
        .iter()
        .map(|m| crate::kit::Choice {
            value: m.name,
            label: if v.memory_mb < m.ram as u64 {
                crate::kit::interned(&t::settings_voice_model_low_ram(m.display))
            } else if m.name == recommended {
                crate::kit::interned(&t::settings_voice_model_recommended(m.display))
            } else {
                m.display
            },
        })
        .collect();
    let disabled: Vec<&str> = v.models.iter().filter(|m| v.memory_mb < m.ram as u64).map(|m| m.name).collect();
    let width = natural(&choices, 12., false, 230.);
    let select = div().flex_1().min_w_0().child(crate::kit::select_with(
        "whisper-model",
        f32::INFINITY,
        12.,
        &choices,
        &disabled,
        v.selected,
        s.open_select == Some("whisper-model") && !busy,
        {
            let on = on.clone();
            move |w, cx| {
                if !busy {
                    on(Act::Select("whisper-model"), w, cx)
                }
            }
        },
        {
            let on = on.clone();
            move |v, w, cx| on(Act::Pick("whisper-model", v), w, cx)
        },
    ));
    let trash = current.filter(|m| m.downloaded && !busy).map(|_| {
        div()
            .id("delete-model")
            .w(px(28.))
            .h(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .cursor_pointer()
            .opacity(0.75)
            .hover(|d| d.opacity(1.))
            .on_click(click(on, || Act::VoiceDelete))
            .child(svg().path("icons/trash.svg").size(px(20.)).text_color(c(crate::timeline::DANGER)))
    });
    let label = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(16.))
        .line_height(px(24.))
        .text_color(c(0xffffff))
        .child(t::settings_voice_model())
        .child(info("voice-model-info", click(on, || Act::Help("voiceModel"))));
    let warn = |text: SharedString| {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_color(c(0xb2b2b2))
            .child(div().size(px(7.)).rounded_full().flex_shrink_0().bg(c(0xFCA559)))
            .child(div().flex_1().min_w_0().child(text))
            .into_any_element()
    };
    let about = current.and_then(|m| match m.name {
        "tinyasr" => Some(t::settings_voice_fast_about()),
        "large-v3" => Some(t::settings_voice_accurate_about()),
        _ => None,
    });
    let status: Option<AnyElement> = if let Some((pct, d)) = &v.download {
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_color(c(0xb2b2b2))
                .child(crate::attachments::spinner(20., 2.5, 2., (*pct as f32 / 100.).clamp(0.04, 1.), white_a(0.16), c(PRIMARY)))
                .child(SharedString::from(t::settings_voice_downloading(d)))
                .child(row_button("cancel-download".into(), "icons/x.svg", t::settings_voice_cancel_download(), || Act::VoiceCancel, on))
                .into_any_element(),
        )
    } else if !v.error.is_empty() {
        Some(warn(crate::coretext::say(&v.error).into_owned().into()))
    } else if current.is_some_and(|m| m.downloaded) {
        Some(div().text_color(c(crate::theme::ACCENT)).child(t::settings_voice_ready()).into_any_element())
    } else if current.is_some() {
        Some(warn(t::settings_voice_not_downloaded()))
    } else {
        None
    };
    // With one model to choose from there is nothing to pick: it is named instead.
    let select = if v.models.len() > 1 {
        select.into_any_element()
    } else {
        div().flex_1().flex().justify_end().text_size(px(16.)).text_color(c(0xb2b2b2)).children(current.map(|m| m.display)).into_any_element()
    };
    let model = div()
        .mb(px(10.))
        .child(
            fit(label, pick_box(width + if trash.is_some() { 36. } else { 0. }, div().flex().items_center().gap(px(8.)).children(trash).child(select))),
        )
        .children(about.map(|a| div().mt(px(8.)).text_size(px(14.)).line_height(px(20.)).text_color(c(0x8a8a8a)).child(a)))
        .child(div().mt(px(4.)).min_h(px(24.)).text_size(px(14.)).line_height(px(24.)).children(status));
    let languages = current
        .filter(|m| m.name == "tinyasr" && (m.downloaded || v.fetching.is_some() || !v.languages.is_empty()))
        .map(|_| voice_languages(v, on));
    let action: Option<AnyElement> = if busy {
        None
    } else {
        current.filter(|m| !m.downloaded).map(|m| {
            div()
                .id("download-model")
                .w(gpui::relative(0.8))
                .mx_auto()
                .h(px(43.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(gpui::linear_gradient(
                    90.,
                    gpui::linear_color_stop(c(crate::theme::PROGRESS_FROM), 0.),
                    gpui::linear_color_stop(c(crate::theme::PROGRESS_TO), 1.),
                ))
                .when_some(crate::kit::many_stops(crate::theme::Grad::Progress), |d, layer| d.relative().overflow_hidden().child(layer))
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .text_color(c(0x000000))
                .cursor_pointer()
                .hover(|d| d.opacity(0.75))
                .on_click(click(on, || Act::VoiceDownload))
                .child(t::settings_voice_download(crate::media::format_bytes(m.size as u64 * 1024 * 1024)))
                .into_any_element()
        })
    };
    div()
        .child(translate)
        .children(warning)
        .child(transcribe)
        .child(model)
        .children(action)
        .children(languages)
        .into_any_element()
}

/// The languages a file reads, by their English names.
fn language_names(langs: &[&str]) -> String {
    let mut names: Vec<String> = Vec::new();
    for code in langs {
        let base = code.split('-').next().unwrap_or(code);
        let name = crate::langnames::english(base).map_or_else(|| base.to_uppercase(), str::to_string);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(", ")
}

/// A small square icon button at the end of a row.
fn row_button(id: SharedString, icon: &'static str, tip: SharedString, act: impl Fn() -> Act + 'static, on: &OnAct) -> AnyElement {
    div()
        .id(id)
        .tip(tip)
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .rounded(px(6.))
        .cursor_pointer()
        .opacity(0.6)
        .hover(|d| d.opacity(1.).bg(white_a(0.06)))
        .on_click(click(on, act))
        .child(svg().path(icon).size(px(16.)).text_color(c(0xffffff)))
        .into_any_element()
}

/// A title over a line of detail, with what can be done about it at the end.
fn voice_row(id: SharedString, title: SharedString, detail: SharedString, pct: Option<u32>, tail: AnyElement) -> AnyElement {
    div()
        .id(id.clone())
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(9.))
        .rounded(px(8.))
        .hover(|d| d.bg(c(0x151515)))
        .children(pct.map(|p| crate::attachments::spinner(22., 2.5, 2., (p as f32 / 100.).clamp(0.04, 1.), white_a(0.16), c(PRIMARY))))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().text_size(px(16.)).line_height(px(19.)).text_color(c(0xffffff)).child(title))
                .child(div().text_size(px(13.)).line_height(px(16.)).text_color(c(0x8a8a8a)).child(detail)),
        )
        .child(tail)
        .into_any_element()
}

/// TinyASR's languages on this device, the one on its way, and the model for the rest.
fn voice_languages(v: &VoiceView, on: &OnAct) -> AnyElement {
    let size = |bytes: u64| crate::media::format_bytes(bytes);
    let cancel = || row_button("voice-fetch-cancel".into(), "icons/x.svg", t::settings_voice_cancel_download(), || Act::VoiceCancel, on);
    let fetching = v.fetching.as_ref();
    let getting = |pct: u32| SharedString::from(t::settings_translate_hy_downloading(pct));
    let mut list = div().flex().flex_col().gap(px(2.));
    for l in &v.languages {
        let file = l.file;
        list = list.child(voice_row(
            SharedString::from(format!("voice-lang-{file}")),
            language_names(l.langs).into(),
            t::settings_translate_ready(size(l.bytes)).into(),
            None,
            row_button(SharedString::from(format!("voice-rm-{file}")), "icons/trash.svg", t::settings_translate_remove(), move || Act::VoiceDeleteLanguage(file), on),
        ));
    }
    let helper_name = v.helper.as_ref().map(|h| h.name);
    // A language on its way, or the detector before the first one.
    // The chosen model's own download already has the status line.
    let coming = fetching.filter(|f| f.language.is_some() || v.download.is_none());
    if let Some(f) = coming.filter(|f| Some(f.name.as_str()) != helper_name && !v.languages.iter().any(|l| l.file == f.name)) {
        let title = match &f.language {
            Some(code) => language_names(&[code.as_str()]).into(),
            None => t::settings_voice_basics().into(),
        };
        list = list.child(voice_row("voice-lang-coming".into(), title, getting(f.pct), Some(f.pct), cancel()));
    }
    let none = v.languages.is_empty() && fetching.is_none();
    let large = v.models.iter().any(|m| m.name == "large-v3" && m.downloaded);
    // Large reads every language itself, so the smaller helper is only listed once it is here.
    let other = v.helper.as_ref().filter(|h| h.downloaded || !large).map(|h| {
        let coming = fetching.filter(|f| f.name == h.name);
        let mb = size(h.size as u64 * 1024 * 1024);
        let tail = if coming.is_some() {
            cancel()
        } else if h.downloaded {
            row_button("voice-rm-other".into(), "icons/trash.svg", t::settings_translate_remove(), || Act::VoiceDeleteHelper, on)
        } else {
            small_button("voice-get-other", t::settings_voice_get(), || Act::VoiceGetHelper, on)
        };
        let detail = coming.map_or_else(|| t::settings_voice_other_detail(mb).into(), |f| getting(f.pct));
        voice_row("voice-other".into(), t::settings_voice_other().into(), detail, coming.map(|f| f.pct), tail)
    });
    let note = |text: SharedString| div().px(px(12.)).text_size(px(13.)).line_height(px(18.)).text_color(c(0x8a8a8a)).child(text);
    div()
        .child(group_label(&t::settings_translate_languages(), false))
        .child(list)
        .when(none, |d| d.child(note(t::settings_voice_languages_none().into())))
        .children(other)
        .when(!none, |d| d.child(div().mt(px(6.)).child(note(t::settings_voice_languages_hint().into()))))
        .into_any_element()
}

pub struct AudioView {
    pub settings: vector_core::calls::settings::AudioSettings,
    pub devices: crate::backend::mic::DeviceList,
    pub direct: bool,
    pub testing: bool,
    pub level: f32,
    /// A call is up: the bench shows its mic instead of a test.
    pub call: Option<f32>,
    /// What the meter shows, eased every frame and painted live.
    pub meter: Rc<Cell<f32>>,
    pub meter_at: Option<web_time::Instant>,
}

impl AudioView {
    /// Steps the meter toward the mic as it stands (fixtures: the last event's); whether
    /// another frame is wanted.
    pub fn tick_meter(&mut self, live: bool, now: web_time::Instant) -> bool {
        let target = match self.call {
            Some(_) if live => vector_core::calls::session::levels_now().map_or(0., |l| l.0),
            Some(level) => level,
            None if !self.testing => 0.,
            None if live => crate::backend::mic::test_level(),
            None => self.level,
        }
        .clamp(0., 1.);
        let dt = self.meter_at.replace(now).map_or(1., |a| now.saturating_duration_since(a).as_secs_f32()).min(1.);
        let v = crate::voice::ease_glow(self.meter.get(), target, dt);
        self.meter.set(if (v - target).abs() < 0.002 { target } else { v });
        self.testing || self.call.is_some() || self.meter.get() != target
    }
}

/// `.vselect-tag`: the pill that marks the system default.
fn vselect_tag() -> impl IntoElement {
    div()
        .flex_shrink_0()
        .px(px(6.))
        .py(px(1.))
        .border_1()
        .border_color(c(0x3a3a3a))
        .rounded_full()
        .text_size(px(10.))
        .line_height(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(0x9a9a9a))
        .child(t::settings_device_default())
}

/// The devices to list after the default row: each name once, and not the default's own name,
/// which that row already shows, unless it is the one pinned.
pub fn device_rows<'a>(names: &'a [String], default: &'a str, chosen: Option<&'a String>) -> impl Iterator<Item = &'a str> {
    names.iter().enumerate().filter_map(move |(i, n)| {
        let first = !names[..i].contains(n);
        let pinned = chosen == Some(n);
        (first && (n != default || pinned)).then_some(n.as_str())
    })
}

/// The default row's value: no device name can hold a NUL.
const SYSTEM_DEVICE: &str = "\u{0}system";

/// A device `.vselect-fill`: the system default first, named for what it is now.
#[allow(clippy::too_many_arguments)]
fn device_select(
    id: &'static str,
    kind: &'static str,
    icon: &'static str,
    names: &[String],
    default: &str,
    chosen: Option<&String>,
    s: &Settings,
    on: &OnAct,
) -> AnyElement {
    let system = if default.is_empty() {
        crate::kit::interned(&t::settings_device_system_default())
    } else {
        crate::kit::interned(default)
    };
    let mut choices = vec![crate::kit::Choice { value: SYSTEM_DEVICE, label: system }];
    choices.extend(device_rows(names, default, chosen).map(|n| {
        let n = crate::kit::interned(n);
        crate::kit::Choice { value: n, label: n }
    }));
    let value = chosen
        .map(String::as_str)
        .filter(|c| choices.iter().any(|x| x.value == *c))
        .unwrap_or(SYSTEM_DEVICE);
    let tagged = !default.is_empty();
    let look = crate::kit::SelectLook {
        lead: Some(Rc::new(move |_| {
            svg().path(icon).size(px(18.)).flex_shrink_0().text_color(c(0xb2b2b2)).into_any_element()
        })),
        tail: Some(Rc::new(move |v| {
            (tagged && v == SYSTEM_DEVICE).then(|| vselect_tag().into_any_element())
        })),
        ..Default::default()
    };
    crate::kit::select_look(
        id,
        f32::INFINITY,
        12.,
        &choices,
        &[],
        value,
        s.open_select == Some(id),
        look,
        {
            let on = on.clone();
            move |w, cx| on(Act::Select(id), w, cx)
        },
        {
            let on = on.clone();
            move |v, w, cx| on(Act::Device(kind, (v != SYSTEM_DEVICE).then(|| v.to_string())), w, cx)
        },
    )
}

/// `.st-slider`: a thin track filled to the value, a round white handle; a press or a drag sets it.
fn slider(key: &'static str, value: f32, s: &Settings, on: &OnAct) -> AnyElement {
    let value = value.clamp(0., 1.);
    let bounds = s.sliders.clone();
    let dragging = s.dragging.clone();
    let at = |b: gpui::Bounds<gpui::Pixels>, x: gpui::Pixels| crate::kit::track_frac(b, x, px(10.));
    let down = {
        let (on, bounds, dragging) = (on.clone(), bounds.clone(), dragging.clone());
        move |e: &gpui::MouseDownEvent, w: &mut Window, cx: &mut App| {
            let Some(b) = bounds.borrow().get(key).copied() else {
                return;
            };
            dragging.set(Some(key));
            on(Act::Volume(key, at(b, e.position.x)), w, cx);
        }
    };
    let track = {
        let (on, bounds, dragging) = (on.clone(), bounds.clone(), dragging.clone());
        let record = bounds.clone();
        gpui::canvas(
            move |b, _, _| {
                record.borrow_mut().insert(key, b);
            },
            move |_, _, window, _| {
                if dragging.get() != Some(key) {
                    return;
                }
                let (on, bounds, d) = (on.clone(), bounds.clone(), dragging.clone());
                window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, w, cx| {
                    if phase != gpui::DispatchPhase::Bubble || d.get() != Some(key) {
                        return;
                    }
                    if !e.dragging() {
                        d.set(None);
                        return;
                    }
                    if let Some(b) = bounds.borrow().get(key).copied() {
                        on(Act::Volume(key, at(b, e.position.x)), w, cx);
                    }
                });
                let d = dragging.clone();
                window.on_mouse_event(move |_: &gpui::MouseUpEvent, _, _, _| d.set(None));
            },
        )
        .absolute()
        .inset_0()
    };
    let name = if key == "mic" { t::settings_mic_volume() } else { t::settings_speaker_volume() };
    div()
        .id(key)
        .as_slider(name, t::percent((value * 100.).round()), value)
        .slider_keys(value, 0.05, {
            let on = on.clone();
            move |f, w, cx| on(Act::Volume(key, f), w, cx)
        })
        .relative()
        .w_full()
        .h(px(22.))
        .cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, down)
        .child(track)
        .child(crate::kit::touch_slide(key, {
            let (on, bounds) = (on.clone(), bounds.clone());
            move |p, _, w, cx| {
                if let Some(b) = bounds.borrow().get(key).copied() {
                    on(Act::Volume(key, at(b, p.x)), w, cx);
                }
            }
        }))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(8.))
                .h(px(6.))
                .rounded(px(3.))
                .bg(c(0x1a1a1a))
                .child(
                    div()
                        .h_full()
                        .rounded(px(3.))
                        .bg(c(crate::theme::SLIDER))
                        .w(gpui::relative(value)),
                ),
        )
        .child(
            div()
                .absolute()
                .top(px(1.))
                .left(gpui::relative(value))
                .child(
                    div()
                        .ml(px(-20. * value))
                        .size(px(20.))
                        .rounded_full()
                        .bg(c(0xffffff))
                        .shadow(vec![gpui::BoxShadow {
                            color: ca(0, 0, 0, 0.35),
                            offset: gpui::point(px(0.), px(1.)),
                            blur_radius: px(4.),
                            spread_radius: px(0.),
                            inset: false,
                        }]),
                ),
        )
        .into_any_element()
}

fn calls_field(label: SharedString, control: AnyElement) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(14.))
                .line_height(px(17.))
                .text_color(c(0xb2b2b2))
                .child(label),
        )
        .child(control)
}

/// `Calls.svelte`: devices and volumes, the microphone test, then the processing switches.
fn calls_block(s: &Settings, on: &OnAct) -> AnyElement {
    let Some(a) = s.audio.as_ref() else {
        return div().into_any_element();
    };
    let d = &a.devices;
    let mut col = div().flex().flex_col();
    if !d.inputs.is_empty() || !d.outputs.is_empty() {
        col = col.child(
            div()
                .flex()
                .when(s.narrow, |d| d.flex_col())
                .gap(px(20.))
                .mb(px(28.))
                .child(calls_field(
                    t::settings_microphone(),
                    device_select(
                        "dev-input",
                        "input",
                        "icons/mic-on.svg",
                        &d.inputs,
                        &d.default_input,
                        d.prefs.input.as_ref(),
                        s,
                        on,
                    ),
                ))
                .child(calls_field(
                    t::settings_speaker(),
                    device_select(
                        "dev-output",
                        "output",
                        "icons/volume-max.svg",
                        &d.outputs,
                        &d.default_output,
                        d.prefs.output.as_ref(),
                        s,
                        on,
                    ),
                )),
        );
    }
    col = col.child(
        div()
            .flex()
            .when(s.narrow, |d| d.flex_col())
                .gap(px(20.))
            .mb(px(28.))
            .child(calls_field(
                t::settings_mic_volume(),
                slider("mic", a.settings.mic_volume, s, on),
            ))
            .child(calls_field(
                t::settings_speaker_volume(),
                slider("speaker", a.settings.speaker_volume, s, on),
            )),
    );
    col = col.child(
        div()
            .flex()
            .items_center()
            .gap(px(22.))
            .mb(px(16.))
            .when_some(a.call, |d, _| {
                d.child(div().flex_none().text_size(px(14.)).text_color(c(0xb2b2b2)).child(t::settings_mic_on_call()))
            })
            .when(a.call.is_none(), |d| d.child(
                div()
                    .id("mic-test")
                    .w(px(86.))
                    .h(px(32.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .bg(c(0x333333))
                    .hover(|d| d.bg(c(0x3d3d3d)))
                    .text_size(px(12.))
                    .text_color(c(0xffffff))
                    .cursor_pointer()
                    .on_click(click(on, || Act::MicTest))
                    .child(if a.testing { t::settings_mic_test_stop() } else { t::settings_mic_test() }),
            ))
            .child(crate::call::meter(a.meter.clone(), a.call.is_some() || a.testing, 6., 0x7365_745f_6d69_6372)),
    );
    // `.st-group`'s 36px margin swallows the bench's 16.
    col = col.child(div().mt(px(20.)).child(group_label(&t::settings_group_microphone(), true)));
    for (key, label, on_) in [
        ("autoGain", t::settings_toggle_auto_gain(), a.settings.auto_gain),
        ("echoCancel", t::settings_toggle_echo_cancel(), a.settings.echo_cancel),
        ("noiseSuppress", t::settings_toggle_noise_suppress(), a.settings.noise_suppress),
    ] {
        let switch = toggle(
            SharedString::from(format!("tg-{key}")),
            on_,
            s.flipped.contains(key),
            click(on, move || Act::AudioSwitch(key, !on_)),
        );
        col = col.child(toggle_row(
            key,
            label,
            Some(Box::new(click(on, move || Act::Help(key)))),
            switch,
            true,
        ));
    }
    col = col.child(group_label(&t::settings_group_connection(), false));
    let direct = a.direct;
    let switch = toggle(
        "tg-direct",
        direct,
        s.flipped.contains("direct"),
        click(on, move || Act::Direct(!direct)),
    );
    col.child(toggle_row(
        "direct",
        t::settings_toggle_direct(),
        Some(Box::new(click(on, || Act::Help("direct")))),
        switch,
        true,
    ))
    .into_any_element()
}

fn battery_block(s: &Settings, on: &OnAct) -> AnyElement {
    let Some(b) = s.battery else {
        return div().into_any_element();
    };
    let enabled = b.enabled;
    let switch = toggle(
        "tg-background",
        enabled,
        s.flipped.contains("background"),
        click(on, move || Act::Background(!enabled)),
    );
    let mut col = div().flex().flex_col().child(toggle_row(
        "background",
        t::settings_toggle_background(),
        Some(Box::new(click(on, || Act::Help("battery")))),
        switch,
        false,
    ));
    if b.warning {
        col = col.child(
            div()
                .id("battery-warning")
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .text_size(px(13.))
                .text_color(c(0xfce459))
                .child(svg().path("icons/battery-full.svg").size(px(16.)).flex_none().text_color(c(0xfce459)))
                .child(t::settings_battery_warning())
                .on_click(click(on, || Act::BatteryWarning)),
        );
    }
    col.into_any_element()
}

/// A game the overlay can be turned off for.
struct OverlayGame {
    key: String,
    name: String,
    off: bool,
    /// A picked program's executable, which can be taken off the list again.
    path: Option<String>,
}

/// Every game known here: picked programs, installed Steam games, and whatever has had an
/// overlay before, by name.
fn overlay_games(steam: &[(String, String)]) -> Vec<OverlayGame> {
    let saved = crate::overlay::saved();
    let saved = saved.borrow();
    let mut all: std::collections::BTreeMap<String, String> = saved.seen.clone().into_iter().collect();
    all.extend(steam.iter().cloned());
    let mut paths = std::collections::HashMap::new();
    for p in crate::programs::list() {
        let key = p.label();
        paths.insert(key.clone(), p.path);
        all.insert(key, p.name);
    }
    let mut games: Vec<OverlayGame> =
        all.into_iter().map(|(key, name)| OverlayGame { off: saved.is_off(&[&key]), path: paths.remove(&key), key, name }).collect();
    games.sort_by_cached_key(|g| (g.name.to_lowercase(), g.key.clone()));
    games
}

/// Past this many games the list gets a search field.
const OVERLAY_FILTER_FROM: usize = 8;

/// Picks an executable for the overlay to go over, as the Library's Add Program does.
fn overlay_add_program(on: &OnAct) -> AnyElement {
    div()
        .id("overlay-add-program")
        .flex()
        .items_center()
        .gap(px(12.))
        // Bleeds past the column so the tile lines up with the names while the hover keeps its inset.
        .mx(px(-8.))
        .p(px(8.))
        .mb(px(8.))
        .rounded(px(10.))
        .cursor_pointer()
        .hover(|d| d.bg(c(0x141414)))
        .child(
            div()
                .size(px(32.))
                .flex_none()
                .rounded(px(8.))
                .border_1()
                .border_color(c(0x333333))
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path("ui/plus-thin.svg").size(px(16.)).text_color(white_a(0.6))),
        )
        .child(div().flex_1().min_w_0().truncate().text_size(px(15.)).line_height(px(19.)).text_color(c(0xffffff)).child(t::store_add_program()))
        .on_click(click(on, || Act::AddProgram))
        .into_any_element()
}

/// What the Flatpak sandbox withholds from games, why it's wanted, what it opens, and the command.
fn overlay_grant(need: Vec<&'static str>, on: &OnAct) -> AnyElement {
    let line = |text: SharedString| div().text_size(px(13.)).line_height(px(18.)).text_color(white_a(0.6)).child(text);
    let command = crate::flatpak::grant_command(&need);
    let mut card = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .mb(px(10.))
        .p(px(12.))
        .rounded(px(10.))
        .bg(c(0x141414))
        .border_1()
        .border_color(c(0x262626))
        .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).text_color(c(0xffffff)).child(t::settings_overlay_sandbox_title()));
    if need.contains(&"--socket=x11") {
        card = card.child(line(t::settings_overlay_sandbox_x11().into()));
    }
    if need.len() > 1 || !need.contains(&"--socket=x11") {
        card = card.child(line(t::settings_overlay_sandbox_steam().into()));
    }
    card.child(line(t::settings_overlay_sandbox_how().into()))
        .child(div().p(px(8.)).rounded(px(6.)).bg(c(0x0a0a0a)).text_size(px(12.)).line_height(px(17.)).text_color(white_a(0.8)).child(command.clone()))
        .child(div().flex().child(small_button("copy-grant", t::settings_overlay_sandbox_copy(), move || Act::CopyGrant(command.clone()), on)))
        .into_any_element()
}

/// A game's icon as the App Store draws it, loaded only near the screen.
fn overlay_icon(g: &OverlayGame, art: Option<&std::path::PathBuf>) -> AnyElement {
    const SIZE: f32 = 32.;
    let face = if crate::programs::is_program(&g.key) {
        div()
            .size(px(SIZE))
            .rounded(px(8.))
            .bg(c(0x161616))
            .flex()
            .items_center()
            .justify_center()
            .child(svg().path("ui/device-desktop.svg").size(px(16.)).text_color(white_a(0.45)))
    } else {
        crate::nexus::icon_of(art.cloned(), &g.name, SIZE)
    };
    let mut slot = gpui::StyleRefinement::default();
    slot.size.width = Some(px(SIZE).into());
    slot.size.height = Some(px(SIZE).into());
    slot.flex_shrink = Some(0.);
    crate::lazy::lazy(slot, face.into_any_element()).into_any_element()
}

/// The main switch, and each game's own under it.
fn overlay_block(s: &Settings, on: &OnAct) -> AnyElement {
    let enabled = s.on.get(GAME_OVERLAY.key).copied().unwrap_or(true);
    let note = |text: SharedString| div().mb(px(10.)).text_size(px(13.)).line_height(px(18.)).text_color(white_a(0.45)).child(text);
    let mut col = div()
        .flex()
        .flex_col()
        .child(row(s, GAME_OVERLAY.key, on, false))
        .child(note(t::settings_overlay_about()))
        .child(div().mt(px(8.)).mb(px(6.)).text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(white_a(0.4)).child(t::settings_overlay_games().to_uppercase()));
    let need = crate::flatpak::games_need();
    if !need.is_empty() {
        col = col.child(overlay_grant(need, on));
    }
    if crate::programs::supported() {
        col = col.child(overlay_add_program(on));
    }
    let games = overlay_games(&s.overlay_steam);
    if games.is_empty() {
        return col.child(note(t::settings_overlay_none())).into_any_element();
    }
    if games.len() > OVERLAY_FILTER_FROM {
        col = col.child(
            div().h(px(34.)).mb(px(6.)).px(px(12.)).flex().items_center().rounded(px(8.)).bg(c(0x141414)).border_1().border_color(c(0x262626)).child(s.overlay_filter.clone()),
        );
    }
    let query = s.overlay_query.trim().to_lowercase();
    let mut list = div().flex().flex_col().when(!enabled, |d| d.opacity(0.4));
    for g in games.into_iter().filter(|g| query.is_empty() || g.name.to_lowercase().contains(&query)) {
        let kind = if crate::programs::is_program(&g.key) {
            t::settings_overlay_program()
        } else if g.key.starts_with("steam:") {
            t::store_filter_steam()
        } else {
            t::settings_overlay_miniapp()
        };
        let (key, name, off) = (g.key.clone(), g.name.clone(), g.off);
        let icon = overlay_icon(&g, s.overlay_art.get(&g.key));
        let switch = toggle(
            SharedString::from(format!("tg-overlay-{}", g.key)),
            !off,
            false,
            click(on, move || Act::OverlayGame(key.clone(), name.clone(), off)),
        );
        let rename = g.path.clone().map(|path| {
            div()
                .id(SharedString::from(format!("overlay-rename-{}", g.key)))
                .size(px(32.))
                .flex_none()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(c(0x262626)))
                .child(svg().path("icons/edit.svg").size(px(16.)).text_color(white_a(0.45)))
                .tip(t::dialog_rename())
                .on_click(click(on, move || Act::RenameProgram(path.clone())))
        });
        let remove = g.path.map(|path| {
            div()
                .id(SharedString::from(format!("overlay-remove-{}", g.key)))
                .size(px(32.))
                .flex_none()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(c(0x262626)))
                .child(svg().path("ui/switcher-trash.svg").size(px(16.)).text_color(white_a(0.45)))
                .tip(t::store_program_remove())
                .on_click(click(on, move || Act::RemoveProgram(path.clone())))
        });
        list = list.child(
            div()
                .min_h(px(52.))
                .flex()
                .items_center()
                .gap(px(12.))
                .border_b_1()
                .border_color(c(0x1c1c1c))
                .child(icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().text_size(px(15.)).line_height(px(19.)).text_color(c(0xffffff)).child(g.name))
                        .child(div().truncate().text_size(px(12.)).line_height(px(16.)).text_color(white_a(0.4)).child(kind)),
                )
                .children(rename)
                .children(remove)
                // Inert under the main switch: each choice is kept for when it is back on.
                .child(div().flex_none().relative().child(switch).when(!enabled, |d| d.child(div().absolute().inset_0().occlude()))),
        );
    }
    col.child(list).into_any_element()
}

fn block(id: &str, s: &Settings, on: &OnAct) -> Option<AnyElement> {
    Some(match id {
        "security" => security_block(s, on),
        "updates" => updates_block(s, on),
        "calls" => calls_block(s, on),
        "voice" => voice_block(s, on),
        "display" => display_block(s, on),
        "motion" => motion_block(s, on),
        "language" => language_block(s, on),
        "translation" => translation_block(s, on),
        "privacy" => privacy_block(s, on),
        "presence" => presence_block(s, on),
        "activity" => activity_block(s, on),
        "notifications" => notifications_block(s, on),
        "battery" => battery_block(s, on),
        "storage" => storage_block(s, on),
        "relays" => relays_block(s, on),
        "servers" => servers_block(s, on),
        "clock" => clock_block(s, on),
        "streamer" => streamer_block(s, on),
        "routing" => crate::routing::block(&s.net, s.phone, on),
        "blocked" => blocked_block(s, on),
        "tradeoffs" => tradeoffs_block(s, on),
        "frame-rate" => frame_rate_block(s, on),
        KEYBOARD => keybinds_block(s, on),
        CONTROLLER => s.pad_panel.clone().into_any_element(),
        "overlay" => overlay_block(s, on),
        "advanced" => row(s, "advanced", on, false),
        "logs" => line(
            "logs",
            t::settings_copy_logs(),
            Some("crashLog"),
            small_button("copy-logs", t::settings_copy_logs_button(), || Act::CopyLogs, on),
            on,
        )
        .into_any_element(),
        "performance" => line(
            "performance",
            t::settings_perf(),
            None,
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap(px(8.))
                .child(small_button("perf-run", t::settings_perf_run(), || Act::PerfBench, on))
                .child(small_button("perf-session", t::settings_perf_session(), || Act::PerfSession, on))
                .when(cfg!(all(target_os = "android", feature = "test-build")), |d| {
                    d.child(small_button("perf-handoff", crate::handoff::label(), || Act::PerfHandoff, on))
                        .child(small_button("perf-steady", crate::handoff::steady_label(), || Act::PerfSteady, on))
                })
                .into_any_element(),
            on,
        )
        .into_any_element(),
        "logout" => {
            line("logout", t::settings_logout(), Some("logout"), danger_button(on), on).into_any_element()
        }
        _ => return None,
    })
}

fn nav_icon(name: &str, color: gpui::Hsla) -> gpui::Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(17.))
        .flex_shrink_0()
        .text_color(color)
}

/// The Keyboard and Controller tabs over the Keybinds page.
fn key_tabs(s: &Settings, on: &OnAct) -> impl IntoElement {
    let tab = |id: &'static str, icon: &str, label: SharedString| {
        let lit = s.tab == id;
        let ink = c(if lit { 0xffffff } else { 0x8a8a8a });
        let group = SharedString::from(format!("keys-tab-{id}"));
        div()
            .id(group.clone())
            .group(group.clone())
            .flex_1()
            .min_w_0()
            .h(px(36.))
            .px(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(9.))
            .rounded(px(7.))
            .text_size(px(14.))
            .line_height(px(18.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .when(lit, |d| d.bg(c(0x222222)))
            .hover(|d| d.text_color(c(0xffffff)))
            .cursor_pointer()
            .on_click(click(on, move || Act::Anchor("keybinds", id)))
            .child(nav_icon(icon, ink).group_hover(group, |d| d.text_color(c(0xffffff))))
            .child(div().min_w_0().truncate().child(label))
    };
    div()
        .max_w(px(360.))
        .p(px(3.))
        .flex()
        .gap(px(3.))
        .rounded(px(10.))
        .border_1()
        .border_color(c(0x262626))
        .bg(c(0x0e0e0e))
        .child(tab(KEYBOARD, "keyboard", t::keys_tab_keyboard()))
        .child(tab(CONTROLLER, "gamepad", t::keys_pad_title()))
}

fn badge_new() -> impl IntoElement {
    div()
        .flex_shrink_0()
        .ml_auto()
        .px(px(7.))
        .py(px(2.))
        .rounded_full()
        .bg(c(ACCENT))
        .text_color(c(crate::theme::BADGE_INK))
        .text_size(px(10.))
        .line_height(px(12.))
        .font_weight(FontWeight::BOLD)
        .child(crate::kit::spaced(t::settings_new_badge().to_uppercase(), 0.5))
}

/// `SectionNav`: the search, the title, each section with its anchors, the footer links.
pub type NavFn<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// What a sectioned settings nav acts on: its section, an anchor inside it, the cleared search.
pub struct NavOn {
    /// The name and icon a section goes by, where they aren't its own.
    pub face: Option<Rc<dyn Fn(&Category) -> (Label, &'static str)>>,
    pub section: NavFn<&'static str>,
    pub anchor: NavFn<(&'static str, &'static str)>,
    pub clear: NavFn<()>,
}

/// `.cs-nav`: the search, a head, each section with its timeline of anchors, and a footer.
pub fn section_nav(
    cats: &[Category],
    current: &str,
    fresh: &[&'static str],
    active: &'static str,
    search: &Entity<crate::composer::TextInput>,
    head: AnyElement,
    footer: Option<AnyElement>,
    width: f32,
    bg: u32,
    on: &NavOn,
    cx: &App,
) -> AnyElement {
    let query = search.read(cx).text().trim().to_lowercase();
    let mut list = div().flex().flex_col();
    let mut any = false;
    for cat in cats {
        let hits: Vec<bool> = cat
            .anchors
            .iter()
            .map(|a| {
                query.is_empty()
                    || format!("{} {} {}", (cat.label)(), (a.label)(), (a.keys)())
                        .to_lowercase()
                        .contains(&query)
            })
            .collect();
        if !hits.contains(&true) {
            continue;
        }
        any = true;
        let selected = query.is_empty() && cat.id == current;
        let open = if query.is_empty() {
            cat.id == current
        } else {
            true
        };
        let flag = !open && cat.anchors.iter().any(|a| fresh.contains(&a.id));
        let id = cat.id;
        let (label, glyph) = on.face.as_ref().map_or((cat.label, cat.icon), |f| f(cat));
        let color = if cat.danger {
            c(crate::timeline::DANGER)
        } else if selected {
            c(0xffffff)
        } else {
            c(0xb2b2b2)
        };
        let icon = if cat.danger {
            c(crate::timeline::DANGER)
        } else if selected {
            c(0xffffff)
        } else {
            c(0x5b6060)
        };
        let pick = on.section.clone();
        // Of two tabs, a search opens the one it found.
        let found = cat.anchors.iter().zip(&hits).find(|(_, h)| **h).map(|(a, _)| a.id);
        let found = found.filter(|_| cat.tabbed() && hits.contains(&false)).map(|a| (a, on.anchor.clone()));
        list = list.child(
            div()
                .id(SharedString::from(format!("cs-section-{id}")))
                .group(SharedString::from(format!("cs-section-{id}")))
                .h(px(38.))
                .mb(px(1.))
                .px(px(11.))
                .flex()
                .items_center()
                .gap(px(12.))
                .rounded(px(8.))
                .text_size(px(15.))
                .line_height(px(18.))
                .font_weight(if cat.danger {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(color)
                .when(selected, |d| d.bg(c(0x1b1b1b)))
                .when(!selected, |d| {
                    d.hover(|d| {
                        d.bg(c(0x151515)).text_color(if cat.danger {
                            c(crate::timeline::DANGER)
                        } else {
                            c(0xffffff)
                        })
                    })
                })
                .cursor_pointer()
                .on_click(move |_, w, cx| match &found {
                    Some((anchor, jump)) => jump((id, *anchor), w, cx),
                    None => pick(id, w, cx),
                })
                .child(
                    svg()
                        .path(SharedString::from(format!("icons/{glyph}.svg")))
                        .size(px(17.))
                        .flex_shrink_0()
                        .text_color(icon)
                        .when(!cat.danger, |d| {
                            d.group_hover(SharedString::from(format!("cs-section-{id}")), |d| {
                                d.text_color(c(0xffffff))
                            })
                        }),
                )
                .child(div().min_w_0().truncate().child(label()))
                .when(flag, |d| d.child(badge_new())),
        );
        // `.cs-anchors-wrap`: the row grows while its anchors fade and settle into place.
        let size = crate::kit::ease(format!("cs-fold-{id}").into(), open as u8 as f32, 0.28, crate::kit::bezier(0.22, 1., 0.36, 1.));
        let fade = crate::kit::ease(format!("cs-fade-{id}").into(), open as u8 as f32, 0.2, crate::kit::css_ease());
        if size > 0. {
            let shown: Vec<&Anchor> = cat
                .anchors
                .iter()
                .zip(&hits)
                .filter(|(_, h)| **h)
                .map(|(a, _)| a)
                .collect();
            let shown_n = shown.len();
            let marker = selected
                .then(|| shown.iter().position(|a| a.id == active))
                .flatten();
            let mut anchors = div().relative().pb(px(6.)).child(
                div()
                    .absolute()
                    .left(px(18.5))
                    .top(px(6.))
                    .bottom(px(12.))
                    .w(px(2.))
                    .bg(c(0x333333)),
            );
            if let Some(i) = marker {
                let y = crate::kit::ease(format!("cs-marker-{id}").into(), 34. * i as f32 + 17., 0.5, crate::kit::bezier(0.25, 0.8, 0.3, 1.));
                anchors = anchors.child(
                    div()
                        .absolute()
                        .left(px(18.5))
                        .top(px(y - 10.))
                        .w(px(2.))
                        .h(px(20.))
                        .rounded(px(1.))
                        .bg(c(0xffffff)),
                );
            }
            for a in shown {
                let on_it = selected && a.id == active;
                let (cid, aid) = (cat.id, a.id);
                let jump = on.anchor.clone();
                anchors = anchors.child(
                    div()
                        .id(SharedString::from(format!("cs-anchor-{aid}")))
                        .h(px(34.))
                        .pl(px(40.))
                        .pr(px(11.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(14.))
                        .line_height(px(17.))
                        .font_weight(if on_it {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if on_it { c(0xffffff) } else { c(0xb2b2b2) })
                        .hover(|d| d.text_color(if on_it { c(0xffffff) } else { c(0xe6e6e6) }))
                        .cursor_pointer()
                        .on_click(move |_, w, cx| jump((cid, aid), w, cx))
                        .child(div().min_w_0().truncate().child((a.label)()))
                        .when(fresh.contains(&a.id), |d| d.child(badge_new())),
                );
            }
            let full = 34. * shown_n as f32 + 6.;
            list = list.child(
                div()
                    .h(px(full * size))
                    .overflow_hidden()
                    .child(anchors.top(px(-4. * (1. - size))).opacity(fade)),
            );
        }
    }
    if !any {
        list = list.child(
            div()
                .mx(px(10.))
                .my(px(12.))
                .text_size(px(13.))
                .text_color(c(0x6f6f6f))
                .child(t::settings_search_none()),
        );
    }
    let has_query = !query.is_empty();
    let clear = on.clear.clone();
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .bg(c(bg))
        .border_r_1()
        .border_color(c(DIVIDER))
        .child(
            // .cs-search
            div()
                .h(px(50.))
                .flex_shrink_0()
                .px(px(10.))
                .relative()
                .flex()
                .items_center()
                .border_b_1()
                .border_color(c(0x171717))
                .child(
                    div()
                        .w_full()
                        .h(px(34.))
                        .rounded(px(8.))
                        .bg(c(0x1f1f1f))
                        .pl(px(34.))
                        .pr(px(if has_query { 38. } else { 12. }))
                        .flex()
                        .items_center()
                        .child(div().flex_1().min_w_0().child(search.clone())),
                )
                .child(
                    svg()
                        .path("icons/search.svg")
                        .absolute()
                        .left(px(20.5))
                        .top(px(16.5))
                        .size(px(17.))
                        .text_color(c(0xb2b2b2)),
                )
                .when(has_query, |d| {
                    d.child(
                        div()
                            .id("cs-search-clear")
                            .absolute()
                            .right(px(21.))
                            .top(px(16.))
                            .size(px(18.))
                            .cursor_pointer()
                            .group("cs-clear")
                            .on_click(move |_, w, cx| clear((), w, cx))
                            .child(
                                svg()
                                    .path("ui/search-clear.svg")
                                    .size_full()
                                    .text_color(c(0xb2b2b2))
                                    .group_hover("cs-clear", |d| d.text_color(c(0xffffff))),
                            ),
                    )
                }),
        )
        .child(
            div()
                .id("cs-nav-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .pt(px(18.))
                .px(px(10.))
                .pb(px(24.))
                .child(head)
                .child(list)
                .children(footer),
        )
        .into_any_element()
}

fn nav(
    s: &Settings,
    cats: &[Category],
    fresh: &[&'static str],
    active: &'static str,
    on: &OnAct,
    cx: &App,
) -> AnyElement {
    let link = |label: SharedString, key: &'static str| {
        div()
            .id(key)
            .text_size(px(12.))
            .line_height(px(14.))
            .text_color(c(0x5b6060))
            .hover(|d| d.text_color(c(0xffffff)))
            .cursor_pointer()
            .on_click(click(on, move || Act::Link(key)))
            .child(label)
    };
    let head = div()
        .mx(px(10.))
        .mb(px(17.))
        .pb(px(16.))
        .border_b_1()
        .border_color(c(0x262626))
        .text_size(px(20.))
        .line_height(px(24.))
        .font_weight(FontWeight::BOLD)
        .text_color(c(0xffffff))
        .child(t::settings_title())
        .into_any_element();
    let footer = div()
        .mt(px(12.))
        .pt(px(16.))
        .px(px(8.))
        .border_t_1()
        .border_color(c(0x262626))
        .flex()
        .flex_wrap()
        .gap_x(px(16.))
        .gap_y(px(6.))
        .child(link(t::settings_link_donate(), "donate"))
        .child(link(t::settings_link_docs(), "gitbook"))
        .child(link(t::settings_link_privacy(), "privacy"))
        .into_any_element();
    let (a, b, c_) = (on.clone(), on.clone(), on.clone());
    let nav_on = NavOn {
        face: Some({
            let (slim, slim_open, cat, tab) = (s.slim, s.slim_open, s.cat, s.tab);
            Rc::new(move |c: &Category| c.face(if slim { slim_open } else { Some(cat) }, tab))
        }),
        section: Rc::new(move |id, w, cx| a(Act::Category(id), w, cx)),
        anchor: Rc::new(move |(cat, anchor), w, cx| b(Act::Anchor(cat, anchor), w, cx)),
        clear: Rc::new(move |_, w, cx| c_(Act::ClearSearch, w, cx)),
    };
    section_nav(
        cats,
        // The open page can leave the list, as Keybinds does when its keyboard is unplugged.
        cats.iter().find(|c| c.id == s.cat).unwrap_or(&cats[0]).id,
        fresh,
        active,
        &s.search,
        head,
        Some(footer),
        crate::ui::list_w(),
        LIST_BG,
        &nav_on,
        cx,
    )
}

/// The whole screen: the nav in the list column and the page beside it, `width` wide.
pub fn view(s: &Settings, width: f32, on: &OnAct, cx: &App) -> AnyElement {
    let cats = categories(&s.offers);
    let fresh = s.fresh_ids(&cats);
    let cat = cats.iter().find(|c| c.id == s.cat).unwrap_or(&cats[0]);
    let active = s.active_anchor(cat);
    let tabbed = cat.tabbed();
    let pane = width - crate::ui::list_w();
    let gutter = crate::kit::page_gutter(pane);
    let tabs = tabbed.then(|| div().px(px(gutter)).pt(px(22.)).child(key_tabs(s, on)));
    let blocks = cat.anchors.iter().filter(|a| !tabbed || a.id == s.tab).enumerate().map(|(i, a)| {
        // `.cs-content.st-page`: a 720px column at the pane's left, inside its gutters.
        div().max_w(px(720. + 2. * gutter)).px(px(gutter)).child(
            div()
                .pt(px(if tabbed { 22. } else { 30. }))
                .pb(px(34.))
                .when(i > 0, |d| d.border_t_1().border_color(c(0x262626)))
                .child({
                    let group = SharedString::from(format!("cs-h-{}", a.id));
                    let (cat_id, anchor) = (cat.id, a.id);
                    div()
                        .group(group.clone())
                        .mb(px(20.))
                        .flex()
                        .items_center()
                        .text_size(px(24.))
                        .line_height(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0xffffff))
                        .child((a.label)())
                        .child(
                            div()
                                .id(SharedString::from(format!("cs-link-{}", a.id)))
                                .tip(t::settings_copy_link())
                                .ml(px(6.))
                                .p(px(5.))
                                .rounded(px(6.))
                                .cursor_pointer()
                                .opacity(0.)
                                .group_hover(group, |d| d.opacity(0.55))
                                .hover(|d| d.opacity(1.))
                                .on_click(click(on, move || Act::CopyPlace(cat_id, anchor)))
                                .child(svg().path("icons/share.svg").size(px(14.)).text_color(c(0xffffff))),
                        )
                })
                .children(block(a.id, s, on))
                .with_animation(
                    SharedString::from(format!("cs-in-{}", a.id)),
                    gpui::Animation::new(std::time::Duration::from_millis(300))
                        .with_easing(crate::kit::bezier(0.22, 1., 0.36, 1.)),
                    |d, t| d.opacity(t).mt(px(8. * (1. - t))),
                ),
        )
    });
    let main = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .bg(c(APP_BG))
        .child(
            div()
                .h(px(50.))
                .flex_shrink_0()
                .pl(px(28.))
                .pr(px(18.))
                .flex()
                .items_center()
                .border_b_1()
                .border_color(c(0x171717))
                .text_size(px(16.))
                .line_height(px(19.))
                .text_color(c(0xffffff))
                .child(cat.face(Some(s.cat), s.tab).0()),
        )
        .children(tabs)
        .child(
            div()
                .id(SharedString::from(format!("cs-scroll-{}", cat.id)))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&s.scroll)
                .when(s.jumped.is_some(), |d| d.on_scroll(click_wheel(on)))
                .when(!tabbed, |d| d.pt(px(12.)))
                .children(blocks)
                .child(div().h(px(140.))),
        );
    div()
        .size_full()
        .flex()
        .child(nav(s, &cats, &fresh, active, on, cx))
        .child(main)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{device_rows, VoiceView};
    use crate::backend::transcribe::Model;
    use gpui::prelude::*;

    struct ClickableRow(usize);

    impl gpui::Render for ClickableRow {
        fn render(&mut self, _: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
            let flip = cx.listener(|row, _: &gpui::ClickEvent, _, _| row.0 += 1);
            let same = cx.listener(|row, _: &gpui::ClickEvent, _, _| row.0 += 1);
            gpui::div()
                .id("row")
                .on_click(flip)
                .child(gpui::div().w(gpui::px(50.)).debug_selector(|| "switch".into()).child(super::toggle("t", false, false, same)))
        }
    }

    #[gpui::test]
    fn a_switch_in_a_clickable_row_flips_once(cx: &mut gpui::TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, _| ClickableRow(0));
        cx.run_until_parked();
        let at = cx.debug_bounds("switch").expect("the switch is drawn").center();
        cx.simulate_click(at, gpui::Modifiers::default());
        assert_eq!(view.read_with(cx, |row, _| row.0), 1);
    }

    fn voice(large: bool, memory_mb: u64, here: &[&str]) -> VoiceView {
        let models = [("tinyasr", 40, 400), ("base", 142, 700), ("small", 466, 1500), ("large-v3", 1080, 4000)]
            .map(|(name, size, ram)| Model { name, display: name, size, ram, downloaded: here.contains(&name) })
            .to_vec();
        VoiceView {
            models,
            memory_mb,
            large,
            selected: "tinyasr",
            auto_translate: false,
            auto_transcribe: false,
            download: None,
            error: String::new(),
            languages: Vec::new(),
            helper: None,
            fetching: None,
        }
    }

    #[test]
    fn a_file_is_named_by_the_languages_it_reads() {
        assert_eq!(super::language_names(&["en", "es"]), "English, Spanish");
        assert_eq!(super::language_names(&["ku-Sorani", "ku-Kurmanji"]), "Kurdish");
        assert_eq!(super::language_names(&["xx"]), "XX");
    }

    #[test]
    fn a_quick_device_is_recommended_the_largest_speech_model() {
        assert_eq!(voice(true, 16_000, &[]).recommended(), "large-v3");
        assert_eq!(voice(false, 16_000, &[]).recommended(), "tinyasr");
        // Never more than memory can run.
        assert_eq!(voice(true, 2_000, &[]).recommended(), "tinyasr");
    }

    #[test]
    fn an_unusable_speech_choice_falls_back_to_one_that_is_here() {
        assert_eq!(voice(true, 16_000, &[]).fallback("tinyasr"), "tinyasr");
        assert_eq!(voice(true, 16_000, &[]).fallback(""), "tinyasr");
        assert_eq!(voice(false, 16_000, &["large-v3"]).fallback("tinyasr"), "large-v3");
        assert_eq!(voice(false, 16_000, &["small", "base"]).fallback(""), "small");
    }

    fn rows(names: &[&str], default: &str, chosen: Option<&str>) -> Vec<String> {
        let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        let chosen = chosen.map(str::to_string);
        device_rows(&names, default, chosen.as_ref()).map(str::to_string).collect()
    }

    #[test]
    fn the_default_device_is_listed_once() {
        assert_eq!(rows(&["MacBook Pro Speakers", "AirPods"], "MacBook Pro Speakers", None), ["AirPods"]);
        assert_eq!(rows(&["A", "B", "A"], "", None), ["A", "B"]);
    }

    #[test]
    fn a_pinned_default_device_keeps_its_row() {
        assert_eq!(
            rows(&["MacBook Pro Speakers", "AirPods"], "MacBook Pro Speakers", Some("MacBook Pro Speakers")),
            ["MacBook Pro Speakers", "AirPods"]
        );
    }
}

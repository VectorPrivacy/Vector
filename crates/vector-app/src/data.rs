//! What the UI shows, in vector-core's own wire types, plus the derivations the Tauri
//! frontend makes from them (names, previews, unread marks, time labels). Each helper names
//! the JS function it mirrors, so a change there has one place to land here.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, TimeZone};
use serde::Deserialize;
use vector_core::chat::SerializableChat;
use vector_core::profile::SlimProfile;

use crate::t;

#[derive(Deserialize, Default)]
struct ChatlistDemo {
    pinned: Vec<String>,
    archived: HashMap<String, u64>,
}

#[derive(Deserialize)]
struct Fixtures {
    now: u64,
    npub: String,
    profiles: Vec<SlimProfile>,
    chats: Vec<SerializableChat>,
    #[serde(default)]
    communities: Vec<Community>,
    #[serde(default)]
    invites: Vec<RawInvite>,
    #[serde(default)]
    audit: Option<serde_json::Value>,
    #[serde(default)]
    sync_report: Option<serde_json::Value>,
    #[serde(default)]
    roles_view: Option<serde_json::Value>,
    #[serde(default)]
    channel_perms: Option<serde_json::Value>,
    #[serde(default)]
    bot_commands: Option<serde_json::Value>,
    #[serde(default)]
    nicknames: HashMap<String, HashMap<String, String>>,
    #[serde(default)]
    timeouts: HashMap<String, HashMap<String, Timeout>>,
    #[serde(default)]
    send_denied: HashMap<String, HashSet<String>>,
    #[serde(default)]
    react_denied: HashMap<String, HashSet<String>>,
    #[serde(default)]
    unlisted: HashMap<String, HashMap<String, String>>,
    #[serde(default)]
    role_graphs: HashMap<String, serde_json::Value>,
    #[serde(default)]
    moderation: Option<serde_json::Value>,
    #[serde(default)]
    policy_presets: Option<serde_json::Value>,
    #[serde(default)]
    embeds: HashMap<String, serde_json::Value>,
    #[serde(default)]
    packs: HashMap<String, vector_core::emoji_packs::EmojiPack>,
    #[serde(default)]
    marketplace: Vec<vector_core::webxdc::MarketplaceApp>,
    #[serde(default)]
    hub: Vec<crate::backend::hub::Listing>,
    #[serde(default)]
    old_wallet: Option<serde_json::Value>,
    /// Pins and archived chats, which VECTOR_CHATLIST_DEMO=1 applies.
    #[serde(default)]
    chatlist_demo: Option<ChatlistDemo>,
    /// More communities for the rail, which VECTOR_RAIL_DEMO=1 adds.
    #[serde(default)]
    rail_demo: Vec<Community>,
    /// Who is in each voice call, and ours: VECTOR_VOICE=present|joined|held|video picks one.
    #[serde(default)]
    voice_demo: Option<serde_json::Value>,
    /// Each channel's pins, which VECTOR_PINS=1 applies.
    #[serde(default)]
    pins_demo: HashMap<String, serde_json::Value>,
    #[serde(default)]
    server_demo: HashMap<String, serde_json::Value>,
    /// Transport states by name, which VECTOR_NET=<name> shows; `i2p_config` is I2P's settings.
    #[serde(default)]
    net_demo: serde_json::Value,
    /// NIP-11 names, icons and AUTH by relay URL, as `get_relay_info` answers.
    #[serde(default)]
    relay_info: HashMap<String, serde_json::Value>,
    /// A Forum channel, its chat, locks and unread posts, which VECTOR_FORUM=1 adds.
    #[serde(default)]
    forum_demo: Option<ForumDemo>,
    /// Replies threaded under a channel message, which VECTOR_THREADS=1 adds.
    #[serde(default)]
    thread_demo: Option<ThreadDemo>,
}

#[derive(Deserialize)]
struct ThreadDemo {
    chat: String,
    replies: Vec<vector_core::types::Message>,
}

#[derive(Deserialize)]
struct ForumDemo {
    community: String,
    channel: Channel,
    chat: SerializableChat,
    #[serde(default)]
    locks: HashMap<String, String>,
    #[serde(default)]
    unread: HashSet<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Art {
    pub icon: Option<String>,
    pub banner: Option<String>,
}

/// `list_community_invites`' row: the bundle still as its JSON.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInvite {
    pub community_id: String,
    pub bundle_json: String,
    pub inviter_npub: String,
    pub received_at: i64,
    pub sent_at: i64,
    pub ends_at: i64,
}

/// A Community invite waiting on Accept or Decline.
#[derive(Clone, Debug, Default)]
pub struct Invite {
    pub community_id: String,
    pub name: String,
    pub inviter: String,
    /// The owner's hex key, as the bundle carries it.
    pub owner: Option<String>,
    pub relays: Vec<String>,
    /// The bundled logo's encrypted blob ref.
    pub icon: Option<vector_core::community::CommunityImage>,
    pub received_at: i64,
    pub sent_at: i64,
    pub ends_at: i64,
}

impl From<RawInvite> for Invite {
    fn from(r: RawInvite) -> Self {
        #[derive(Deserialize, Default)]
        #[serde(default)]
        struct Bundle {
            name: String,
            owner: Option<String>,
            relays: Vec<String>,
            // Loose, so a malformed logo can't cost the invite its name.
            icon: Option<serde_json::Value>,
        }
        let b: Bundle = serde_json::from_str(&r.bundle_json).unwrap_or_default();
        Self {
            community_id: r.community_id,
            name: match crate::kit::one_line(&b.name) {
                n if n.is_empty() => t::community_unnamed().into(),
                n => n.into_owned(),
            },
            inviter: r.inviter_npub,
            owner: b.owner,
            relays: b.relays,
            icon: b.icon.and_then(|v| serde_json::from_value(v).ok()),
            received_at: r.received_at,
            sent_at: r.sent_at,
            ends_at: r.ends_at,
        }
    }
}

/// One Community as `list_communities` summarises it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Community {
    pub community_id: String,
    #[serde(deserialize_with = "crate::kit::one_line_de")]
    pub name: String,
    pub description: String,
    pub is_owner: bool,
    pub has_icon: bool,
    pub channels: Vec<Channel>,
    pub categories: Vec<Category>,
    pub primary_channel: Option<String>,
    pub owner_npub: Option<String>,
    pub dissolved: bool,
    /// Fixtures carry the roster; a live account asks for it on open.
    pub members: Vec<String>,
    pub relays: Vec<String>,
    pub voice_relays: Vec<String>,
    /// The chat channel Join/Leave lines go to; `None` while they're off.
    pub system_channel: Option<String>,
    /// The channel new members open first; `None` for the default.
    pub landing_channel: Option<String>,
    /// Fixtures name local files; a live community's resolve into `Store::art`.
    pub icon: Option<String>,
    pub banner: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Channel {
    pub channel_id: String,
    #[serde(deserialize_with = "crate::kit::one_line_de")]
    pub name: String,
    pub private: bool,
    #[serde(default = "yes")]
    pub readable: bool,
    pub category_id: Option<String>,
    pub topic: Option<String>,
    /// `chat` or `voice`.
    pub view: String,
    pub restricted: bool,
    pub can_post: bool,
    /// Lockdown: every write, votes too, comes only from writers.
    pub locked: bool,
    pub my_permissions: Option<String>,
    /// When a Private Channel stopped being public, in ms.
    pub public_until: Option<u64>,
    /// The Self-Destruct Timer in force, in seconds.
    pub timer: Option<u64>,
    /// Its own timer: `None` inherits the Category's, `Some(0)` keeps forever.
    pub own_timer: Option<u64>,
    /// A Forum's tags, required tag, default order and auto-lock.
    pub forum: ForumMeta,
    /// This account locks, retitles and retags others' posts here.
    pub manage_threads: bool,
    #[serde(default = "yes")]
    pub can_comment: bool,
}

/// `ForumSettings` as `list_communities` carries it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct ForumMeta {
    pub tags: Vec<vector_core::community::forum::ForumTag>,
    pub require_tag: bool,
    /// `active` or `newest`.
    pub sort: String,
    /// `list` or `gallery`.
    pub layout: String,
    pub autolock_secs: u64,
}

impl ForumMeta {
    pub fn tag(&self, id: &str) -> Option<&vector_core::community::forum::ForumTag> {
        self.tags.iter().find(|t| t.id == id)
    }

    pub fn newest(&self) -> bool {
        self.sort == "newest"
    }

    pub fn gallery(&self) -> bool {
        self.layout == "gallery"
    }
}

/// Why a post collapses to a one-line placeholder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hidden {
    Blocked,
    Unauthorized,
    NoSend,
    TimedOut,
}

impl Hidden {
    pub fn label(self) -> gpui::SharedString {
        match self {
            Hidden::Blocked => t::hidden_blocked(),
            Hidden::Unauthorized => t::hidden_unauthorized(),
            Hidden::NoSend => t::hidden_no_send(),
            Hidden::TimedOut => t::hidden_timed_out(),
        }
    }
}

/// A running Timeout, in unix seconds.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Timeout {
    pub from: u64,
    pub until: u64,
}

fn yes() -> bool {
    true
}

impl Channel {
    pub fn is_voice(&self) -> bool {
        self.view == "voice"
    }

    pub fn is_forum(&self) -> bool {
        self.view == "forum"
    }

    /// Replies in a thread here stay off the channel's own timeline.
    pub fn threads_apart(&self) -> bool {
        !self.is_forum()
    }

    /// Listed: a private channel only with its current key, and only with View.
    pub fn visible(&self) -> bool {
        const VIEW_CHANNEL: u64 = 1 << 13;
        !(self.private && !self.readable)
            && self.my_permissions.as_deref().and_then(|p| p.parse::<u64>().ok()).is_none_or(|p| p & VIEW_CHANNEL != 0)
    }
}

/// Why a Community's channel list has nothing in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoChannels {
    /// It has none.
    NoneMade,
    /// Every one is closed to this account.
    NoAccess,
    /// This account may see one, whose key hasn't arrived.
    AwaitingKeys,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Category {
    pub category_id: String,
    #[serde(deserialize_with = "crate::kit::one_line_de")]
    pub name: String,
    /// The Self-Destruct Timer its Channels inherit, in seconds.
    pub timer: Option<u64>,
}


impl Community {
    /// The channels its channel list shows: viewable, and loose or in a Category that exists.
    pub fn listed_channels(&self) -> impl Iterator<Item = &Channel> {
        self.channels.iter().filter(|ch| {
            ch.visible() && ch.category_id.as_deref().is_none_or(|id| self.categories.iter().any(|c| c.category_id == id))
        })
    }

    pub fn channel(&self, id: &str) -> Option<&Channel> {
        self.channels.iter().find(|c| c.channel_id == id)
    }

    pub fn no_channels(&self) -> Option<NoChannels> {
        const VIEW_CHANNEL: u64 = 1 << 13;
        if self.listed_channels().next().is_some() {
            return None;
        }
        let granted = |c: &Channel| c.my_permissions.as_deref().and_then(|p| p.parse::<u64>().ok()).is_some_and(|p| p & VIEW_CHANNEL != 0);
        Some(match self.channels.as_slice() {
            [] => NoChannels::NoneMade,
            all if all.iter().any(|c| c.private && !c.readable && granted(c)) => NoChannels::AwaitingKeys,
            _ => NoChannels::NoAccess,
        })
    }

    /// The channel a Community opens on: its primary, else its first readable text channel.
    pub fn landing(&self) -> Option<&Channel> {
        self.landing_channel
            .as_deref()
            .and_then(|id| self.channel(id))
            .filter(|c| c.visible())
            .or_else(|| self.primary_channel.as_deref().and_then(|id| self.channel(id)).filter(|c| c.visible()))
            .or_else(|| self.channels.iter().find(|c| !c.is_voice() && c.visible()))
    }
}

pub type Roster = (Vec<String>, Vec<String>, HashMap<String, String>);

/// A field read freely but changed only through [`Watched::edit`], which counts the change: a
/// view that caches what it derived from the field rebuilds when the count moves.
#[derive(Default)]
pub struct Watched<T> {
    value: T,
    seq: u64,
}

impl<T> Watched<T> {
    pub fn new(value: T) -> Self {
        Self { value, seq: 0 }
    }

    /// The field, for a change.
    pub fn edit(&mut self) -> &mut T {
        self.seq += 1;
        &mut self.value
    }

    /// How many times it has been handed out for a change.
    pub fn seq(&self) -> u64 {
        self.seq
    }
}

impl<T> std::ops::Deref for Watched<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: FromIterator<A>, A> FromIterator<A> for Watched<T> {
    fn from_iter<I: IntoIterator<Item = A>>(iter: I) -> Self {
        Self::new(T::from_iter(iter))
    }
}

impl<T> From<T> for Watched<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<'a, T> IntoIterator for &'a Watched<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        (&self.value).into_iter()
    }
}

/// An id's place in a list, valid while the list's [`Watched::seq`] holds.
#[derive(Default)]
struct Index {
    seq: Option<u64>,
    at: HashMap<Box<str>, u32>,
}

impl Index {
    /// The first place `id` holds (as a front-to-back search finds it), rebuilt from `ids` when
    /// the list has changed since.
    fn find<'a, I: Iterator<Item = (&'a str, usize)>>(&mut self, seq: u64, id: &str, ids: impl FnOnce() -> I) -> Option<usize> {
        if self.seq != Some(seq) {
            self.at.clear();
            for (key, ix) in ids() {
                self.at.entry(key.into()).or_insert(ix as u32);
            }
            self.seq = Some(seq);
        }
        self.at.get(id).map(|&ix| ix as usize)
    }
}

#[derive(Default)]
struct Lookup {
    chats: std::cell::RefCell<Index>,
    communities: std::cell::RefCell<Index>,
    channels: std::cell::RefCell<Index>,
}

pub struct Store {
    pub my_npub: String,
    pub profiles: Watched<HashMap<String, Box<UiProfile>>>,
    /// Newest activity first, as the chat list orders them.
    pub chats: Watched<Vec<SerializableChat>>,
    /// Where relative `avatar_cached` paths resolve.
    pub media_root: PathBuf,
    /// A frozen clock for reproducible renders; `None` follows the wall clock.
    pub frozen_now_ms: Option<u64>,
    /// Unread counts from the database (a live account holds only each chat's last message);
    /// `None` counts from the messages held.
    pub unread: Option<HashMap<String, u32>>,
    /// Unread threads this account is in, by text channel, from the database.
    pub unread_threads: HashMap<String, HashSet<String>>,
    /// How often each chat's or Community's row in the list has changed: part of the row's key.
    row_changes: HashMap<String, u64>,
    /// Request senders a Community we hold counts as a member: their pictures show.
    pub mutuals: std::collections::HashSet<String>,
    pub communities: Watched<Vec<Community>>,
    pub invites: Vec<Invite>,
    /// The fixtures' Audit Log, as `get_community_audit_log` answers.
    pub fixture_audit: Option<serde_json::Value>,
    /// The fixtures' Sync Report reads: `{ control, epoch }`.
    pub fixture_sync_report: Option<serde_json::Value>,
    pub fixture_roles: Option<serde_json::Value>,
    pub fixture_channel_perms: Option<serde_json::Value>,
    /// Fixtures: each chat's bots and their commands, as `get_chat_commands` answers.
    pub fixture_bot_commands: Option<serde_json::Value>,
    /// `get_moderation_intel` and `policy_presets`, as they answer.
    pub fixture_moderation: Option<serde_json::Value>,
    /// Fixtures: `{ present: { channel: [member] }, session }` under VECTOR_VOICE.
    pub fixture_voice: Option<serde_json::Value>,
    pub fixture_pins: HashMap<String, serde_json::Value>,
    /// Media servers' dialogs, by URL: `info`, `stats`, `status` and `caps`.
    pub fixture_servers: HashMap<String, serde_json::Value>,
    /// The transport state VECTOR_NET picks, and I2P's settings.
    pub fixture_net: Option<serde_json::Value>,
    pub fixture_i2p: Option<serde_json::Value>,
    pub fixture_presets: Option<serde_json::Value>,
    /// `fetch_nostr_embed`'s answers, by reference.
    pub fixture_embeds: HashMap<String, serde_json::Value>,
    /// Who is typing, by chat: their npubs and when the list last changed (ms).
    pub typing: HashMap<String, (Vec<String>, u64)>,
    /// What each of them is doing, by chat then npub. Absent is plain typing.
    pub doing: HashMap<String, HashMap<String, crate::doing::Doing>>,
    /// Live presence of the people watched, by npub; absent is unknown (no dot).
    pub presence: HashMap<String, vector_core::presence::View>,
    /// This account's status settings as the backend last reported them: the UI reads these,
    /// never core's own store.
    pub my_presence: Option<vector_core::presence::Config>,
    /// Our own dot's boot state: None draws it as is (fixtures), Some(None) is a spinner while
    /// our status syncs, Some(Some(t)) is when it synced (the spinner hands over to the dot).
    pub own_dot: Option<Option<web_time::Instant>>,
    /// Each chat's system lines (joins, leaves, wallpaper and Pins changes), oldest first.
    pub system: HashMap<String, Vec<SysLine>>,
    /// Whether this account sees which invite link brought each member, by community: holding
    /// Create Invites. Absent until asked.
    pub invite_sight: HashMap<String, bool>,
    /// `fetch_emoji_pack_by_naddr`'s answers.
    pub fixture_packs: HashMap<String, vector_core::emoji_packs::EmojiPack>,
    pub fixture_market: Vec<vector_core::webxdc::MarketplaceApp>,
    /// The fixtures' Vector Hub listings, icons as local files.
    pub fixture_hub: Vec<crate::backend::hub::Listing>,
    /// The retired wallet's keys, codes and chat payments.
    pub fixture_wallet: Option<serde_json::Value>,
    /// Payments from the retired wallet, shown in chats as history, by message id.
    pub payments: HashMap<String, Payment>,
    /// The account once held a wallet: its keys can still be exported.
    pub old_wallet: bool,
    /// Each community's nicknames, npub → name.
    pub nicknames: Watched<HashMap<String, HashMap<String, String>>>,
    /// Each community's last roster read: members, admins, unlisted.
    pub rosters: HashMap<String, Roster>,
    /// Where this account's banner bakes live, once known.
    pub banner_bakes: Option<PathBuf>,
    /// The banner on screen, read from its bake (`None`: it has none yet).
    pub banner_shown: std::cell::RefCell<Option<(PathBuf, Option<std::sync::Arc<gpui::RenderImage>>)>>,
    /// Banners read and since replaced, for their GPU copies to go.
    pub banner_retired: std::cell::RefCell<Vec<std::sync::Arc<gpui::RenderImage>>>,
    /// Each community's running Timeouts, npub → its span.
    pub timeouts: HashMap<String, HashMap<String, Timeout>>,
    /// Per channel, the authors seen there who can't send in it.
    pub send_denied: HashMap<String, HashSet<String>>,
    /// Per channel, the reactors seen there who can't react in it: their reactions don't count.
    pub react_denied: HashMap<String, HashSet<String>>,
    /// Per channel, every reactor asked about.
    pub react_checked: HashMap<String, HashSet<String>>,
    /// Fixtures' members seen posting outside the Guestbook, by community.
    pub fixture_unlisted: HashMap<String, HashMap<String, String>>,
    /// Each community's role graph, once read: roster sections and name colours.
    pub role_graphs: Watched<HashMap<String, crate::community::Graph>>,
    /// A hash of the JSON each role graph was parsed from: a read of the same graph parses nothing.
    pub role_graph_src: HashMap<String, u64>,
    /// Each Community's taggable Roles and @everyone rule, once read.
    pub mention_rules: HashMap<String, crate::mentions::Rules>,
    /// Collapsed posts tapped open in the open chat.
    pub unveiled: HashSet<String>,
    /// Game invite topics: when each was last seen played, and when its relays were last asked.
    pub game_seen: HashMap<String, u64>,
    pub game_asked: HashMap<String, u64>,
    /// Each community's logo and banner as local files, once resolved.
    pub art: HashMap<String, Art>,
    pub hidden_banners: Vec<String>,
    pub streamer: Streamer,
    /// The synced setting that switches the link cards' players off.
    pub players_off: bool,
    /// Channels whose start was reached but whose oldest epochs this account never held.
    pub history_limited: std::collections::HashSet<String>,
    /// Fixtures: each locked Forum post's locker (empty for an auto-lock).
    pub forum_locks: HashMap<String, String>,
    /// Fixtures: Forum posts with unread activity.
    pub forum_unread: HashSet<String>,
    /// Why YouTube refused to play a card's video here, by message: it then opens on YouTube.
    pub player_refused: HashMap<String, String>,
    /// Where each chat, community and channel sits, rebuilt after a change to its list.
    lookup: Lookup,
    /// Pinned chat-list rows in pin order: a DM's npub or a community's id.
    pub pinned: Vec<String>,
    /// Archived DMs: chat id → the newest message time when archived.
    pub archived: HashMap<String, u64>,
    /// The community rail's synced order and folders.
    pub rail: vector_core::rail_layout::RailLayout,
}

/// What Streamer Mode shows for a hidden person's name: fixed length, so it says nothing.
pub const STREAM_DOTS: &str = "\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}";

/// Streamer Mode, from the account's synced settings.
#[derive(Clone, PartialEq)]
pub struct Streamer {
    pub on: bool,
    pub hide_wallpapers: bool,
    /// The stream's SipHash key; until a seed is read, one that never leaves memory.
    key: [u8; 16],
}

impl Default for Streamer {
    fn default() -> Self {
        let mut key = [0u8; 16];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut key);
        Self { on: false, hide_wallpapers: true, key }
    }
}

impl Streamer {
    pub fn set(&mut self, view: &vector_core::synced_prefs::StreamerSettings) {
        self.on = view.on;
        self.hide_wallpapers = view.hide_wallpapers;
        let digit = |b: u8| (b as char).to_digit(16);
        let bytes = view.seed.as_bytes();
        if bytes.len() == 32 && bytes.iter().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b)) {
            for (i, pair) in bytes.chunks(2).enumerate() {
                self.key[i] = (digit(pair[0]).unwrap() * 16 + digit(pair[1]).unwrap()) as u8;
            }
        }
    }

    /// The npub's 64-bit tag under this stream's key: tints take the low half, codes the high.
    fn tag(&self, npub: &str) -> u64 {
        #[allow(deprecated)]
        let mut h = std::hash::SipHasher::new_with_keys(
            u64::from_le_bytes(self.key[..8].try_into().unwrap()),
            u64::from_le_bytes(self.key[8..].try_into().unwrap()),
        );
        std::hash::Hasher::write(&mut h, npub.as_bytes());
        std::hash::Hasher::finish(&h)
    }

    /// A hidden person's avatar: a solid circle whose hue is all that tells them apart.
    pub fn tint(&self, npub: &str) -> PathBuf {
        let hue = (self.tag(npub) & 0xffff_ffff) % 360;
        let dir = std::env::temp_dir().join("vector-stream-tints-v1");
        let path = dir.join(format!("{hue}.svg"));
        if !path.exists() {
            let (r, g, b) = hsl(hue as f32, 0.48, 0.46);
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(
                &path,
                // i18n-exempt: markup
                format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256"><circle cx="128" cy="128" r="128" fill="#{r:02x}{g:02x}{b:02x}"/></svg>"##),
            );
        }
        path
    }

    /// A short per-stream label for a hidden person: `len` hex digits of the tag's high half.
    pub fn code(&self, npub: &str, len: usize) -> String {
        format!("{:08x}", self.tag(npub) >> 32)[..len.min(8)].to_string()
    }
}

fn hsl(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let a = s * l.min(1. - l);
    let f = |n: f32| {
        let k = (n + h / 30.) % 12.;
        let v = l - a * (k - 3.).min(9. - k).clamp(-1., 1.);
        (v * 255.).round() as u8
    };
    (f(0.), f(8.), f(4.))
}

impl Store {
    /// The player loads outside `vector_core::transport`, so only a settled Clearnet allows it.
    pub fn players_available(&self) -> bool {
        !self.players_off
            && (std::env::var_os("VECTOR_PLAYERS").is_some() || vector_core::transport::preference() == Some(vector_core::transport::Kind::Clearnet))
    }

    pub fn from_fixtures(path: &Path) -> anyhow::Result<Self> {
        Self::from_fixture_json(&std::fs::read(path)?, path.parent().unwrap_or(Path::new(".")))
    }

    /// The fixture store from its JSON, with its media relative to `root`.
    pub fn from_fixture_json(json: &[u8], root: &Path) -> anyhow::Result<Self> {
        let mut f: Fixtures = serde_json::from_slice(json)?;
        let demo = match std::env::var_os("VECTOR_CHATLIST_DEMO") {
            Some(_) => f.chatlist_demo.unwrap_or_default(),
            None => ChatlistDemo::default(),
        };
        let mut chats = f.chats;
        let forum = f.forum_demo.take().filter(|_| std::env::var_os("VECTOR_FORUM").is_some());
        if let Some(demo) = &forum {
            chats.push(demo.chat.clone());
            if let Some(c) = f.communities.iter_mut().find(|c| c.community_id == demo.community) {
                c.channels.push(demo.channel.clone());
            }
        }
        // VECTOR_THREADS=unread: with every one of them unread.
        let mut unread_threads: HashMap<String, HashSet<String>> = HashMap::new();
        if let Some(demo) = f.thread_demo.take().filter(|_| std::env::var_os("VECTOR_THREADS").is_some())
            && let Some(chat) = chats.iter_mut().find(|c| c.id == demo.chat)
        {
            if std::env::var("VECTOR_THREADS").is_ok_and(|v| v == "unread") {
                unread_threads.insert(demo.chat.clone(), demo.replies.iter().filter_map(|m| m.thread.clone()).collect());
            }
            chat.messages.extend(demo.replies);
            chat.messages.sort_by_key(|m| m.at);
        }
        // VECTOR_REQUESTS=<n>: the last n chats lose our side, so they wait under Requests.
        let requests = std::env::var("VECTOR_REQUESTS")
            .ok()
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(0);
        let from = chats.len().saturating_sub(requests);
        for chat in &mut chats[from..] {
            chat.messages.retain(|m| !m.mine);
        }
        // VECTOR_NOTIFY=<0|1|2>: every chat's resolved level. VECTOR_PINGS=1: each Community
        // channel's newest message tags us.
        if let Some(level) = std::env::var("VECTOR_NOTIFY").ok().and_then(|n| n.parse::<u8>().ok()) {
            for chat in &mut chats {
                chat.notify = level;
            }
        }
        // VECTOR_MUTED=1: every other chat muted (rung down to Mentions, as core resolves it).
        // VECTOR_COMMUNITY_MUTED=1: the Communities themselves.
        if std::env::var_os("VECTOR_MUTED").is_some() {
            for chat in chats.iter_mut().skip(1).step_by(2) {
                chat.muted = true;
                chat.notify = chat.notify.max(1);
            }
        }
        if std::env::var_os("VECTOR_COMMUNITY_MUTED").is_some() {
            for chat in chats.iter_mut().filter(|c| c.chat_type == vector_core::chat::ChatType::Community) {
                chat.community_muted = true;
                chat.muted = true;
                chat.notify = chat.notify.max(1);
            }
        }
        if std::env::var_os("VECTOR_PINGS").is_some() {
            for chat in chats.iter_mut().filter(|c| c.chat_type == vector_core::chat::ChatType::Community) {
                if let Some(m) = chat.messages.iter_mut().rev().find(|m| !m.mine) {
                    m.content = format!("@{} {}", f.npub, m.content);
                    chat.last_read.clear();
                }
            }
        }
        chats.sort_by_key(|c| std::cmp::Reverse(last_activity(c)));
        crate::relayinfo::set_fixture(
            std::mem::take(&mut f.relay_info),
            root.to_path_buf(),
        );
        details::reset(&f.npub, true);
        let mut store = Self {
            my_npub: f.npub,
            profiles: f.profiles.into_iter().map(|p| {
                let (id, p) = UiProfile::keyed(p);
                (id, Box::new(p))
            }).collect(),
            chats: chats.into(),
            media_root: root.to_path_buf(),
            frozen_now_ms: Some(f.now),
            unread: None,
            unread_threads: HashMap::new(),
            row_changes: HashMap::new(),
            mutuals: Default::default(),
            communities: match std::env::var_os("VECTOR_RAIL_DEMO") {
                Some(_) => f.communities.into_iter().chain(f.rail_demo).collect(),
                None => f.communities.into(),
            },
            invites: f.invites.into_iter().map(Invite::from).collect(),
            fixture_audit: f.audit,
            fixture_sync_report: f.sync_report,
            fixture_roles: f.roles_view,
            fixture_channel_perms: f.channel_perms,
            fixture_bot_commands: f.bot_commands,
            fixture_moderation: f.moderation,
            fixture_voice: std::env::var("VECTOR_VOICE").ok().and_then(|k| {
                let demo = f.voice_demo.as_ref()?;
                // `held`: joined, with a moderator's mute on us.
                let (k, held) = match k.as_str() {
                    "held" => ("joined".to_string(), true),
                    _ => (k, false),
                };
                let mut session = match k.as_str() {
                    "joined" => demo.get("session").cloned(),
                    "video" => demo.get("session_video").cloned(),
                    _ => None,
                };
                if let Some(serde_json::Value::Object(s)) = session.as_mut().filter(|_| held) {
                    s.insert("server_muted".into(), true.into());
                    s.insert("muted".into(), true.into());
                }
                Some(serde_json::json!({ "present": demo.get(&k)?, "session": session }))
            }),
            fixture_pins: if std::env::var_os("VECTOR_PINS").is_some() { f.pins_demo } else { HashMap::new() },
            fixture_servers: f.server_demo,
            fixture_net: std::env::var("VECTOR_NET").ok().and_then(|n| f.net_demo.get(&n).cloned()),
            fixture_i2p: f.net_demo.get("i2p_config").cloned(),
            fixture_presets: f.policy_presets,
            fixture_embeds: f.embeds,
            typing: HashMap::new(),
            doing: HashMap::new(),
            presence: HashMap::new(),
            my_presence: None,
            own_dot: None,
            system: HashMap::new(),
            invite_sight: HashMap::new(),
            fixture_packs: f.packs,
            fixture_market: f.marketplace,
            fixture_hub: f.hub,
            old_wallet: f.old_wallet.is_some(),
            fixture_wallet: f.old_wallet,
            payments: HashMap::new(),
            nicknames: f.nicknames.into(),
            rosters: HashMap::new(),
            banner_bakes: None,
            banner_shown: Default::default(),
            banner_retired: Default::default(),
            timeouts: f.timeouts,
            send_denied: f.send_denied,
            react_denied: f.react_denied,
            react_checked: HashMap::new(),
            unveiled: HashSet::new(),
            game_seen: HashMap::new(),
            game_asked: HashMap::new(),
            fixture_unlisted: f.unlisted,
            role_graphs: f.role_graphs.iter().map(|(k, v)| (k.clone(), crate::community::Graph::parse(v))).collect(),
            role_graph_src: HashMap::new(),
            mention_rules: HashMap::new(),
            art: HashMap::new(),
            hidden_banners: Vec::new(),
            pinned: demo.pinned,
            archived: demo.archived,
            rail: Default::default(),
            players_off: std::env::var_os("VECTOR_PLAYERS").is_none(),
            history_limited: Default::default(),
            forum_locks: HashMap::new(),
            forum_unread: HashSet::new(),
            player_refused: HashMap::new(),
            lookup: Lookup::default(),
            // Fixtures: VECTOR_STREAMER=1 goes live under the mock's seed.
            streamer: {
                let mut st = Streamer::default();
                if std::env::var_os("VECTOR_STREAMER").is_some() {
                    st.set(&vector_core::synced_prefs::StreamerSettings {
                        on: true,
                        seed: "00112233445566778899aabbccddeeff".into(),
                        ..Default::default()
                    });
                }
                st
            },
        };
        if let Some(demo) = forum {
            store.forum_locks = demo.locks;
            store.forum_unread = demo.unread;
        }
        store.forum_unread.extend(unread_threads.values().flatten().cloned());
        store.unread_threads = unread_threads;
        // Fixtures: VECTOR_SYSTEM=1 puts one line of each kind at the end of the first chat.
        if std::env::var_os("VECTOR_SYSTEM").is_some()
            && let Some(chat) = store.chats.first()
        {
            let (id, at) = (chat.id.clone(), chat.messages.last().map_or(0, |m| m.at));
            let npub = chat.messages.iter().rev().find_map(|m| m.npub.clone()).unwrap_or_else(|| id.clone());
            for kind in 0..7u8 {
                let via = (kind == 1).then(|| ("Friends".to_string(), npub.clone())); // i18n-exempt: fixture
                let timer = (kind == 6).then_some(604_800);
                let line = SysLine { id: format!("sys-demo-{kind}"), at: at + 1 + kind as u64, kind, npub: npub.clone(), via, timer };
                store.add_system(&id, line);
            }
        }
        Ok(store)
    }

    /// A live account's store, filled as its events arrive.
    pub fn live() -> Self {
        Self {
            my_npub: String::new(),
            profiles: Default::default(),
            chats: Watched::default(),
            media_root: PathBuf::from("/"),
            frozen_now_ms: None,
            unread: Some(HashMap::new()),
            unread_threads: HashMap::new(),
            row_changes: HashMap::new(),
            mutuals: Default::default(),
            communities: Watched::default(),
            invites: Vec::new(),
            fixture_audit: None,
            fixture_sync_report: None,
            fixture_roles: None,
            fixture_channel_perms: None,
            fixture_bot_commands: None,
            fixture_moderation: None,
            fixture_voice: None,
            fixture_pins: HashMap::new(),
            fixture_servers: HashMap::new(),
            fixture_net: None,
            fixture_i2p: None,
            fixture_presets: None,
            fixture_embeds: HashMap::new(),
            typing: HashMap::new(),
            doing: HashMap::new(),
            presence: HashMap::new(),
            my_presence: None,
            own_dot: None,
            system: HashMap::new(),
            invite_sight: HashMap::new(),
            fixture_packs: HashMap::new(),
            fixture_market: Vec::new(),
            fixture_hub: Vec::new(),
            fixture_wallet: None,
            payments: HashMap::new(),
            old_wallet: false,
            nicknames: Default::default(),
            rosters: HashMap::new(),
            banner_bakes: None,
            banner_shown: Default::default(),
            banner_retired: Default::default(),
            timeouts: HashMap::new(),
            send_denied: HashMap::new(),
            react_denied: HashMap::new(),
            react_checked: HashMap::new(),
            unveiled: HashSet::new(),
            game_seen: HashMap::new(),
            game_asked: HashMap::new(),
            fixture_unlisted: HashMap::new(),
            role_graphs: Default::default(),
            role_graph_src: HashMap::new(),
            mention_rules: HashMap::new(),
            art: HashMap::new(),
            hidden_banners: Vec::new(),
            streamer: Default::default(),
            players_off: false,
            history_limited: Default::default(),
            forum_locks: HashMap::new(),
            forum_unread: HashSet::new(),
            player_refused: HashMap::new(),
            lookup: Lookup::default(),
            pinned: Vec::new(),
            archived: HashMap::new(),
            rail: Default::default(),
        }
    }

    /// `computeRowUnreadCount`: a muted chat or channel never counts as unread.
    /// Every Forum Channel's id.
    pub fn forum_ids(&self) -> Vec<String> {
        self.communities.iter().flat_map(|c| c.channels.iter()).filter(|ch| ch.is_forum()).map(|ch| ch.channel_id.clone()).collect()
    }

    /// Unread somewhere its channel list shows: a channel hidden from us never lights the rail.
    pub fn community_unread(&self, com: &Community) -> bool {
        com.listed_channels().any(|ch| self.chat(&ch.channel_id).is_some_and(|chat| self.channel_unread(chat)))
    }

    /// Every chat lit as unread: DMs, and channels their Community's list shows.
    pub fn unread_chats(&self) -> Vec<String> {
        let dms = self.chats.iter().filter(|c| self.listed(c) && self.unread_count(c) > 0).map(|c| c.id.clone());
        let channels = self
            .communities
            .iter()
            .filter(|com| !com.dissolved)
            .flat_map(|com| com.listed_channels())
            .filter(|ch| self.chat(&ch.channel_id).is_some_and(|chat| self.channel_unread(chat)))
            .map(|ch| ch.channel_id.clone());
        dms.chain(channels).collect()
    }

    /// Unread messages in the channel, or replies in a thread there this account is in.
    pub fn channel_unread(&self, chat: &SerializableChat) -> bool {
        self.unread_count(chat) > 0 || self.threads_unread(chat, None)
    }

    /// Whether a thread in `chat` this account is in holds unread replies, `open` (the one on
    /// screen) aside. A muted channel's never do.
    pub fn threads_unread(&self, chat: &SerializableChat, open: Option<&str>) -> bool {
        !chat.muted && self.unread_threads.get(&chat.id).is_some_and(|t| t.iter().any(|root| Some(root.as_str()) != open))
    }

    /// What `chat`'s row shows changed, and with it its Community's.
    pub fn row_changed(&mut self, chat: &str) {
        let community = self.community_of(chat).map(|c| c.community_id.clone());
        for id in community.into_iter().chain([chat.to_string()]) {
            *self.row_changes.entry(id).or_default() += 1;
        }
    }

    pub fn row_changes(&self, id: &str) -> u64 {
        self.row_changes.get(id).copied().unwrap_or(0)
    }

    pub fn unread_count(&self, chat: &SerializableChat) -> usize {
        if chat.muted {
            return 0;
        }
        match &self.unread {
            Some(counts) => counts.get(&chat.id).copied().unwrap_or(0) as usize,
            None => self.walk_unread(chat),
        }
    }

    /// `countUnreadMessages`: back to `last_read` or our own latest message; a Mark as Unread
    /// counts back to its chosen message instead, past our own replies. A blocked or muted
    /// sender's posts in a Community never count.
    pub fn walk_unread(&self, chat: &SerializableChat) -> usize {
        let from = chat.unread_from.as_str();
        let group = chat.chat_type == vector_core::chat::ChatType::Community;
        let mut n = 0;
        for m in chat.messages.iter().rev() {
            let reached = !from.is_empty() && m.id == from;
            if m.mine {
                if !from.is_empty() && !reached {
                    continue;
                }
                break;
            }
            if from.is_empty() && !chat.last_read.is_empty() && m.id == chat.last_read {
                break;
            }
            let hidden = group
                && m.npub.as_deref().is_some_and(|n| {
                    self.profiles.get(n).is_some_and(|p| p.is_blocked) || self.chat(n).is_some_and(|c| c.muted)
                });
            if !hidden && !self.lapsed(m) {
                n += 1;
            }
            if reached {
                break;
            }
        }
        n
    }

    /// A system line, put in place by time. False when it is already known.
    pub fn add_system(&mut self, chat_id: &str, line: SysLine) -> bool {
        let lines = self.system.entry(chat_id.to_string()).or_default();
        if lines.iter().any(|l| l.id == line.id) {
            return false;
        }
        let at = lines.partition_point(|l| l.at <= line.at);
        lines.insert(at, line);
        true
    }

    /// A payment, as the message it shows as in its chat.
    pub fn add_payment(&mut self, chat_id: &str, p: &serde_json::Value) -> bool {
        use serde_json::Value;
        let Some(id) = p.get("message_id").and_then(Value::as_str) else { return false };
        let sender = p.get("sender").and_then(Value::as_str).unwrap_or_default();
        let npub = if sender.starts_with("npub1") {
            sender.to_string()
        } else {
            nostr_sdk::prelude::PublicKey::from_hex(sender).ok().and_then(|k| nostr_sdk::prelude::ToBech32::to_bech32(&k).ok()).unwrap_or_default()
        };
        self.payments.insert(id.to_string(), Payment { amount: p.get("amount_piv").and_then(Value::as_f64).unwrap_or(0.) });
        let msg = vector_core::types::Message {
            id: id.to_string(),
            at: p.get("at").and_then(Value::as_u64).unwrap_or(0),
            mine: p.get("is_mine").and_then(Value::as_bool).unwrap_or(false),
            npub: Some(npub).filter(|n| !n.is_empty()),
            ..Default::default()
        };
        self.insert_message(chat_id, msg)
    }

    /// A message arrived or was sent: appended, or put in place by time.
    pub fn insert_message(&mut self, chat_id: &str, msg: vector_core::types::Message) -> bool {
        let Some(chat) = self.chat_mut(chat_id) else {
            return false;
        };
        if chat.messages.iter().any(|m| m.id == msg.id) {
            return true;
        }
        let at = chat.messages.partition_point(|m| m.at <= msg.at);
        chat.messages.insert(at, msg);
        self.reposition(chat_id);
        true
    }

    /// A message changed (sent, failed, edited, reacted to): `old_id` is the one it replaces.
    pub fn replace_message(
        &mut self,
        chat_id: &str,
        old_id: &str,
        msg: vector_core::types::Message,
    ) {
        let Some(chat) = self.chat_mut(chat_id) else {
            return;
        };
        let is_it = |m: &vector_core::types::Message| m.id == old_id || m.id == msg.id;
        // One row for it: a copy may already be listed under the new id beside the pending one.
        if let Some(first) = chat.messages.iter().position(is_it) {
            let mut i = 0;
            chat.messages.retain(|m| {
                i += 1;
                i - 1 == first || !is_it(m)
            });
        }
        match chat.messages.iter().position(is_it) {
            // In place while its time holds; a send settles at its own time, which can pass
            // messages that arrived while it was pending.
            Some(i) if chat.messages[i].at == msg.at => chat.messages[i] = msg,
            found => {
                if let Some(i) = found {
                    chat.messages.remove(i);
                }
                let at = chat.messages.partition_point(|m| m.at <= msg.at);
                chat.messages.insert(at, msg);
                self.reposition(chat_id);
            }
        }
    }

    pub fn anyone_typing(&self) -> bool {
        self.typing.keys().any(|c| !self.typers(c).is_empty())
    }

    /// Who is typing in `chat` now, minus anyone blocked.
    pub fn typers(&self, chat: &str) -> Vec<String> {
        match self.typing.get(chat) {
            Some((who, at)) if self.now_ms().saturating_sub(*at) <= TYPING_TTL_MS => who
                .iter()
                .filter(|n| !self.profiles.get(*n).is_some_and(|p| p.is_blocked))
                .filter(|n| self.doing_of(chat, n).is_none_or(|d| d.live(self.now_ms())))
                .cloned()
                .collect(),
            _ => Vec::new(),
        }
    }

    fn doing_of(&self, chat: &str, npub: &str) -> Option<&crate::doing::Doing> {
        self.doing.get(chat)?.get(npub)
    }

    /// [`Self::typers`] with what each is doing.
    pub fn typers_doing(&self, chat: &str) -> Vec<crate::doing::Typer> {
        self.typers(chat).into_iter().map(|n| (self.doing_of(chat, &n).cloned(), n)).map(|(d, n)| (n, d)).collect()
    }

    /// How long `chat` still shows someone typing unless renewed.
    pub fn typing_left(&self, chat: &str) -> Option<std::time::Duration> {
        let (who, at) = self.typing.get(chat)?;
        let now = self.now_ms();
        let left = TYPING_TTL_MS.checked_sub(now.saturating_sub(*at))?;
        // A recording or an upload lapses on its own, ahead of the rest.
        let lapse = who
            .iter()
            .filter_map(|n| self.doing_of(chat, n).filter(|d| d.special()))
            .filter_map(|d| (vector_core::activity::LIVE_SECS * 1000).checked_sub(now.saturating_sub(d.at)))
            .min();
        (!who.is_empty()).then(|| std::time::Duration::from_millis(lapse.map_or(left, |l| l.min(left)) + 1))
    }

    pub fn now_ms(&self) -> u64 {
        self.frozen_now_ms
            .unwrap_or_else(vector_core::clock::now_ms)
    }

    pub fn chat(&self, id: &str) -> Option<&SerializableChat> {
        let chats = &self.chats;
        let ix = self.lookup.chats.borrow_mut().find(chats.seq(), id, || chats.iter().enumerate().map(|(i, c)| (c.id.as_str(), i)));
        ix.and_then(|i| chats.get(i))
    }

    /// A DM opens before its first message: an empty chat until one lands.
    pub fn ensure_dm(&mut self, npub: &str) {
        if self.chat(npub).is_none() {
            let mut interner = vector_core::compact::NpubInterner::new();
            let chat = vector_core::chat::Chat::new_dm(npub.to_string(), &mut interner);
            self.chats.edit().push(chat.to_serializable(&interner));
            self.resort();
        }
    }

    pub fn chat_mut(&mut self, id: &str) -> Option<&mut SerializableChat> {
        self.chats.edit().iter_mut().find(|c| c.id == id)
    }

    /// Where `resort` would move this one chat, the rest already in order: a sync's burst of
    /// messages walks a few chats each instead of every chat's every message.
    fn reposition(&mut self, chat_id: &str) {
        let Some(i) = self.chats.iter().position(|c| c.id == chat_id) else { return };
        let chat = self.chats.edit().remove(i);
        let key = last_activity(&chat);
        let (mut lo, mut hi) = (0, self.chats.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            let k = last_activity(&self.chats[mid]);
            if k > key || (k == key && mid < i) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        self.chats.edit().insert(lo, chat);
    }

    pub fn resort(&mut self) {
        // One key per chat: each is a walk of its messages.
        self.chats
            .edit()
            .sort_by_cached_key(|c| std::cmp::Reverse(last_activity(c)));
    }

    pub fn me(&self) -> Option<&UiProfile> {
        self.profiles.get(&self.my_npub).map(|p| &**p)
    }

    /// `getName` (main.js).
    pub fn name(&self, npub: &str) -> String {
        self.name_in(npub, None)
    }

    /// `streamHidden`: while streaming, anyone but this account who hasn't allowed streams,
    /// a profile not fetched yet included.
    pub fn stream_hidden(&self, npub: &str) -> bool {
        self.streamer.on
            && npub.starts_with("npub1")
            && npub != self.my_npub
            && !self.profiles.get(npub).is_some_and(|p| p.mine || p.stream_consent)
    }

    /// `streamMaskNpubs`: `text` with each hidden person's npub or nprofile as dots, or
    /// `None` when nothing in it is hidden.
    pub fn stream_mask(&self, text: &str) -> Option<String> {
        if !self.streamer.on {
            return None;
        }
        let spans = find_bech_people(text);
        let mut out = String::new();
        let mut last = 0;
        for (start, end, npub) in spans {
            if npub.as_deref().is_some_and(|n| !self.stream_hidden(n)) {
                continue;
            }
            out.push_str(&text[last..start]);
            out.push_str(STREAM_DOTS);
            last = end;
        }
        (last > 0).then(|| {
            out.push_str(&text[last..]);
            out
        })
    }

    /// `resolveMentionText`: tagged npubs as `@name`, for previews and notifications.
    pub fn resolve_mentions(&self, text: &str, community: Option<&str>) -> String {
        let spots = crate::markdown::find_npubs_where(text, |c| {
            c.is_ascii_alphanumeric() || "_/=?&#%.-".contains(c)
        });
        if spots.is_empty() {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        for (start, end, npub) in spots {
            if !self.stream_hidden(npub) && !self.profiles.contains_key(npub) {
                continue;
            }
            out.push_str(&text[last..start]);
            out.push('@');
            out.push_str(&self.name_in(npub, community));
            last = end;
        }
        out.push_str(&text[last..]);
        out
    }

    /// `getName` with a community: its nickname ranks under your own, over their name.
    pub fn name_in(&self, npub: &str, community: Option<&str>) -> String {
        if self.stream_hidden(npub) {
            return STREAM_DOTS.into();
        }
        let nick = community
            .and_then(|c| self.nicknames.get(c))
            .and_then(|n| n.get(npub))
            .filter(|n| !n.is_empty());
        let line = |n: &str| crate::kit::one_line(n).into_owned();
        match self.profiles.get(npub) {
            Some(p) if !p.nickname.is_empty() => line(&p.nickname),
            _ if nick.is_some() => nick.map(|n| line(n)).unwrap_or_default(),
            Some(p) if !p.name.is_empty() => line(&p.name),
            Some(p) if !p.display_name.is_empty() => line(&p.display_name),
            _ => format!("{}…", &npub[..npub.len().min(12)]),
        }
    }

    /// Community invites waiting under Requests (a blocked inviter's are hidden).
    pub fn has_invites(&self) -> bool {
        self.invites.iter().any(|i| !self.profiles.get(i.inviter.as_str()).is_some_and(|p| p.is_blocked))
    }

    /// A DM neither answered nor accepted: it waits under Requests, its media unloaded.
    pub fn is_request(&self, chat: &SerializableChat) -> bool {
        chat.chat_type == vector_core::ChatType::DirectMessage
            && chat.id != self.my_npub
            && !chat.replied
            && !chat.metadata.contains_key(vector_core::chat::ACCEPTED_KEY)
            && !chat.messages.is_empty()
            && !chat.messages.iter().any(|m| m.mine)
    }

    /// Whether any of these ids is a chat still waiting under Requests.
    pub fn any_request<'a>(&self, ids: impl IntoIterator<Item = Option<&'a str>>) -> bool {
        ids.into_iter().flatten().any(|id| self.chat(id).is_some_and(|c| self.is_request(c)))
    }

    /// `chatIsArchived`: archived, and nothing said since the archiving device's newest message.
    pub fn is_archived(&self, chat: &SerializableChat) -> bool {
        chat.chat_type == vector_core::ChatType::DirectMessage
            && self.archived.get(&chat.id).is_some_and(|&at| last_activity(chat) <= at)
    }

    pub fn pin_rank(&self, id: &str) -> Option<usize> {
        self.pinned.iter().position(|p| p == id)
    }

    /// Whether the chat gets a row: a DM once it has content and its sender isn't blocked.
    /// Notes (this account's own DM) lives behind Bookmarks, never in the list.
    pub fn listed(&self, chat: &SerializableChat) -> bool {
        chat.chat_type == vector_core::ChatType::DirectMessage
            && chat.id != self.my_npub
            && !chat.messages.is_empty()
            && !self.profiles.get(&chat.id).is_some_and(|p| p.is_blocked)
    }

    pub fn icon(&self, id: &str) -> Option<PathBuf> {
        let p = self
            .art
            .get(id)
            .and_then(|a| a.icon.as_deref())
            .or_else(|| self.community(id).and_then(|c| c.icon.as_deref()))?;
        Some(self.media_root.join(p))
    }

    /// The banner the community pane shows: none once hidden.
    pub fn banner(&self, id: &str) -> Option<PathBuf> {
        let p = self
            .art
            .get(id)
            .and_then(|a| a.banner.as_deref())
            .or_else(|| self.community(id).and_then(|c| c.banner.as_deref()))?;
        Some(self.media_root.join(p))
    }

    pub fn community(&self, id: &str) -> Option<&Community> {
        let coms = &self.communities;
        let ix = self.lookup.communities.borrow_mut().find(coms.seq(), id, || coms.iter().enumerate().map(|(i, c)| (c.community_id.as_str(), i)));
        ix.and_then(|i| coms.get(i))
    }

    /// The Community a channel chat belongs to.
    /// A name as `chat` shows it: a community channel uses that community's nicknames.
    pub fn chat_name(&self, npub: &str, chat: &str) -> String {
        self.name_in(
            npub,
            self.community_of(chat).map(|c| c.community_id.as_str()),
        )
    }

    /// `npub`'s Timeout in `community`, while it runs.
    pub fn timeout(&self, community: &str, npub: &str) -> Option<Timeout> {
        let now = self.now_ms() / 1000;
        self.timeouts.get(community)?.get(npub).copied().filter(|t| t.until > now)
    }

    /// `channelAllowsReact`: whether I may react in `chat`; a DM always may.
    pub fn can_react(&self, chat: &str) -> bool {
        const ADD_REACTIONS: u64 = 1 << 17;
        self.community_of(chat)
            .and_then(|c| c.channel(chat))
            .and_then(|ch| ch.my_permissions.as_deref())
            .and_then(|p| p.parse::<u64>().ok())
            .is_none_or(|p| p & ADD_REACTIONS != 0)
    }

    /// Votes ride like reactions, except in a Channel in Lockdown, where only writers vote.
    pub fn can_vote(&self, chat: &str) -> bool {
        let Some(community) = self.community_of(chat) else { return false };
        let locked_out = community.channel(chat).is_some_and(|ch| ch.locked && !ch.can_post);
        !community.dissolved && !locked_out && self.can_react(chat)
    }

    /// `countedReactions`: `m`'s reactions less any by someone who can't react in `chat`.
    pub fn counted<'a>(&'a self, chat: &str, m: &'a vector_core::Message) -> impl Iterator<Item = &'a vector_core::types::Reaction> {
        let denied = self.react_denied.get(chat).filter(|d| !d.is_empty());
        m.reactions.iter().filter(move |r| denied.is_none_or(|d| !d.contains(&r.author_id)))
    }

    /// Why the composer can't send in `chat`, as its placeholder.
    pub fn send_lock(&self, chat: &str) -> Option<gpui::SharedString> {
        if self.chat(chat).is_some_and(|c| c.chat_type == vector_core::ChatType::DirectMessage)
            && self.profiles.get(chat).is_some_and(|p| p.is_blocked)
        {
            return Some(t::compose_lock_blocked());
        }
        let community = self.community_of(chat)?;
        let channel = community.channel(chat)?;
        if community.dissolved {
            return Some(t::compose_lock_dissolved());
        }
        const SEND_MESSAGES: u64 = 1 << 14;
        if channel.my_permissions.as_deref().and_then(|p| p.parse::<u64>().ok()).is_some_and(|p| p & SEND_MESSAGES == 0) {
            return Some(t::compose_lock_no_permission());
        }
        if channel.restricted && !channel.can_post {
            return Some(t::compose_lock_key_pending());
        }
        let t = self.timeout(&community.community_id, &self.my_npub)?;
        let until = crate::dates::at_secs(t.until as i64)?;
        Some(t::compose_lock_timed_out(crate::dates::date_time(&until, crate::dates::DateStyle::Weekday, crate::dates::Clock::PADDED)))
    }

    /// A game invite whose game has sat idle for a day: gone from the chat.
    pub fn lapsed(&self, m: &vector_core::Message) -> bool {
        m.xdc_invite.as_deref().is_some_and(|i| {
            !m.pending && !vector_core::xdc_state::invite::standing(m.at, self.game_seen.get(&i.topic).copied(), self.now_ms())
        })
    }

    /// The newest message a chat still shows.
    pub fn last_shown<'a>(&self, chat: &'a SerializableChat) -> Option<&'a vector_core::Message> {
        chat.messages.iter().rev().find(|m| !self.lapsed(m))
    }

    /// `_dmsgPostedTimedOut` and a blocked group author: why `m` shows collapsed, if it does.
    pub fn hidden(&self, chat: &SerializableChat, m: &vector_core::Message) -> Option<Hidden> {
        if self.unveiled.contains(&m.id) {
            return None;
        }
        self.hidden_for(chat, m)
    }

    /// Why a shown post was collapsed, for the line that collapses it again.
    pub fn revealed_as(&self, chat: &SerializableChat, m: &vector_core::Message) -> Option<Hidden> {
        if !self.unveiled.contains(&m.id) {
            return None;
        }
        self.hidden_for(chat, m)
    }

    fn hidden_for(&self, chat: &SerializableChat, m: &vector_core::Message) -> Option<Hidden> {
        if m.mine {
            return None;
        }
        let npub = m.npub.as_deref()?;
        if chat.chat_type != vector_core::ChatType::DirectMessage && self.profiles.get(npub).is_some_and(|p| p.is_blocked) {
            return Some(Hidden::Blocked);
        }
        if m.unauthorized {
            return Some(Hidden::Unauthorized);
        }
        let community = self.community_of(&chat.id)?;
        let was_public = community.channel(&chat.id).and_then(|c| c.public_until).is_some_and(|u| m.at < u);
        if !m.writer && !was_public && self.send_denied.get(&chat.id).is_some_and(|d| d.contains(npub)) {
            return Some(Hidden::NoSend);
        }
        let t = self.timeouts.get(&community.community_id)?.get(npub)?;
        let inside = |ms: u64| ms / 1000 >= t.from && ms / 1000 < t.until;
        let edited = m.edit_history.as_ref().filter(|h| h.len() > 1).and_then(|h| h.last()).is_some_and(|e| inside(e.edited_at));
        (inside(m.at) || edited).then_some(Hidden::TimedOut)
    }

    /// What closes the timeline: a blocked contact, or a community its owner dissolved.
    pub fn end_notice(&self, chat: &str) -> Option<gpui::SharedString> {
        if self.chat(chat).is_some_and(|c| c.chat_type == vector_core::ChatType::DirectMessage)
            && self.profiles.get(chat).is_some_and(|p| p.is_blocked)
        {
            return Some(t::chat_end_blocked());
        }
        let c = self.community_of(chat).filter(|c| c.dissolved)?;
        Some(if c.name.is_empty() { t::chat_end_dissolved() } else { t::chat_end_dissolved_named(c.name.as_str()) })
    }

    pub fn community_of(&self, channel_id: &str) -> Option<&Community> {
        let coms = &self.communities;
        let ix = self.lookup.channels.borrow_mut().find(coms.seq(), channel_id, || {
            coms.iter().enumerate().flat_map(|(i, c)| c.channels.iter().map(move |ch| (ch.channel_id.as_str(), i)))
        });
        ix.and_then(|i| coms.get(i))
    }

    /// A Community channel its list leaves out: nothing opens or quotes it.
    pub fn hidden_channel(&self, id: &str) -> bool {
        self.community_of(id).and_then(|c| c.channel(id)).is_some_and(|c| !c.visible())
    }

    /// `npubIsKnown`: someone we've talked with or let in, so their invites show their logo.
    pub fn knows(&self, npub: &str) -> bool {
        self.chat(npub).is_some_and(|c| !c.messages.is_empty() && !self.is_request(c))
    }

    /// A stranger whose request waits shows no pictures until it's accepted.
    pub fn pictures_held(&self, npub: &str) -> bool {
        self.chat(npub).is_some_and(|c| self.is_request(c)) && !self.mutuals.contains(npub)
    }

    pub fn avatar_path(&self, npub: &str) -> Option<PathBuf> {
        crate::profilewatch::seen(npub);
        if self.stream_hidden(npub) {
            return Some(self.streamer.tint(npub));
        }
        if self.pictures_held(npub) {
            return None;
        }
        let p = self.profiles.get(npub)?;
        (!p.avatar_cached.is_empty()).then(|| self.media_root.join(&*p.avatar_cached))
    }
}

pub fn last_activity(chat: &SerializableChat) -> u64 {
    chat.messages
        .iter()
        .map(|m| m.at)
        .max()
        .unwrap_or(chat.created_at * 1000)
}

/// `findLatestContactMessage`: what a read marks, since the backend's copy of a chat can hold
/// only our own newest message and would then mark nothing.
pub fn newest_theirs(messages: &[vector_core::Message]) -> Option<String> {
    messages.iter().rev().find(|m| !m.mine).map(|m| m.id.clone())
}

/// Messages after `last_read` that someone else sent: `computeListRowUnreadCount`.
pub fn unread_count(chat: &SerializableChat) -> usize {
    let Some(i) = chat.messages.iter().rposition(|m| m.id == chat.last_read) else {
        return chat.messages.iter().filter(|m| !m.mine).count();
    };
    chat.messages[i + 1..].iter().filter(|m| !m.mine).count()
}

/// Typing lapses this long after the last word of it.
pub const TYPING_TTL_MS: u64 = 30_000;

/// `generateTypingText`: a DM already knows who; a group names up to three.
pub fn typing_text(typers: &[String], group: bool, name: impl Fn(&str) -> String) -> Option<String> {
    Some(match typers {
        [] => return None,
        _ if !group => t::typing_dm().into(),
        [a] => t::typing_group(1, &name(a), "", "").into(),
        [a, b] => t::typing_group(2, &name(a), &name(b), "").into(),
        [a, b, c] => t::typing_group(3, &name(a), &name(b), &name(c)).into(),
        _ => t::typing_group(typers.len(), "", "", "").into(),
    })
}

/// The preview line: `chatPreviewText` (render/chatlist/preview.js).
pub fn preview_text(chat: &SerializableChat) -> String {
    let Some(m) = chat.messages.last() else {
        return String::new();
    };
    let body = if m.content.is_empty() && !m.attachments.is_empty() {
        t::chats_preview_file().to_string()
    } else {
        crate::newchat::replace_invite_links(&m.content, &t::chats_preview_invite())
            .lines()
            .next()
            .unwrap_or_default()
            .to_string()
    };
    if m.mine { t::chats_preview_mine(body).to_string() } else { body }
}

/// `timeAgo` (misc.js).
/// What [`time_ago`]'s label depends on: whole minutes elapsed.
pub fn ago_key(now_ms: u64, at_ms: u64) -> u64 {
    now_ms.saturating_sub(at_ms) / 60_000
}

/// [`time_ago`] in a keyed row, which draws anew once it reads differently.
pub fn time_ago_live(now_ms: u64, at_ms: u64) -> String {
    gpui::keyed_for(std::time::Duration::from_millis(60_000 - now_ms.saturating_sub(at_ms) % 60_000));
    time_ago(now_ms, at_ms)
}

pub fn time_ago(now_ms: u64, at_ms: u64) -> String {
    match ago_unit(now_ms, at_ms) {
        (0, _) => t::ago_now().into(),
        (1, n) => t::ago_minutes(n).into(),
        (2, n) => t::ago_hours(n).into(),
        (3, n) => t::ago_days(n).into(),
        (4, n) => t::ago_weeks(n).into(),
        (5, n) => t::ago_months(n).into(),
        (_, n) => t::ago_years(n).into(),
    }
}

/// [`time_ago`]'s unit (now, minutes, hours, days, weeks, months, years) and count: the label
/// changes exactly when this does.
pub fn ago_unit(now_ms: u64, at_ms: u64) -> (u8, u64) {
    let s = now_ms.saturating_sub(at_ms) / 1000;
    match s {
        0..60 => (0, 0),
        60..3600 => (1, s / 60),
        3600..86_400 => (2, s / 3600),
        86_400..604_800 => (3, s / 86_400),
        604_800..2_592_000 => (4, s / 604_800),
        2_592_000..31_536_000 => (5, s / 2_592_000),
        _ => (6, s / 31_536_000),
    }
}

pub fn local(ms: u64) -> DateTime<Local> {
    Local
        .timestamp_millis_opt(ms as i64)
        .single()
        // device-clock: only for a time chrono can't hold.
        .unwrap_or_else(Local::now)
}

/// A message's clock time, as `toLocaleTimeString([], {hour: 'numeric', minute: '2-digit'})`.
pub fn clock(ms: u64) -> String {
    crate::dates::time(&local(ms), crate::dates::Clock::SHORT)
}

/// The date divider's bold half: "Today", "Yesterday", a weekday or a date.
pub fn day_label(now_ms: u64, ms: u64) -> String {
    let (now, then) = (local(now_ms).date_naive(), local(ms).date_naive());
    match (now - then).num_days() {
        0 => t::day_today().into(),
        1 => t::day_yesterday().into(),
        _ => crate::dates::date(&local(ms), crate::dates::DateStyle::Numeric),
    }
}

/// One row of the message timeline; `Message` indexes the chat's `messages`.
pub enum Row {
    /// Above the oldest message: the chat's beginning, or older history on its way.
    Edge(Edge),
    Date {
        label: String,
        time: String,
    },
    Unread,
    /// Under the last message: why nothing new will arrive.
    Notice(String),
    /// `first` heads a streak (avatar and header); otherwise a continuation. `run` counts one
    /// author's blocked messages folded into this row; `shown` the run of one author's shown
    /// collapsed messages this row heads, which hide again together.
    Message {
        index: usize,
        first: bool,
        run: u32,
        shown: u32,
    },
    /// The replies folded under a Forum comment.
    More {
        parent: String,
    },
    /// `index` into the chat's system lines; `count` folds back-to-back repeats of a mergeable one.
    System {
        index: usize,
        count: u32,
    },
}

/// `SystemEvent.svelte`'s line: who did it, and what (`SystemEventType`).
#[derive(Clone, Debug)]
pub struct SysLine {
    pub id: String,
    pub at: u64,
    pub kind: u8,
    pub npub: String,
    /// The invite link that brought a joiner: its label, and its creator's npub.
    pub via: Option<(String, String)>,
    /// A timer change's new timer in seconds, 0 when turned off.
    pub timer: Option<u64>,
}

/// `systemEventSuffix`, as a sentence with the actor's name in `<b>`.
pub fn system_text(kind: u8, name: &str, via: Option<&str>, timer: Option<u64>, count: u32) -> gpui::SharedString {
    let name = crate::kit::escape(name);
    match (kind, via) {
        (0, _) => t::system_left(name),
        (1, Some(link)) => t::system_joined_via(crate::kit::escape(link), name),
        (1, None) => t::system_joined(name),
        (2, _) => t::system_removed(name),
        (3, _) => t::system_wallpaper_changed(count, name),
        (4, _) => t::system_wallpaper_removed(count, name),
        (5, _) => t::system_pins_modified(count, name),
        (6, _) => match timer.filter(|s| *s > 0) {
            Some(secs) => t::system_timer_set(&*timer_label(secs), name),
            None => t::system_timer_off(name),
        },
        _ => format!("<b>{name}</b>").into(),
    }
}

/// A Self-Destruct Timer in its largest whole unit: "1 Week", "30 Days", "10 Seconds".
pub fn timer_label(secs: u64) -> gpui::SharedString {
    const UNITS: [(u64, fn(u64) -> gpui::SharedString); 5] = [
        (31_536_000, |n| t::self_destruct_years(n)),
        (604_800, |n| t::self_destruct_weeks(n)),
        (86_400, |n| t::self_destruct_days(n)),
        (3_600, |n| t::self_destruct_hours(n)),
        (60, |n| t::self_destruct_minutes(n)),
    ];
    UNITS
        .iter()
        .find(|(unit, _)| secs >= *unit && secs % unit == 0)
        .map_or_else(|| t::self_destruct_seconds(secs), |(unit, f)| f(secs / unit))
}

/// `MERGEABLE_SYSTEM_EVENTS`: membership never merges, since who joined is the content.
fn system_merges(kind: u8) -> bool {
    matches!(kind, 3..=5)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Edge {
    Start,
    Loading,
    Retry,
}

const STREAK_WINDOW_MS: u64 = 7 * 60 * 1000;

/// `shouldCollapseStreak` (message-streak.js): same sender within 7 minutes, never a reply.
pub fn collapses(prev: &vector_core::types::Message, cur: &vector_core::types::Message) -> bool {
    if !cur.replied_to.is_empty() || prev.at == 0 || cur.at == 0 {
        return false;
    }
    if cur.at < prev.at || cur.at - prev.at >= STREAK_WINDOW_MS {
        return false;
    }
    match (prev.mine, cur.mine) {
        (true, true) => true,
        (false, false) => match (&prev.npub, &cur.npub) {
            (Some(a), Some(b)) => a == b,
            (None, None) => true,
            _ => false,
        },
        _ => false,
    }
}

/// Where the NEW divider goes, fixed when the chat opens so reading doesn't move it.
#[derive(Clone, Debug, PartialEq)]
pub enum Unread {
    /// Above the first message from someone else after this one (`last_read`).
    After(String),
    /// Above this message (Mark as Unread's `unread_from`).
    At(String),
}

/// Lays a chat's messages out as the Tauri timeline does: a date divider before the first
/// message of each day, and the NEW divider where `read_anchor` puts it.
pub fn timeline(
    chat: &SerializableChat,
    system: &[SysLine],
    all_history: bool,
    now_ms: u64,
    read_anchor: Option<&Unread>,
    commands: Option<&HashSet<String>>,
    blocked: &dyn Fn(&vector_core::Message) -> bool,
    revealed: &dyn Fn(&vector_core::Message) -> bool,
    threads_apart: bool,
    lapsed: &dyn Fn(&vector_core::Message) -> bool,
) -> Vec<Row> {
    let elsewhere = |m: &vector_core::Message| threads_apart && m.thread.is_some();
    let mut prev: Option<usize> = None;
    let mut rows = Vec::with_capacity(chat.messages.len() + 2);
    let mut last_day = None;
    let mut run_head: Option<usize> = None;
    let mut shown_head: Option<usize> = None;
    let at = |id: &str| chat.messages.iter().position(|m| m.id == id);
    let divider = match read_anchor {
        Some(Unread::At(id)) => at(id),
        Some(Unread::After(id)) => at(id).and_then(|r| (r + 1..chat.messages.len()).find(|&i| !chat.messages[i].mine && !elsewhere(&chat.messages[i]))),
        None => None,
    };
    // Lines older than the oldest loaded message wait until that history is in.
    let floor = if all_history { 0 } else { chat.messages.first().map_or(u64::MAX, |m| m.at) };
    let mut sys = system.iter().enumerate().skip_while(|(_, l)| l.at < floor).peekable();
    let mut after_system = false;
    let mut push_system = |rows: &mut Vec<Row>, last_day: &mut Option<chrono::NaiveDate>, upto: u64| {
        let mut any = false;
        while let Some((k, l)) = sys.next_if(|(_, l)| l.at <= upto) {
            let day = local(l.at).date_naive();
            if *last_day != Some(day) {
                rows.push(Row::Date { label: day_label(now_ms, l.at), time: clock(l.at) });
                *last_day = Some(day);
            }
            if let Some(Row::System { index, count }) = rows.last_mut()
                && system[*index].kind == l.kind
                && system_merges(l.kind)
            {
                *count += 1;
            } else {
                rows.push(Row::System { index: k, count: 1 });
            }
            any = true;
        }
        any
    };
    let mut unread_due = false;
    for (i, m) in chat.messages.iter().enumerate() {
        if elsewhere(m) {
            continue;
        }
        if lapsed(m) {
            unread_due |= divider == Some(i);
            continue;
        }
        if push_system(&mut rows, &mut last_day, m.at) {
            after_system = true;
            run_head = None;
            shown_head = None;
        }
        let day = local(m.at).date_naive();
        if last_day != Some(day) {
            rows.push(Row::Date {
                label: day_label(now_ms, m.at),
                time: clock(m.at),
            });
            last_day = Some(day);
            run_head = None;
            shown_head = None;
        }
        if divider == Some(i) || std::mem::take(&mut unread_due) {
            rows.push(Row::Unread);
        }
        // As `deriveWindow`: a day divider doesn't end a streak.
        let first = (after_system || prev.is_none_or(|p| !collapses(&chat.messages[p], m))) && command(m, commands).is_none();
        prev = Some(i);
        after_system = false;
        if !blocked(m) {
            run_head = None;
        } else if let Some(Row::Message { index, run, .. }) = run_head.and_then(|h| rows.get_mut(h))
            && chat.messages[*index].npub == m.npub
        {
            *run += 1;
            continue;
        } else {
            run_head = Some(rows.len());
        }
        let mut shown = 0;
        if !revealed(m) {
            shown_head = None;
        } else if let Some(Row::Message { index, shown, .. }) = shown_head.and_then(|h| rows.get_mut(h))
            && chat.messages[*index].npub == m.npub
        {
            *shown += 1;
        } else {
            shown_head = Some(rows.len());
            shown = 1;
        }
        rows.push(Row::Message { index: i, first, run: 1, shown });
    }
    push_system(&mut rows, &mut last_day, u64::MAX);
    rows
}

/// A slash command worth the passive line: tagged to a bot, bare, or one a bot here declares.
/// An untagged `/word plus prose` nobody declares stays text, so no real content hides.
pub fn command(m: &vector_core::Message, known: Option<&HashSet<String>>) -> Option<(String, Option<String>)> {
    let content = m.content.trim();
    let rest = content.strip_prefix('/')?;
    let len = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let name = &rest[..len];
    if !(1..=32).contains(&name.len()) || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-') {
        return None;
    }
    let bot = m.addressed_bots.first().cloned();
    if bot.is_none() && len != rest.len() && !known.is_some_and(|k| k.contains(name)) {
        return None;
    }
    Some((name.to_string(), bot))
}

/// Whether your own message's text can be edited. A file's caption can, even one not yet written.
pub fn editable(m: &vector_core::Message, known: Option<&HashSet<String>>) -> bool {
    (!m.content.is_empty() || !m.attachments.is_empty()) && m.poll.is_none() && m.xdc_invite.is_none() && command(m, known).is_none()
}

/// `file_type` for an attachment: a nameless audio file is a voice message, whatever its format.
pub fn attachment_type(att: &vector_core::Attachment) -> (&'static str, gpui::SharedString) {
    if att.name.is_empty() && matches!(att.extension.as_str(), "ogg" | "opus" | "m4a") {
        return file_type("wav");
    }
    file_type(&att.extension)
}

/// `getFileTypeInfo` (misc.js): an extension's icon and description.
pub fn file_type(extension: &str) -> (&'static str, gpui::SharedString) {
    let (icon, said): (&'static str, fn() -> gpui::SharedString) = match extension.to_ascii_lowercase().as_str() {
        "png" => ("image", t::file_type_picture),
        "jpg" => ("image", t::file_type_picture),
        "jpeg" => ("image", t::file_type_picture),
        "gif" => ("film", t::file_type_gif_animation),
        "webp" => ("image", t::file_type_picture),
        "jxl" => ("image", t::file_type_picture),
        "heic" | "heif" | "heics" | "heifs" => ("image", t::file_type_picture),
        "svg" => ("image", t::file_type_vector_image),
        "bmp" => ("image", t::file_type_bitmap_image),
        "ico" => ("image", t::file_type_icon),
        "tiff" => ("image", t::file_type_tiff_image),
        "tif" => ("image", t::file_type_tiff_image),
        "raw" => ("image", t::file_type_raw_image),
        "dng" => ("image", t::file_type_raw_image),
        "cr2" => ("image", t::file_type_canon_raw),
        "nef" => ("image", t::file_type_nikon_raw),
        "arw" => ("image", t::file_type_sony_raw),
        "orf" => ("image", t::file_type_olympus_raw),
        "rw2" => ("image", t::file_type_panasonic_raw),
        "wav" => ("mic-on", t::file_type_voice_message),
        "mp3" => ("mic-on", t::file_type_audio_clip),
        "m4a" => ("mic-on", t::file_type_audio_clip),
        "aac" => ("mic-on", t::file_type_audio_clip),
        "flac" => ("mic-on", t::file_type_audio_clip),
        "ogg" => ("mic-on", t::file_type_audio_clip),
        "wma" => ("mic-on", t::file_type_audio_clip),
        "oga" | "opus" => ("mic-on", t::file_type_audio_clip),
        "ape" => ("mic-on", t::file_type_audio_clip),
        "wv" => ("mic-on", t::file_type_audio_clip),
        "aup" => ("mic-on", t::file_type_audacity_project),
        "flp" => ("mic-on", t::file_type_fl_studio_project),
        "als" => ("mic-on", t::file_type_ableton_project),
        "logic" => ("mic-on", t::file_type_logic_project),
        "band" => ("mic-on", t::file_type_garageband_project),
        "mp4" => ("film", t::file_type_video),
        "webm" => ("film", t::file_type_video),
        "mov" => ("film", t::file_type_video),
        "avi" => ("film", t::file_type_video),
        "mkv" => ("film", t::file_type_video),
        "flv" => ("film", t::file_type_flash_video),
        "wmv" => ("film", t::file_type_windows_video),
        "mpg" => ("film", t::file_type_mpeg_video),
        "mpeg" => ("film", t::file_type_mpeg_video),
        "m4v" => ("film", t::file_type_mpeg_4_video),
        "3gp" => ("film", t::file_type_3gp_video),
        "3g2" => ("film", t::file_type_3g2_video),
        "f4v" => ("film", t::file_type_flash_mp4_video),
        "asf" => ("film", t::file_type_advanced_systems_format),
        "rm" => ("film", t::file_type_realmedia),
        "vob" => ("film", t::file_type_dvd_video),
        "ogv" => ("film", t::file_type_ogg_video),
        "mxf" => ("film", t::file_type_material_exchange_format),
        "m2ts" => ("film", t::file_type_blu_ray_video),
        "pdf" => ("file", t::file_type_pdf_document),
        "doc" => ("file", t::file_type_word_document),
        "docx" => ("file", t::file_type_word_document),
        "xls" => ("file", t::file_type_excel_spreadsheet),
        "xlsx" => ("file", t::file_type_excel_spreadsheet),
        "ppt" => ("file", t::file_type_powerpoint_presentation),
        "pptx" => ("file", t::file_type_powerpoint_presentation),
        "odt" => ("file", t::file_type_opendocument_text),
        "ods" => ("file", t::file_type_opendocument_spreadsheet),
        "odp" => ("file", t::file_type_opendocument_presentation),
        "rtf" => ("file", t::file_type_rich_text_document),
        "tex" => ("file", t::file_type_latex_document),
        "pages" => ("file", t::file_type_pages_document),
        "numbers" => ("file", t::file_type_numbers_spreadsheet),
        "key" => ("file", t::file_type_keynote_presentation),
        "txt" => ("file", t::file_type_text_file),
        "md" => ("file", t::file_type_markdown_file),
        "log" => ("file", t::file_type_log_file),
        "csv" => ("file", t::file_type_csv_file),
        "tsv" => ("file", t::file_type_tsv_file),
        "json" => ("file", t::file_type_json_file),
        "xml" => ("file", t::file_type_xml_file),
        "yaml" => ("file", t::file_type_yaml_file),
        "yml" => ("file", t::file_type_yaml_file),
        "toml" => ("file", t::file_type_toml_file),
        "sql" => ("file", t::file_type_sql_file),
        "db" => ("file", t::file_type_database_file),
        "sqlite" => ("file", t::file_type_sqlite_database),
        "zip" => ("folder", t::file_type_zip_archive),
        "rar" => ("folder", t::file_type_rar_archive),
        "7z" => ("folder", t::file_type_7_zip_archive),
        "tar" => ("folder", t::file_type_tar_archive),
        "gz" => ("folder", t::file_type_gzip_archive),
        "bz2" => ("folder", t::file_type_bzip2_archive),
        "xz" => ("folder", t::file_type_xz_archive),
        "tgz" => ("folder", t::file_type_compressed_tar),
        "tbz" => ("folder", t::file_type_compressed_tar),
        "txz" => ("folder", t::file_type_compressed_tar),
        "cab" => ("folder", t::file_type_cabinet_archive),
        "iso" => ("file", t::file_type_disc_image),
        "dmg" => ("file", t::file_type_macos_disk_image),
        "pkg" => ("file", t::file_type_package_file),
        "deb" => ("file", t::file_type_debian_package),
        "rpm" => ("file", t::file_type_rpm_package),
        "apk" => ("file", t::file_type_android_package),
        "ipa" => ("file", t::file_type_ios_app),
        "jar" => ("file", t::file_type_java_archive),
        "war" => ("file", t::file_type_web_archive),
        "ear" => ("file", t::file_type_enterprise_archive),
        "obj" => ("file", t::file_type_3d_object),
        "fbx" => ("file", t::file_type_autodesk_fbx),
        "gltf" => ("file", t::file_type_gl_transmission_format),
        "glb" => ("file", t::file_type_gl_binary),
        "stl" => ("file", t::file_type_stereolithography),
        "ply" => ("file", t::file_type_polygon_file),
        "dae" => ("file", t::file_type_collada),
        "3ds" => ("file", t::file_type_3d_studio),
        "blend" => ("file", t::file_type_blender_file),
        "c4d" => ("file", t::file_type_cinema_4d),
        "max" => ("file", t::file_type_3ds_max),
        "ma" => ("file", t::file_type_maya_ascii),
        "mb" => ("file", t::file_type_maya_binary),
        "usdz" => ("file", t::file_type_universal_scene),
        "dwg" => ("file", t::file_type_autocad_drawing),
        "dxf" => ("file", t::file_type_drawing_exchange),
        "step" => ("file", t::file_type_step_cad),
        "stp" => ("file", t::file_type_step_cad),
        "iges" => ("file", t::file_type_iges_cad),
        "igs" => ("file", t::file_type_iges_cad),
        "sat" => ("file", t::file_type_acis_sat),
        "ipt" => ("file", t::file_type_inventor_part),
        "iam" => ("file", t::file_type_inventor_assembly),
        "prt" => ("file", t::file_type_part_file),
        "sldprt" => ("file", t::file_type_solidworks_part),
        "sldasm" => ("file", t::file_type_solidworks_assembly),
        "slddrw" => ("file", t::file_type_solidworks_drawing),
        "catpart" => ("file", t::file_type_catia_part),
        "catproduct" => ("file", t::file_type_catia_product),
        "js" => ("file", t::file_type_javascript),
        "ts" => ("file", t::file_type_typescript),
        "jsx" => ("file", t::file_type_react_jsx),
        "tsx" => ("file", t::file_type_react_tsx),
        "py" => ("file", t::file_type_python),
        "rs" => ("file", t::file_type_rust),
        "go" => ("file", t::file_type_go),
        "java" => ("file", t::file_type_java),
        "kt" => ("file", t::file_type_kotlin),
        "cpp" => ("file", t::file_type_cpp),
        "cc" => ("file", t::file_type_cpp),
        "cxx" => ("file", t::file_type_cpp),
        "c" => ("file", t::file_type_c),
        "h" => ("file", t::file_type_header_file),
        "hpp" => ("file", t::file_type_cpp_header),
        "cs" => ("file", t::file_type_c_sharp),
        "rb" => ("file", t::file_type_ruby),
        "php" => ("file", t::file_type_php),
        "swift" => ("file", t::file_type_swift),
        "m" => ("file", t::file_type_objective_c),
        "mm" => ("file", t::file_type_objective_cpp),
        "lua" => ("file", t::file_type_lua),
        "r" => ("file", t::file_type_r_script),
        "scala" => ("file", t::file_type_scala),
        "clj" => ("file", t::file_type_clojure),
        "dart" => ("file", t::file_type_dart),
        "ex" => ("file", t::file_type_elixir),
        "elm" => ("file", t::file_type_elm),
        "erl" => ("file", t::file_type_erlang),
        "fs" => ("file", t::file_type_f_sharp),
        "hs" => ("file", t::file_type_haskell),
        "jl" => ("file", t::file_type_julia),
        "nim" => ("file", t::file_type_nim),
        "pl" => ("file", t::file_type_perl),
        "sh" => ("file", t::file_type_shell_script),
        "bash" => ("file", t::file_type_bash_script),
        "zsh" => ("file", t::file_type_zsh_script),
        "fish" => ("file", t::file_type_fish_script),
        "ps1" => ("file", t::file_type_powershell),
        "bat" => ("file", t::file_type_batch_file),
        "cmd" => ("file", t::file_type_command_file),
        "vb" => ("file", t::file_type_visual_basic),
        "vbs" => ("file", t::file_type_vbscript),
        "asm" => ("file", t::file_type_assembly),
        "s" => ("file", t::file_type_assembly),
        "ini" => ("file", t::file_type_ini_config),
        "cfg" => ("file", t::file_type_config_file),
        "conf" => ("file", t::file_type_config_file),
        "config" => ("file", t::file_type_config_file),
        "env" => ("file", t::file_type_environment_file),
        "properties" => ("file", t::file_type_properties_file),
        "plist" => ("file", t::file_type_property_list),
        "gitignore" => ("file", t::file_type_git_ignore),
        "dockerignore" => ("file", t::file_type_docker_ignore),
        "editorconfig" => ("file", t::file_type_editor_config),
        "eslintrc" => ("file", t::file_type_eslint_config),
        "prettierrc" => ("file", t::file_type_prettier_config),
        "html" => ("file", t::file_type_html_file),
        "htm" => ("file", t::file_type_html_file),
        "css" => ("file", t::file_type_css_stylesheet),
        "scss" => ("file", t::file_type_scss_stylesheet),
        "sass" => ("file", t::file_type_sass_stylesheet),
        "less" => ("file", t::file_type_less_stylesheet),
        "vue" => ("file", t::file_type_vue_component),
        "svelte" => ("file", t::file_type_svelte_component),
        "eps" => ("file", t::file_type_encapsulated_postscript),
        "ai" => ("file", t::file_type_adobe_illustrator),
        "sketch" => ("file", t::file_type_sketch_file),
        "fig" => ("file", t::file_type_figma_file),
        "xd" => ("file", t::file_type_adobe_xd),
        "exe" => ("file", t::file_type_executable),
        "msi" => ("file", t::file_type_windows_installer),
        "app" => ("file", t::file_type_macos_application),
        "ttf" => ("file", t::file_type_truetype_font),
        "otf" => ("file", t::file_type_opentype_font),
        "woff" => ("file", t::file_type_web_font),
        "woff2" => ("file", t::file_type_web_font_2),
        "eot" => ("file", t::file_type_embedded_opentype),
        "ics" => ("file", t::file_type_calendar_file),
        "vcf" => ("file", t::file_type_vcard_contact),
        "torrent" => ("file", t::file_type_torrent_file),
        "xdc" => ("gift", t::file_type_mini_app),
        _ => ("file-unknown", t::file_type_unknown_file),
    };
    (icon, said())
}

/// Each `npub1…` or `nprofile1…` in `text`, with any `@` or `nostr:` before it, and the
/// npub it names (`None` for an nprofile that doesn't decode).
pub fn find_bech_people(text: &str) -> Vec<(usize, usize, Option<String>)> {
    use nostr_sdk::prelude::{FromBech32, Nip19Profile, ToBech32};
    let lower = text.to_ascii_lowercase();
    let b = lower.as_bytes();
    let body = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let (hrp, profile) = if b[i..].starts_with(b"npub1") {
            (5, false)
        } else if b[i..].starts_with(b"nprofile1") {
            (9, true)
        } else {
            i += 1;
            continue;
        };
        // Far past any real nprofile; an endless run would be rescanned from every match in it.
        let len = b[i + hrp..].iter().take(4096).take_while(|&&c| body(c)).count();
        let end = i + hrp + len;
        let npub = if profile {
            (len > 0).then_some(()).and_then(|_| Nip19Profile::from_bech32(&lower[i..end]).ok())
                .and_then(|p| p.public_key.to_bech32().ok())
        } else if len >= 58 {
            Some(lower[i..i + 63].to_string())
        } else {
            i = end.max(i + 1);
            continue;
        };
        let end = if profile { end } else { i + 63 };
        let start = if lower[..i].ends_with("nostr:") {
            i - 6
        } else if lower[..i].ends_with('@') {
            i - 1
        } else {
            i
        };
        out.push((start, end, npub));
        i = end;
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_files_message_is_editable_with_or_without_a_caption() {
        let mut m = vector_core::Message::default();
        assert!(!editable(&m, None));
        m.attachments.push(vector_core::Attachment::default());
        assert!(editable(&m, None));
        m.content = "a caption".into();
        assert!(editable(&m, None));
        m.poll = Some(Default::default());
        assert!(!editable(&m, None));
    }

    #[test]
    fn a_lapsed_game_invite_leaves_no_row_day_or_divider_behind() {
        let day = 86_400_000u64;
        let msg = |id: &str, at: u64| vector_core::Message { id: id.into(), at, content: id.into(), ..Default::default() };
        let interner = vector_core::compact::NpubInterner::new();
        let mut chat = vector_core::Chat::new("c".into(), vector_core::ChatType::DirectMessage, Vec::new()).to_serializable(&interner);
        chat.messages = vec![msg("a", 10 * day), msg("gone", 12 * day), msg("b", 14 * day)];
        chat.last_read = "a".into();
        let shape = |anchor: &super::Unread| {
            super::timeline(&chat, &[], true, 15 * day, Some(anchor), None, &|_| false, &|_| false, false, &|m| m.id == "gone")
                .iter()
                .map(|r| match r {
                    super::Row::Date { .. } => "day",
                    super::Row::Unread => "new",
                    super::Row::Message { index, .. } => ["a", "gone", "b"][*index],
                    _ => "?",
                })
                .collect::<Vec<_>>()
        };
        let want = ["day", "a", "day", "new", "b"];
        assert_eq!(shape(&super::Unread::After("a".into())), want);
        assert_eq!(shape(&super::Unread::At("gone".into())), want);
    }

    /// The list clock redraws only when a label's unit or count moves: they move together.
    #[test]
    fn a_time_label_changes_exactly_when_its_unit_does() {
        let at = 1_000_000_000_000u64;
        let mut last = (super::ago_unit(at, at), super::time_ago(at, at));
        for s in (0..40_000_000u64).step_by(7) {
            let now = at + s * 1000;
            let next = (super::ago_unit(now, at), super::time_ago(now, at));
            assert_eq!(next.0 == last.0, next.1 == last.1, "at {s} s");
            last = next;
        }
    }

    use super::*;

    #[test]
    fn bech_people_with_prefixes_and_nprofiles() {
        use nostr_sdk::prelude::{FromBech32, Nip19Profile, PublicKey, ToBech32};
        let npub = "npub1v84qsqlcs56j8dmh6s22eccnpn2d87fdutxhl7rftseh67wzamhqfv9ft6";
        let pk = PublicKey::from_bech32(npub).unwrap();
        let nprofile = Nip19Profile::new(pk, [nostr_sdk::prelude::RelayUrl::parse("wss://relay.example.com").unwrap()]).to_bech32().unwrap();
        let text = format!("hi nostr:{npub} and https://x.io/{nprofile}?a=1 @npub1short");
        let found = find_bech_people(&text);
        assert_eq!(found.len(), 2);
        assert_eq!(&text[found[0].0..found[0].1], format!("nostr:{npub}"));
        assert_eq!(found[1].2.as_deref(), Some(npub));
        assert_eq!(&text[found[1].0..found[1].1], nprofile);
    }

    #[test]
    fn a_link_asks_first_only_while_its_sender_waits_under_requests() {
        use vector_core::types::Message;
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let id = store.chats.iter().find(|c| c.chat_type == vector_core::ChatType::DirectMessage && c.id != store.my_npub && !c.messages.is_empty()).unwrap().id.clone();
        let chat = store.chat_mut(&id).unwrap();
        chat.replied = false;
        chat.metadata.remove(vector_core::chat::ACCEPTED_KEY);
        chat.messages.retain(|m| !m.mine);
        assert!(store.any_request([Some(id.as_str()), None]));
        assert!(store.any_request([None, Some(id.as_str())]));
        assert!(!store.any_request([None, Some("npub1nobody")]));

        let at = store.chat(&id).unwrap().messages.last().unwrap().at + 1;
        store.chat_mut(&id).unwrap().messages.push(Message { id: "reply".into(), at, mine: true, ..Default::default() });
        assert!(!store.any_request([Some(id.as_str()), None]));
    }

    #[test]
    fn a_send_settling_later_moves_past_what_arrived_meanwhile() {
        use vector_core::types::Message;
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let chat = store.chats[0].id.clone();
        let top = store.chat(&chat).unwrap().messages.last().map_or(0, |m| m.at);
        let msg = |id: &str, at: u64, mine: bool| Message { id: id.into(), at, mine, ..Default::default() };
        store.chat_mut(&chat).unwrap().messages.push(msg("local-1", top + 10, true));
        store.insert_message(&chat, msg("theirs", top + 20, false));
        store.replace_message(&chat, "local-1", msg("sent", top + 30, true));
        let ids: Vec<&str> = store.chat(&chat).unwrap().messages.iter().rev().take(2).map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["sent", "theirs"]);
        store.replace_message(&chat, "sent", msg("sent", top + 30, true));
        assert_eq!(store.chat(&chat).unwrap().messages.last().unwrap().id, "sent");
    }

    #[test]
    fn a_send_settling_onto_a_listed_copy_leaves_one_row() {
        use vector_core::types::Message;
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let chat = store.chats[0].id.clone();
        let at = store.chat(&chat).unwrap().messages.last().map_or(0, |m| m.at) + 10;
        let msg = |id: &str| Message { id: id.into(), at, mine: true, ..Default::default() };
        store.insert_message(&chat, msg("local-1"));
        store.insert_message(&chat, msg("real"));
        store.replace_message(&chat, "local-1", msg("real"));
        let ids: Vec<&str> = store.chat(&chat).unwrap().messages.iter().filter(|m| m.at == at).map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["real"]);
    }

    #[test]
    fn a_channels_change_reaches_its_communitys_row_and_no_other() {
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let (com, ch) = store.communities.iter().find_map(|c| Some((c.community_id.clone(), c.channels.first()?.channel_id.clone()))).unwrap();
        let dm = store.chats.iter().map(|c| c.id.clone()).find(|id| store.community_of(id).is_none()).unwrap();
        store.row_changed(&ch);
        assert_eq!([&com, &ch, &dm].map(|id| store.row_changes(id)), [1, 1, 0]);
        store.row_changed(&dm);
        assert_eq!([&com, &ch, &dm].map(|id| store.row_changes(id)), [1, 1, 1]);
    }

    #[test]
    fn a_community_is_unread_only_where_its_channel_list_shows() {
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let (ci, ch) = store
            .communities
            .iter()
            .enumerate()
            .find_map(|(i, c)| c.channels.iter().find(|ch| store.chat(&ch.channel_id).is_some()).map(|ch| (i, ch.channel_id.clone())))
            .unwrap();
        store.unread = Some(HashMap::from([(ch.clone(), 1)]));
        let edit = |store: &mut Store, f: &dyn Fn(&mut Channel)| {
            let mut coms = store.communities.edit();
            f(coms[ci].channels.iter_mut().find(|c| c.channel_id == ch).unwrap());
        };
        let lit = |store: &Store| store.community_unread(&store.communities[ci]) || crate::pings::community(store, &store.communities[ci].community_id) > 0;
        edit(&mut store, &|c| (c.category_id, c.my_permissions) = (None, None));
        assert!(store.community_unread(&store.communities[ci]));
        assert_eq!(store.unread_chats(), [ch.clone()]);
        edit(&mut store, &|c| c.my_permissions = Some("0".into()));
        assert!(!lit(&store), "a channel without View");
        edit(&mut store, &|c| (c.my_permissions, c.private, c.readable) = (None, true, false));
        assert!(!lit(&store), "a private channel without its key");
        edit(&mut store, &|c| (c.private, c.category_id) = (false, Some("gone".into())));
        assert!(!lit(&store), "a channel in a Category that doesn't exist");
        assert!(store.unread_chats().is_empty());
        let dm = store.chats.iter().find(|c| store.listed(c) && c.id != store.my_npub).map(|c| c.id.clone()).unwrap();
        store.unread = Some(HashMap::from([(dm.clone(), 1)]));
        assert_eq!(store.unread_chats(), [dm]);
    }

    #[test]
    fn bech_people_in_text_beyond_ascii() {
        let npub = "npub1v84qsqlcs56j8dmh6s22eccnpn2d87fdutxhl7rftseh67wzamhqfv9ft6";
        let text = format!("東京で café 👍🏽 @{npub} ｗ");
        let found = find_bech_people(&text);
        assert_eq!(found.len(), 1);
        assert_eq!(&text[found[0].0..found[0].1], format!("@{npub}"));
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Payment {
    pub amount: f64,
}

#[cfg(test)]
mod reposition_tests {
    use super::*;

    #[test]
    fn a_lookup_finds_what_a_search_from_the_front_finds() {
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let check = |store: &Store| {
            for c in store.chats.iter() {
                let front = store.chats.iter().find(|x| x.id == c.id).unwrap();
                assert!(std::ptr::eq(store.chat(&c.id).unwrap(), front));
            }
            assert!(store.chat("nobody").is_none());
            assert!(store.community_of("nowhere").is_none());
            for com in store.communities.iter() {
                let front = store.communities.iter().find(|c| c.community_id == com.community_id).unwrap();
                assert!(std::ptr::eq(store.community(&com.community_id).unwrap(), front));
                for ch in &com.channels {
                    let front = store.communities.iter().find(|c| c.channel(&ch.channel_id).is_some()).unwrap();
                    assert!(std::ptr::eq(store.community_of(&ch.channel_id).unwrap(), front));
                }
            }
        };
        assert!(!store.communities.is_empty() && store.communities[0].channels.len() > 1);
        check(&store);
        let mut late = store.chats[0].clone();
        late.id = "late".into();
        store.chats.edit().push(late);
        assert!(store.chat("late").is_some());
        check(&store);
        let gone = store.chats[0].id.clone();
        store.chats.edit().retain(|c| c.id != gone);
        assert!(store.chat(&gone).is_none());
        check(&store);
        store.chats.edit().reverse();
        check(&store);
        let mut fresh = store.communities[0].clone();
        fresh.community_id = "fresh".into();
        for ch in fresh.channels.iter_mut() {
            ch.channel_id = format!("fresh-{}", ch.channel_id);
        }
        let first = fresh.channels[0].channel_id.clone();
        store.communities.edit().push(fresh);
        assert_eq!(store.community_of(&first).map(|c| c.community_id.as_str()), Some("fresh"));
        check(&store);
        let moved = store.communities[0].channels[1].channel_id.clone();
        store.communities.edit()[0].channels.remove(1);
        assert!(store.community_of(&moved).is_none());
        check(&store);
        store.communities.edit().clear();
        assert!(store.community_of(&first).is_none() && store.community("fresh").is_none());
    }

    #[test]
    fn a_moved_chat_lands_where_a_full_resort_puts_it() {
        use vector_core::types::Message;
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let template = store.chats[0].clone();
        store.chats.edit().clear();
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut rand = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        for c in 0..40u64 {
            let mut chat = template.clone();
            chat.id = format!("chat{c}");
            chat.created_at = rand(5);
            chat.messages = (0..rand(4)).map(|i| Message { id: format!("m{c}-{i}"), at: rand(8) * 1000, ..Default::default() }).collect();
            chat.messages.sort_by_key(|m| m.at);
            store.chats.edit().push(chat);
        }
        store.resort();
        for i in 0..2000u64 {
            let chat = format!("chat{}", rand(40));
            let before = store.chats.clone();
            let at = rand(12) * 1000;
            if rand(3) == 0 {
                let old = store.chat(&chat).unwrap().messages.first().map(|m| m.id.clone()).unwrap_or_default();
                store.replace_message(&chat, &old, Message { id: format!("r{i}"), at, ..Default::default() });
            } else {
                store.insert_message(&chat, Message { id: format!("n{i}"), at, ..Default::default() });
            }
            let changed = store.chat(&chat).unwrap().clone();
            let mut expect: Vec<_> = before.into_iter().map(|c| if c.id == chat { changed.clone() } else { c }).collect();
            expect.sort_by_cached_key(|c| std::cmp::Reverse(last_activity(c)));
            let ids = |v: &[SerializableChat]| v.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
            assert_eq!(ids(&store.chats), ids(&expect), "after op {i}");
        }
    }
}

/// A profile as the UI holds it, for each of the thousands a Community roster names: what rows
/// show inline. What only its own screens show is a [`ProfileDetail`], held for the profiles
/// opened lately (see [`details`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiProfile {
    pub name: Box<str>,
    pub display_name: Box<str>,
    pub nickname: Box<str>,
    pub avatar: Box<str>,
    pub avatar_cached: Box<str>,
    pub last_updated: u64,
    pub mine: bool,
    pub bot: bool,
    pub is_blocked: bool,
    pub stream_consent: bool,
    pub(crate) status: Option<Box<vector_core::profile::Status>>,
}

/// The parts of a profile only its own screens show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileDetail {
    pub lud06: Box<str>,
    pub lud16: Box<str>,
    pub banner: Box<str>,
    pub banner_cached: Box<str>,
    pub about: Box<str>,
    pub website: Box<str>,
    pub nip05: Box<str>,
}

impl ProfileDetail {
    pub(crate) fn from_slim(mut p: SlimProfile) -> Self {
        Self::of(&mut p)
    }

    fn of(p: &mut SlimProfile) -> Self {
        let take = |s: &mut String| std::mem::take(s).into_boxed_str();
        Self {
            lud06: take(&mut p.lud06),
            lud16: take(&mut p.lud16),
            banner: take(&mut p.banner),
            banner_cached: take(&mut p.banner_cached),
            about: take(&mut p.about),
            website: take(&mut p.website),
            nip05: take(&mut p.nip05),
        }
    }

    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + [&self.lud06, &self.lud16, &self.banner, &self.banner_cached, &self.about, &self.website, &self.nip05].iter().map(|s| s.len()).sum::<usize>()
    }
}

/// The [`ProfileDetail`]s the UI holds: the account's own, and the most recently read of the
/// rest. A miss reads the core's copy, so a profile screen opens whole on its first frame.
pub mod details {
    use super::ProfileDetail;
    use std::cell::RefCell;
    use std::collections::{HashMap, HashSet};
    use std::rc::Rc;

    /// Held beyond the account's own; past `KEEP + SLACK`, the least recent go down to `KEEP`.
    const KEEP: usize = 96;
    const SLACK: usize = 32;

    /// The core's copy of a profile's detail: `Err` while the core is busy, `Ok(None)` for one it
    /// doesn't know.
    pub type Loader = fn(&str) -> Result<Option<ProfileDetail>, ()>;
    /// Asks for a profile the core was too busy to read, to arrive as a profile update.
    pub type Fetch = fn(&str);

    #[derive(Default)]
    struct Held {
        map: HashMap<String, (Rc<ProfileDetail>, u64)>,
        tick: u64,
        me: String,
        /// Detail for every profile when no core sits behind the UI (fixtures).
        all: Option<HashMap<String, Rc<ProfileDetail>>>,
        /// Asked of a busy core, so their update is held when it comes.
        wanted: HashSet<String>,
        loader: Option<(Loader, Fetch)>,
    }

    thread_local! {
        static HELD: RefCell<Held> = RefCell::new(Held::default());
        static EMPTY: Rc<ProfileDetail> = Rc::new(ProfileDetail::default());
    }

    pub fn set_loader(load: Loader, fetch: Fetch) {
        HELD.with_borrow_mut(|h| h.loader = Some((load, fetch)));
    }

    /// A new account's profiles: nothing of the last one's stays. `all` keeps every detail.
    pub fn reset(me: &str, all: bool) {
        HELD.with_borrow_mut(|h| {
            h.map.clear();
            h.wanted.clear();
            h.me = me.to_string();
            h.all = all.then(HashMap::new);
        });
    }

    /// A profile's detail as it arrived; held if it is already, is the account's own or was asked for.
    pub(super) fn offer(npub: &str, detail: ProfileDetail) {
        HELD.with_borrow_mut(|h| {
            let detail = Rc::new(detail);
            if let Some(all) = &mut h.all {
                all.insert(npub.to_string(), detail.clone());
            }
            let wanted = h.wanted.remove(npub);
            if npub == h.me || wanted {
                h.tick += 1;
                let tick = h.tick;
                h.map.insert(npub.to_string(), (detail, tick));
                trim(h);
            } else if let Some(held) = h.map.get_mut(npub) {
                held.0 = detail;
            }
        });
    }

    /// Whether `npub`'s detail is held now.
    pub fn held(npub: &str) -> bool {
        HELD.with_borrow(|h| h.map.contains_key(npub))
    }

    /// `npub`'s detail, read from the core when not held.
    pub fn get(npub: &str) -> Rc<ProfileDetail> {
        let found = HELD.with_borrow_mut(|h| {
            h.tick += 1;
            let tick = h.tick;
            if let Some(held) = h.map.get_mut(npub) {
                held.1 = tick;
                return Ok(Some(held.0.clone()));
            }
            if let Some(all) = &h.all {
                let detail = all.get(npub).cloned();
                if let Some(d) = &detail {
                    h.map.insert(npub.to_string(), (d.clone(), tick));
                    trim(h);
                }
                return Ok(detail);
            }
            let Some((load, fetch)) = h.loader else { return Ok(None) };
            match load(npub) {
                Ok(detail) => {
                    let detail = detail.map(Rc::new);
                    if let Some(d) = &detail {
                        h.map.insert(npub.to_string(), (d.clone(), tick));
                        trim(h);
                    }
                    Ok(detail)
                }
                Err(()) => Err(h.wanted.insert(npub.to_string()).then_some(fetch)),
            }
        });
        match found {
            Ok(Some(detail)) => detail,
            Ok(None) => EMPTY.with(Rc::clone),
            Err(fetch) => {
                if let Some(fetch) = fetch {
                    fetch(npub);
                }
                EMPTY.with(Rc::clone)
            }
        }
    }

    /// Change the account's own detail in place.
    pub fn edit_mine(edit: impl FnOnce(&mut ProfileDetail)) {
        let me = HELD.with_borrow(|h| h.me.clone());
        let mut detail = (*get(&me)).clone();
        edit(&mut detail);
        offer(&me, detail);
    }

    fn trim(h: &mut Held) {
        if h.map.len() <= KEEP + SLACK + 1 {
            return;
        }
        let mut ticks: Vec<u64> = h.map.iter().filter(|(k, _)| **k != h.me).map(|(_, v)| v.1).collect();
        ticks.sort_unstable();
        let cut = ticks[ticks.len() - KEEP];
        let me = std::mem::take(&mut h.me);
        h.map.retain(|k, v| *k == me || v.1 >= cut);
        h.me = me;
    }

    /// (held, bytes) for the census.
    pub fn census() -> (usize, usize) {
        HELD.with_borrow(|h| (h.map.len(), h.map.values().map(|v| v.0.bytes()).sum()))
    }
}

impl UiProfile {
    /// The profile keyed by its npub, its detail offered to [`details`].
    pub fn keyed(mut p: SlimProfile) -> (String, Self) {
        let detail = ProfileDetail::of(&mut p);
        details::offer(&p.id, detail);
        let profile = Self {
            name: p.name.into(),
            display_name: p.display_name.into(),
            nickname: p.nickname.into(),
            avatar: p.avatar.into(),
            avatar_cached: p.avatar_cached.into(),
            last_updated: p.last_updated,
            mine: p.mine,
            bot: p.bot,
            is_blocked: p.is_blocked,
            stream_consent: p.stream_consent,
            status: (p.status != vector_core::profile::Status::default()).then(|| Box::new(p.status)),
        };
        (p.id, profile)
    }
}

static NO_STATUS: std::sync::LazyLock<vector_core::profile::Status> = std::sync::LazyLock::new(Default::default);

impl UiProfile {
    /// One the UI knows nothing of yet.
    pub fn blank(mine: bool) -> Self {
        Self { mine, ..Default::default() }
    }
    pub fn status(&self) -> &vector_core::profile::Status {
        self.status.as_deref().unwrap_or(&NO_STATUS)
    }
    pub fn status_mut(&mut self) -> &mut vector_core::profile::Status {
        self.status.get_or_insert_with(Default::default)
    }
    /// The profile as the core passes it about.
    pub fn to_slim(&self, id: &str) -> SlimProfile {
        let d = details::get(id);
        SlimProfile {
            id: id.to_string(),
            name: self.name.to_string(),
            display_name: self.display_name.to_string(),
            nickname: self.nickname.to_string(),
            lud06: d.lud06.to_string(),
            lud16: d.lud16.to_string(),
            banner: d.banner.to_string(),
            avatar: self.avatar.to_string(),
            about: d.about.to_string(),
            website: d.website.to_string(),
            nip05: d.nip05.to_string(),
            status: self.status().clone(),
            last_updated: self.last_updated,
            mine: self.mine,
            bot: self.bot,
            is_blocked: self.is_blocked,
            avatar_cached: self.avatar_cached.to_string(),
            banner_cached: d.banner_cached.to_string(),
            stream_consent: self.stream_consent,
        }
    }
    /// Heap bytes beyond the struct itself, for the census: urls, names, cached paths, and the
    /// rest (the status box's own size included). Detail is counted by [`details::census`].
    pub fn heap_parts(&self) -> [usize; 5] {
        let st = self.status.as_deref().map_or(0, |s| {
            std::mem::size_of::<vector_core::profile::Status>() + s.title.capacity() + s.purpose.capacity() + s.url.capacity()
        });
        [
            0,
            self.avatar.len(),
            self.name.len() + self.display_name.len() + self.nickname.len(),
            self.avatar_cached.len(),
            st,
        ]
    }
}

#[cfg(test)]
mod ui_profile_tests {
    use super::*;

    #[test]
    fn a_profile_round_trips_and_its_detail_is_held_for_the_ones_read() {
        details::reset("npub1me", true);
        let bare = SlimProfile { id: "npub1a".into(), name: "a".into(), avatar: "https://x/a.png".into(), ..Default::default() };
        let (_, ui) = UiProfile::keyed(bare.clone());
        assert!(ui.status.is_none());
        assert_eq!(ui.to_slim("npub1a"), bare);
        let mut full = bare.clone();
        full.about = "hi".into();
        full.banner_cached = "/b.png".into();
        full.status.title = "away".into();
        let (_, ui) = UiProfile::keyed(full.clone());
        let d = details::get("npub1a");
        assert_eq!((&*d.about, &*d.banner_cached, ui.status().title.as_str()), ("hi", "/b.png", "away"));
        assert_eq!(ui.to_slim("npub1a"), full);
        // A bare profile is under half the core's shape.
        assert!(std::mem::size_of::<UiProfile>() * 2 < std::mem::size_of::<SlimProfile>());
    }

    #[test]
    fn only_the_most_recently_read_details_stay_held() {
        details::reset("npub1me", false);
        let load: details::Loader = |n| Ok(Some(ProfileDetail { about: format!("about {n}").into(), ..Default::default() }));
        details::set_loader(load, |_| {});
        for i in 0..400 {
            assert_eq!(&*details::get(&format!("npub{i}")).about, format!("about npub{i}"));
            details::get("npub0");
        }
        let (held, _) = details::census();
        assert!(held <= 129, "{held} held");
        assert!(details::held("npub0") && details::held("npub399") && !details::held("npub200"));
        // A profile update for one not held is not kept; the account's own always is.
        let p = SlimProfile { id: "npub1x".into(), about: "x".into(), ..Default::default() };
        let _ = UiProfile::keyed(p);
        assert!(!details::held("npub1x"));
        let me = SlimProfile { id: "npub1me".into(), about: "mine".into(), ..Default::default() };
        let _ = UiProfile::keyed(me);
        assert!(details::held("npub1me"));
    }

    #[test]
    fn a_busy_core_is_asked_once_and_its_answer_is_held() {
        details::reset("npub1me", false);
        thread_local!(static ASKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
        details::set_loader(|_| Err(()), |_| ASKED.with(|a| a.set(a.get() + 1)));
        assert!(details::get("npub1b").about.is_empty());
        assert!(details::get("npub1b").about.is_empty());
        assert_eq!(ASKED.with(|a| a.get()), 1);
        let _ = UiProfile::keyed(SlimProfile { id: "npub1b".into(), about: "late".into(), ..Default::default() });
        assert_eq!(&*details::get("npub1b").about, "late");
    }

    #[test]
    fn an_empty_channel_list_knows_why() {
        use super::{Channel, Community, NoChannels};
        let channel = |private, readable, perms: Option<&str>| Channel { channel_id: "a".into(), private, readable, my_permissions: perms.map(str::to_string), ..Default::default() };
        let why = |channels, primary: Option<&str>| {
            let com = Community { channels, primary_channel: primary.map(str::to_string), ..Default::default() };
            assert!(com.no_channels().is_none() || com.landing().is_none());
            com.no_channels()
        };
        let view = (1u64 << 13).to_string();
        assert_eq!(why(vec![], None), Some(NoChannels::NoneMade));
        assert_eq!(why(vec![channel(false, true, Some("0"))], Some("a")), Some(NoChannels::NoAccess));
        assert_eq!(why(vec![channel(true, false, None)], Some("a")), Some(NoChannels::NoAccess));
        assert_eq!(why(vec![channel(true, false, Some(&view))], Some("a")), Some(NoChannels::AwaitingKeys));
        assert_eq!(why(vec![channel(true, true, Some(&view))], None), None);
        assert_eq!(why(vec![channel(false, true, None)], None), None);
    }
}

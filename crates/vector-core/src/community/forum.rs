//! Forum posts and their comments (CORD-03 §2 `view: "forum"`, §3 titled posts).
//!
//! A post is a kind-9 message carrying `["subject", title]` and up to [`MAX_POST_TAGS`] of its
//! Channel's tags as `["t", id]`; its comments are kind-1111 threaded replies whose uppercase `E`
//! names it. A post's title, tags and lock change by kind-3340 post states (a Vector extension),
//! each field judged on its own against the Roster as it stands, newest valid update winning.

use std::collections::HashSet;

use nostr_sdk::prelude::{PublicKey, Tag, UnsignedEvent};

use super::roles::{CommunityRoles, Permissions};
use super::v2::kind;

/// The most UTF-8 bytes a title may carry (CORD-03 §3).
pub const MAX_TITLE_BYTES: usize = 256;

const TAG_SUBJECT: &str = "subject";

/// Whitespace runs folded to one space, trimmed: a title is one line.
fn fold_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clip(s: String) -> Option<String> {
    if s.is_empty() {
        return None;
    }
    let mut end = s.len().min(MAX_TITLE_BYTES);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut s = s;
    s.truncate(end);
    s.truncate(s.trim_end().len());
    Some(s)
}

/// A received title: blank reads as none, over-long is truncated, never dropped.
pub fn read_title(raw: &str) -> Option<String> {
    clip(fold_spaces(raw))
}

/// UTF-8 bytes a draft title will send as.
pub fn title_bytes(draft: &str) -> usize {
    fold_spaces(draft).len()
}

/// The `subject` tag for a new post. Refuses rather than sending a clipped title.
pub fn subject_tag(draft: &str) -> Result<Tag, String> {
    let title = fold_spaces(draft);
    if title.is_empty() {
        return Err("A post needs a title.".into());
    }
    if title.len() > MAX_TITLE_BYTES {
        return Err(format!("Titles are limited to {MAX_TITLE_BYTES} bytes."));
    }
    Ok(Tag::custom(TAG_SUBJECT, [title]))
}

/// A rumor's title: its first `subject` tag.
pub fn title_from_tags<'a, I: IntoIterator<Item = &'a Tag>>(tags: I) -> Option<String> {
    tags.into_iter().find_map(|t| {
        let s = t.as_slice();
        (s.len() >= 2 && s[0] == TAG_SUBJECT).then(|| read_title(&s[1])).flatten()
    })
}

fn is_rumor_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The post a threaded reply belongs to: a kind 1111's uppercase `E` (NIP-22).
pub fn thread_of(rumor: &UnsignedEvent) -> Option<String> {
    if rumor.kind.as_u16() != kind::COMMENT {
        return None;
    }
    rumor.tags.iter().find_map(|t| {
        let s = t.as_slice();
        (s.len() >= 2 && s[0] == "E" && is_rumor_id(&s[1])).then(|| s[1].clone())
    })
}

/// A comment never outlives its post: the sooner of its own expiry and the post's.
pub fn comment_expiry(own: Option<u64>, post: Option<u64>) -> Option<u64> {
    match (own, post) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// The most of its Channel's tags a post carries.
pub const MAX_POST_TAGS: usize = 5;
/// The most tags a Forum Channel defines.
pub const MAX_FORUM_TAGS: usize = 20;
/// The most UTF-8 bytes a tag's name may carry.
pub const MAX_TAG_NAME_BYTES: usize = 32;
const MAX_TAG_EMOJI_BYTES: usize = 64;
/// The longest auto-lock read: a year of quiet.
pub const MAX_AUTOLOCK_SECS: u64 = 366 * 86_400;

const TAG_TOPIC: &str = "t";

/// A tag id: 8 lowercase hex.
pub fn is_tag_id(s: &str) -> bool {
    s.len() == 8 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Well-formed tag ids, first of each kept, at most [`MAX_POST_TAGS`].
fn clean_ids<'a, I: IntoIterator<Item = &'a str>>(ids: I) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in ids {
        if is_tag_id(id) && !out.iter().any(|o| o == id) {
            out.push(id.to_string());
            if out.len() == MAX_POST_TAGS {
                break;
            }
        }
    }
    out
}

/// A post's tags as its rumor carries them.
pub fn post_tags_from_tags<'a, I: IntoIterator<Item = &'a Tag>>(tags: I) -> Vec<String> {
    let slices: Vec<&[String]> = tags.into_iter().map(|t| t.as_slice()).collect();
    clean_ids(slices.iter().filter(|s| s.len() >= 2 && s[0] == TAG_TOPIC).map(|s| s[1].as_str()))
}

/// The `t` tags a new post carries. Refuses a malformed id or more than [`MAX_POST_TAGS`].
pub fn topic_tags(ids: &[String]) -> Result<Vec<Tag>, String> {
    if ids.len() > MAX_POST_TAGS {
        return Err(format!("A post takes at most {MAX_POST_TAGS} tags."));
    }
    let clean = clean_ids(ids.iter().map(String::as_str));
    if clean.len() != ids.len() {
        return Err("That tag isn't one this forum has.".into());
    }
    Ok(clean.into_iter().map(|id| Tag::custom(TAG_TOPIC, [id])).collect())
}

/// What one post state changes; an absent field leaves it as it was.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostStateChange {
    pub title: Option<String>,
    pub tags: Option<Vec<String>>,
    pub locked: Option<bool>,
}

impl PostStateChange {
    /// A received state's content: a JSON object, each field of the wrong shape dropped. `None`
    /// when nothing in it is usable.
    pub fn parse(content: &str) -> Option<PostStateChange> {
        let v: serde_json::Value = serde_json::from_str(content).ok()?;
        let o = v.as_object()?;
        let change = PostStateChange {
            title: o.get("title").and_then(|t| t.as_str()).and_then(read_title),
            tags: o.get("tags").and_then(|t| t.as_array()).map(|a| clean_ids(a.iter().filter_map(|v| v.as_str()))),
            locked: o.get("locked").and_then(|l| l.as_bool()),
        };
        (!change.is_empty()).then_some(change)
    }

    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.tags.is_none() && self.locked.is_none()
    }

    pub fn to_content(&self) -> String {
        let mut o = serde_json::Map::new();
        if let Some(t) = &self.title {
            o.insert("title".into(), t.clone().into());
        }
        if let Some(tags) = &self.tags {
            o.insert("tags".into(), tags.clone().into());
        }
        if let Some(l) = self.locked {
            o.insert("locked".into(), l.into());
        }
        serde_json::Value::Object(o).to_string()
    }
}

/// One tag a Forum Channel offers its posts.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ForumTag {
    /// 8 lowercase hex, stable across renames.
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    /// Only those who manage threads apply it.
    #[serde(default)]
    pub moderated: bool,
}

/// How a Forum's feed is ordered by default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ForumSort {
    /// Newest activity first.
    #[default]
    Active,
    /// Newest post first.
    Newest,
}

impl ForumSort {
    pub fn as_str(self) -> &'static str {
        match self {
            ForumSort::Active => "active",
            ForumSort::Newest => "newest",
        }
    }
}

/// How a Forum's feed is laid out by default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ForumLayout {
    #[default]
    List,
    /// Cards led by each post's first picture.
    Gallery,
}

/// A Forum Channel's settings, as its metadata carries them.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct ForumSettings {
    pub tags: Vec<ForumTag>,
    /// A new post must carry at least one tag, when the Forum has any.
    pub require_tag: bool,
    pub sort: ForumSort,
    pub layout: ForumLayout,
    /// A post quiet this long locks; 0 never.
    pub autolock_secs: u64,
}

pub const FIELD_TAGS: &str = "forum_tags";
pub const FIELD_REQUIRE_TAG: &str = "forum_require_tag";
pub const FIELD_SORT: &str = "forum_sort";
pub const FIELD_AUTOLOCK: &str = "forum_autolock_secs";
pub const FIELD_LAYOUT: &str = "forum_layout";

fn read_tag(v: &serde_json::Value) -> Option<ForumTag> {
    let o = v.as_object()?;
    let id = o.get("id")?.as_str().filter(|id| is_tag_id(id))?;
    let name = o.get("name")?.as_str().filter(|n| !n.trim().is_empty() && n.len() <= MAX_TAG_NAME_BYTES)?;
    let emoji = match o.get("emoji") {
        None | Some(serde_json::Value::Null) => None,
        Some(e) => Some(e.as_str().filter(|e| !e.is_empty() && e.len() <= MAX_TAG_EMOJI_BYTES)?.to_string()),
    };
    let moderated = match o.get("moderated") {
        None => false,
        Some(m) => m.as_bool()?,
    };
    Some(ForumTag { id: id.to_string(), name: name.to_string(), emoji, moderated })
}

impl ForumSettings {
    /// What a Channel's metadata says; malformed tags are dropped, the rest read as unset.
    pub fn read(extra: &serde_json::Map<String, serde_json::Value>) -> ForumSettings {
        let mut tags: Vec<ForumTag> = Vec::new();
        for t in extra.get(FIELD_TAGS).and_then(|v| v.as_array()).into_iter().flatten().filter_map(read_tag) {
            if tags.len() < MAX_FORUM_TAGS && !tags.iter().any(|h| h.id == t.id) {
                tags.push(t);
            }
        }
        let sort = match extra.get(FIELD_SORT).and_then(|v| v.as_str()) {
            Some("newest") => ForumSort::Newest,
            _ => ForumSort::Active,
        };
        ForumSettings {
            tags,
            require_tag: extra.get(FIELD_REQUIRE_TAG).and_then(|v| v.as_bool()).unwrap_or(false),
            sort,
            layout: match extra.get(FIELD_LAYOUT).and_then(|v| v.as_str()) {
                Some("gallery") => ForumLayout::Gallery,
                _ => ForumLayout::List,
            },
            autolock_secs: extra.get(FIELD_AUTOLOCK).and_then(|v| v.as_u64()).filter(|s| *s <= MAX_AUTOLOCK_SECS).unwrap_or(0),
        }
    }

    /// Write these settings into a Channel's metadata, each default left unwritten. Refuses what
    /// a reader would drop.
    pub fn write(&self, extra: &mut serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
        if self.tags.len() > MAX_FORUM_TAGS {
            return Err(format!("A forum has at most {MAX_FORUM_TAGS} tags."));
        }
        let mut seen = HashSet::new();
        for t in &self.tags {
            let json = serde_json::to_value(t).map_err(|e| e.to_string())?;
            if read_tag(&json).as_ref() != Some(t) || !seen.insert(t.id.as_str()) {
                return Err(format!("A tag needs a name of 1 to {MAX_TAG_NAME_BYTES} bytes."));
            }
        }
        if self.autolock_secs > MAX_AUTOLOCK_SECS {
            return Err("Posts lock after a year of quiet at the latest.".into());
        }
        let mut set = |k: &str, v: Option<serde_json::Value>| match v {
            Some(v) => extra.insert(k.into(), v),
            None => extra.remove(k),
        };
        set(FIELD_TAGS, (!self.tags.is_empty()).then(|| serde_json::to_value(&self.tags).unwrap_or_default()));
        set(FIELD_REQUIRE_TAG, self.require_tag.then_some(true.into()));
        set(FIELD_SORT, (self.sort != ForumSort::Active).then(|| self.sort.as_str().into()));
        set(FIELD_LAYOUT, (self.layout == ForumLayout::Gallery).then(|| "gallery".into()));
        set(FIELD_AUTOLOCK, (self.autolock_secs > 0).then(|| self.autolock_secs.into()));
        Ok(())
    }

    pub fn tag(&self, id: &str) -> Option<&ForumTag> {
        self.tags.iter().find(|t| t.id == id)
    }
}

/// Whether `member_hex` manages a Forum's posts in `channel_hex`: the owner, an admin (Manage
/// Channels), or a holder of Manage Threads there.
pub fn manages_threads(roster: &impl crate::community::roles::RosterRead, owner_hex: Option<&str>, member_hex: &str, channel_hex: &str, private: bool) -> bool {
    owner_hex == Some(member_hex)
        || roster.is_authorized(member_hex, owner_hex, Permissions::MANAGE_CHANNELS)
        || roster.channel_permissions(owner_hex, member_hex, channel_hex, private).contains(Permissions::MANAGE_THREADS)
}

/// Whether `member_hex` may comment in `channel_hex`: Send Messages in Threads there, or managing
/// its posts. A legacy Roster lets every member.
pub fn may_comment(roster: &CommunityRoles, owner_hex: Option<&str>, member_hex: &str, channel_hex: &str, private: bool) -> bool {
    roster.everyone.is_none()
        || roster.channel_permissions(owner_hex, member_hex, channel_hex, private).contains(Permissions::SEND_IN_THREADS)
        || manages_threads(roster, owner_hex, member_hex, channel_hex, private)
}

/// Everything a Forum's posts are judged by on this device: the Roster as it stands, its owner,
/// and the Channel's settings. Outside a Community it judges nobody a manager.
#[derive(Debug, Clone, Default)]
pub struct ForumContext {
    pub roster: CommunityRoles,
    pub owner_hex: Option<String>,
    pub channel_hex: String,
    pub private: bool,
    pub settings: ForumSettings,
    /// The Channel was found, so its tags are the only ones a post may carry.
    pub known: bool,
}

fn hex_of(npub: &str) -> Option<String> {
    PublicKey::parse(npub).ok().map(|p| p.to_hex())
}

impl ForumContext {
    /// The context of a Channel held on this device, by its chat id.
    pub fn of_chat(chat_identifier: &str) -> ForumContext {
        let channel_hex = chat_identifier.to_ascii_lowercase();
        let Some(cid) = crate::db::community::community_id_for_channel(chat_identifier).ok().flatten() else {
            return ForumContext { channel_hex, ..Default::default() };
        };
        let community = super::id32_from_hex(&cid).and_then(|id| crate::db::community::load_community_v2(&super::CommunityId(id)).ok().flatten());
        let channel = community.as_ref().zip(super::id32_from_hex(&channel_hex)).and_then(|(c, ch)| c.channel(&super::ChannelId(ch)).cloned());
        ForumContext {
            roster: crate::db::community::get_community_roles(&cid).unwrap_or_default(),
            owner_hex: community.as_ref().and_then(|c| c.owner().ok()).map(|o| o.to_hex()),
            private: channel.as_ref().is_some_and(|c| c.private),
            settings: channel.as_ref().map(|c| c.forum_settings()).unwrap_or_default(),
            known: channel.is_some(),
            channel_hex,
        }
    }

    pub fn manages_hex(&self, member_hex: &str) -> bool {
        (self.known || self.owner_hex.is_some()) && manages_threads(&self.roster, self.owner_hex.as_deref(), member_hex, &self.channel_hex, self.private)
    }

    /// [`Self::manages_hex`] by npub.
    pub fn manages(&self, npub: &str) -> bool {
        hex_of(npub).is_some_and(|h| self.manages_hex(&h))
    }

    pub fn may_comment(&self, npub: &str) -> bool {
        if !self.known {
            return true;
        }
        hex_of(npub).is_some_and(|h| may_comment(&self.roster, self.owner_hex.as_deref(), &h, &self.channel_hex, self.private))
    }

    /// `ids` as `npub` may apply them: the Channel's own tags only, and a moderated one only from
    /// a manager. `keep` holds the moderated tags already on the post, which a member can't take off.
    fn applicable(&self, npub: Option<&str>, ids: &[String], keep: &[String]) -> Vec<String> {
        let manages = npub.is_some_and(|n| self.manages(n));
        let moderated = |id: &str| self.settings.tag(id).is_some_and(|t| t.moderated);
        let mut out: Vec<String> = ids
            .iter()
            .filter(|id| !self.known || self.settings.tag(id).is_some())
            .filter(|id| manages || !moderated(id))
            .cloned()
            .collect();
        if !manages {
            let mut kept: Vec<String> = keep.iter().filter(|id| moderated(id) && !out.contains(id)).cloned().collect();
            kept.append(&mut out);
            out = kept;
        }
        out.truncate(MAX_POST_TAGS);
        out
    }
}

/// One stored post state, its title opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateRow {
    pub id: String,
    pub npub: String,
    /// Unix ms.
    pub at: u64,
    pub change: PostStateChange,
}

/// One comment as a post is judged with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentFact {
    pub id: String,
    pub npub: Option<String>,
    /// Unix ms.
    pub at: u64,
    /// A restricted Channel's writer address carried it: its writer key vouched for it.
    pub writer: bool,
}

/// A post as its readers see it, every post state folded in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostView {
    pub title: String,
    pub tags: Vec<String>,
    pub locked: bool,
    /// Who locked it; `None` when it locked by going quiet.
    pub locked_by: Option<String>,
    /// Unix ms it locked from.
    pub locked_at: Option<u64>,
    /// Locked by the Forum's auto-lock rather than by a manager.
    pub auto_locked: bool,
    /// Its title or tags changed since it was posted.
    pub edited: bool,
    /// The comments its readers don't see: dated after a lock, or by someone who can't comment.
    pub hidden: HashSet<String>,
    /// Unix ms of its newest accepted activity: the post, a comment, a reopening.
    pub last_at: u64,
}

/// The post as it was sent.
#[derive(Debug, Clone, Default)]
pub struct PostFacts {
    pub npub: Option<String>,
    /// Unix ms.
    pub at: u64,
    pub title: String,
    pub tags: Vec<String>,
    /// Its title is a poll's question, which stays as voted on.
    pub poll: bool,
}

/// Fold `post`'s states and comments into what readers see at `now_ms`. Per field the newest
/// valid state wins (ties to the lower rumor id): title and tags from the post's author or a
/// manager, the lock from a manager only. A comment dated after the post locked is hidden unless
/// its author manages threads.
pub fn fold_post(ctx: &ForumContext, post: &PostFacts, states: &[StateRow], comments: &[CommentFact], now_ms: u64) -> PostView {
    let author = post.npub.as_deref();
    let mut view = PostView { title: post.title.clone(), tags: ctx.applicable(author, &post.tags, &[]), last_at: post.at, ..Default::default() };
    let mut states: Vec<&StateRow> = states.iter().collect();
    states.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| b.id.cmp(&a.id)));
    let mut locks: Vec<(u64, bool, &str)> = Vec::new();
    for s in &states {
        let manages = ctx.manages(&s.npub);
        let authored = author == Some(s.npub.as_str());
        if authored || manages {
            if let Some(t) = s.change.title.as_ref().filter(|_| !post.poll) {
                view.edited |= *t != view.title;
                view.title = t.clone();
            }
            if let Some(tags) = &s.change.tags {
                let next = ctx.applicable(Some(&s.npub), tags, &view.tags);
                view.edited |= next != view.tags;
                view.tags = next;
            }
        }
        if let (Some(l), true) = (s.change.locked, manages) {
            locks.push((s.at, l, s.npub.as_str()));
        }
    }
    let window = ctx.settings.autolock_secs.saturating_mul(1000);
    let mut comments: Vec<&CommentFact> = comments.iter().collect();
    comments.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
    let (mut held, mut by): (Option<u64>, Option<&str>) = (None, None);
    let mut locks = locks.into_iter().peekable();
    let auto_from = |last: u64| (window > 0).then(|| last.saturating_add(window));
    for c in comments {
        // A lock dated at or before the comment applies to it.
        while let Some((at, l, n)) = locks.next_if(|(at, ..)| *at < c.at) {
            match (l, held) {
                (true, None) => (held, by) = (Some(at), Some(n)),
                (true, Some(_)) => by = Some(n),
                (false, _) => {
                    (held, by) = (None, None);
                    view.last_at = view.last_at.max(at);
                }
            }
        }
        let lock = held.or_else(|| auto_from(view.last_at).filter(|a| c.at > *a));
        let npub = c.npub.as_deref().unwrap_or_default();
        let manages = ctx.manages(npub);
        let barred = !c.writer && !ctx.may_comment(npub);
        if (lock.is_some_and(|l| c.at > l) || barred) && !manages {
            view.hidden.insert(c.id.clone());
        } else {
            view.last_at = view.last_at.max(c.at);
        }
    }
    for (at, l, n) in locks {
        match (l, held) {
            (true, None) => (held, by) = (Some(at), Some(n)),
            (true, Some(_)) => by = Some(n),
            (false, _) => {
                (held, by) = (None, None);
                view.last_at = view.last_at.max(at);
            }
        }
    }
    match (held, auto_from(view.last_at).filter(|a| now_ms > *a)) {
        (Some(at), _) => {
            view.locked = true;
            view.locked_at = Some(at);
            view.locked_by = by.map(str::to_string);
        }
        (None, Some(at)) => {
            view.locked = true;
            view.locked_at = Some(at);
            view.auto_locked = true;
        }
        (None, None) => {}
    }
    view
}

// ── Per-post reads ───────────────────────────────────────────────────────────

/// Whether activity at `at_ms` on `post_id` was read on some device: by the post's own marker,
/// or by reading the Channel past it.
pub fn post_read(channel_id: &str, post_id: &str, at_ms: u64) -> bool {
    let secs = at_ms / 1000;
    let own = crate::read_sync::post_mark(post_id);
    own.unread().is_none() && (secs <= own.read as u64 || crate::read_sync::is_read(channel_id, secs))
}

/// Whether a text Channel thread's reply at `at_ms` was read. Only its own marker counts: reading
/// the Channel never shows its threads' replies.
pub fn thread_read(post_id: &str, at_ms: u64) -> bool {
    let own = crate::read_sync::post_mark(post_id);
    own.unread().is_none() && at_ms / 1000 <= own.read as u64
}

/// The second a text Channel thread is read through: 0 when never opened.
pub fn thread_read_through(post_id: &str) -> u64 {
    let own = crate::read_sync::post_mark(post_id);
    own.unread().map_or(own.read as u64, |from| (from as u64).saturating_sub(1))
}

/// The second `post_id` is read through, on this device or another: 0 when never read.
pub fn post_read_through(channel_id: &str, post_id: &str) -> u64 {
    let own = crate::read_sync::post_mark(post_id);
    if let Some(from) = own.unread() {
        return (from as u64).saturating_sub(1);
    }
    let channel = crate::read_sync::mark(channel_id);
    let channel = if channel.unread().is_none() { channel.read } else { 0 };
    own.read.max(channel) as u64
}

/// The user read `post_id` up to the activity at `at_ms`; the marker follows them to their other
/// devices.
pub fn mark_post_read(post_id: &str, at_ms: u64) {
    crate::read_sync::local_post_read(post_id, at_ms / 1000);
}

/// Whether someone else posted or commented on `post_id` since this account last read it.
pub fn post_unread(chat_identifier: &str, post_id: &str) -> bool {
    crate::db::threads::forum_post(chat_identifier, post_id).ok().flatten().is_some_and(|p| p.unread)
}

// ── Notifications ────────────────────────────────────────────────────────────

/// How a Forum comment rings this account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentNotice {
    /// Never: its own, one its readers don't see, or on a post this account muted.
    Silent,
    /// As a mention: on a post this account wrote or follows, or answering its comment.
    Ping,
    /// By the Channel's own level.
    Normal,
}

/// How the comment `msg` in `chat_identifier` rings this account; `None` when it isn't a comment.
pub fn comment_notice(chat_identifier: &str, msg: &crate::types::Message) -> Option<CommentNotice> {
    let root = msg.thread.as_deref()?;
    if msg.mine || crate::db::threads::comment_hidden(chat_identifier, msg) {
        return Some(CommentNotice::Silent);
    }
    let follow = post_follow(root);
    if follow == Some(false) {
        return Some(CommentNotice::Silent);
    }
    let me = crate::state::my_public_key().and_then(|p| nostr_sdk::prelude::ToBech32::to_bech32(&p).ok());
    let my_post = crate::db::threads::thread_author(root).is_some_and(|(author, _)| author.is_some() && author == me)
        || crate::db::events::is_own_event(root);
    // A Channel thread rings whoever replied in it; a Forum post's readers follow it to ask.
    let joined = crate::db::threads::thread_author(root).is_none() && crate::db::threads::replied_in(root);
    let answers_me = !msg.replied_to.is_empty() && crate::db::events::is_own_event(&msg.replied_to);
    Some(if my_post || joined || answers_me || follow == Some(true) { CommentNotice::Ping } else { CommentNotice::Normal })
}

// ── Per-post follow ──────────────────────────────────────────────────────────

const FOLLOW_KEY: &str = "forum_follow:";

/// Whether this account follows a post: `Some(true)` asked to, `Some(false)` muted it, `None`
/// as its default (its author follows).
pub fn post_follow(post_id: &str) -> Option<bool> {
    match crate::db::settings::get_sql_setting(format!("{FOLLOW_KEY}{post_id}")).ok().flatten().as_deref() {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}

/// Every post this account said something about, by [`set_post_follow`].
pub fn post_follows() -> Vec<(String, bool)> {
    crate::db::settings::settings_under(FOLLOW_KEY).into_iter().map(|(post, v)| (post, v == "1")).collect()
}

/// Follow (`Some(true)`), mute (`Some(false)`) or go back to the default for a post.
pub fn set_post_follow(post_id: &str, follow: Option<bool>) -> Result<(), String> {
    if !is_rumor_id(post_id) {
        return Err("no such post".into());
    }
    let key = format!("{FOLLOW_KEY}{post_id}");
    match follow {
        Some(f) => crate::db::settings::set_sql_setting(key, if f { "1" } else { "0" }.to_string())?,
        None => crate::db::settings::remove_setting(&key)?,
    }
    crate::community::bells::changed_around(post_id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::{Keys, Kind, Timestamp};

    #[test]
    fn a_title_folds_spaces_and_clips_on_a_char_boundary() {
        assert_eq!(read_title("  Hello \n  world ").as_deref(), Some("Hello world"));
        assert_eq!(read_title(" \t "), None);
        let long = read_title(&"é".repeat(200)).unwrap();
        assert_eq!(long.len(), 256);
        let tags = [Tag::custom("subject", ["first"]), Tag::custom("subject", ["second"])];
        assert_eq!(title_from_tags(tags.iter()).as_deref(), Some("first"));
    }

    #[test]
    fn a_new_post_refuses_a_blank_or_over_long_title() {
        assert!(subject_tag("  ").is_err());
        assert!(subject_tag(&"a".repeat(257)).is_err());
        assert_eq!(subject_tag(&"a".repeat(256)).unwrap().as_slice()[1].len(), 256);
        assert_eq!(subject_tag(" Two  words ").unwrap().as_slice(), ["subject", "Two words"]);
        assert_eq!(title_bytes(" é  é "), 5);
    }

    #[test]
    fn only_a_threaded_reply_names_a_thread() {
        let root = "ab".repeat(32);
        let author = Keys::generate().public_key();
        let tags = vec![Tag::custom("E", [root.clone(), String::new()]), Tag::custom("e", ["cd".repeat(32)])];
        let comment = UnsignedEvent::new(author, Timestamp::from(1), Kind::from(kind::COMMENT), tags.clone(), "hi");
        assert_eq!(thread_of(&comment), Some(root));
        let message = UnsignedEvent::new(author, Timestamp::from(1), Kind::from(kind::MESSAGE), tags, "hi");
        assert_eq!(thread_of(&message), None);
    }

    #[test]
    fn a_comment_expires_with_its_post_at_the_latest() {
        assert_eq!(comment_expiry(Some(10), Some(5)), Some(5));
        assert_eq!(comment_expiry(Some(3), Some(5)), Some(3));
        assert_eq!(comment_expiry(None, Some(5)), Some(5));
        assert_eq!(comment_expiry(Some(7), None), Some(7));
        assert_eq!(comment_expiry(None, None), None);
    }

    use crate::community::roles::{MemberGrant, Overwrite, OverwriteTarget, Role, RoleScope};
    use nostr_sdk::prelude::ToBech32;

    const CH: &str = "c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0";

    fn npub(k: &Keys) -> String {
        k.public_key().to_bech32().unwrap()
    }

    fn mod_role(id: &str, bits: u64) -> Role {
        Role { role_id: id.into(), name: id.into(), position: 1, permissions: Permissions(bits), scope: RoleScope::Server, color: 0, rank: None, display: false, mentionable: false, extra: Default::default() }
    }

    /// A Forum where `@everyone` holds `everyone` and `moderator` holds Manage Threads by an
    /// overwrite on the Channel alone.
    fn forum_ctx(owner: &Keys, moderator: &Keys, everyone: u64, settings: ForumSettings) -> ForumContext {
        let roster = CommunityRoles {
            roles: vec![mod_role("01", Permissions::VIEW_CHANNEL)],
            grants: vec![MemberGrant { member: moderator.public_key().to_hex(), role_ids: vec!["01".into()] }],
            everyone: Some(Permissions(everyone)),
            overwrites: vec![Overwrite { scope: CH.into(), target: OverwriteTarget::Role("01".into()), allow: Permissions(Permissions::MANAGE_THREADS), deny: Permissions(0) }],
            ..Default::default()
        };
        ForumContext { roster, owner_hex: Some(owner.public_key().to_hex()), channel_hex: CH.into(), private: false, settings, known: true }
    }

    const EVERYONE: u64 = Permissions::VIEW_CHANNEL | Permissions::SEND_MESSAGES | Permissions::SEND_IN_THREADS;

    fn state(id: &str, by: &Keys, at: u64, change: PostStateChange) -> StateRow {
        StateRow { id: id.into(), npub: npub(by), at, change }
    }

    fn comment(id: &str, by: &Keys, at: u64) -> CommentFact {
        CommentFact { id: id.into(), npub: Some(npub(by)), at, writer: false }
    }

    fn tag(id: &str, moderated: bool) -> ForumTag {
        ForumTag { id: id.into(), name: format!("tag {id}"), emoji: None, moderated }
    }

    #[test]
    fn a_post_state_reads_what_it_can_and_round_trips() {
        let c = PostStateChange::parse(r#"{"title":"  New   title ","tags":["0000000a","BAD","0000000a","0000000b"],"locked":true,"x":1}"#).unwrap();
        assert_eq!(c, PostStateChange { title: Some("New title".into()), tags: Some(vec!["0000000a".into(), "0000000b".into()]), locked: Some(true) });
        assert_eq!(PostStateChange::parse(&c.to_content()), Some(c));
        assert_eq!(PostStateChange::parse(r#"{"title":5,"locked":"yes"}"#), None, "nothing usable");
        assert_eq!(PostStateChange::parse("[]"), None);
        assert_eq!(PostStateChange::parse(r#"{"locked":false}"#).unwrap().locked, Some(false));
    }

    #[test]
    fn forum_settings_drop_what_is_malformed_and_write_only_what_is_set() {
        let mut extra = serde_json::Map::new();
        extra.insert(FIELD_TAGS.into(), serde_json::json!([
            {"id": "0000000a", "name": "Bug", "emoji": "🐛", "moderated": true},
            {"id": "0000000A", "name": "Upper"},
            {"id": "0000000b", "name": ""},
            {"id": "0000000c", "name": "x".repeat(33)},
            {"id": "0000000a", "name": "Again"},
            {"id": "0000000d", "name": "Idea", "moderated": "no"},
            {"id": "0000000e", "name": "Help"}
        ]));
        extra.insert(FIELD_SORT.into(), "newest".into());
        extra.insert(FIELD_REQUIRE_TAG.into(), true.into());
        extra.insert(FIELD_AUTOLOCK.into(), 86_400.into());
        extra.insert(FIELD_LAYOUT.into(), "gallery".into());
        let s = ForumSettings::read(&extra);
        let help = ForumTag { name: "Help".into(), ..tag("0000000e", false) };
        assert_eq!(s.tags, vec![ForumTag { id: "0000000a".into(), name: "Bug".into(), emoji: Some("🐛".into()), moderated: true }, help]);
        assert_eq!((s.sort, s.layout, s.require_tag, s.autolock_secs), (ForumSort::Newest, ForumLayout::Gallery, true, 86_400));

        let many: Vec<serde_json::Value> = (0..25).map(|i| serde_json::json!({"id": format!("{i:08x}"), "name": "t"})).collect();
        let capped = ForumSettings::read(&[(FIELD_TAGS.to_string(), serde_json::Value::Array(many))].into_iter().collect());
        assert_eq!(capped.tags.len(), MAX_FORUM_TAGS);

        let mut out = serde_json::Map::new();
        out.insert("view".into(), "forum".into());
        s.write(&mut out).unwrap();
        assert_eq!(ForumSettings::read(&out), s);
        ForumSettings::default().write(&mut out).unwrap();
        assert_eq!(out.keys().collect::<Vec<_>>(), ["view"], "defaults leave nothing behind");
        assert!(ForumSettings { tags: vec![tag("0000000a", false), tag("0000000a", true)], ..Default::default() }.write(&mut out).is_err(), "a repeated id");
        assert!(ForumSettings { tags: vec![ForumTag { name: String::new(), ..tag("0000000a", false) }], ..Default::default() }.write(&mut out).is_err());
        assert!(ForumSettings { autolock_secs: MAX_AUTOLOCK_SECS + 1, ..Default::default() }.write(&mut out).is_err());
    }

    #[test]
    fn a_post_tag_list_is_well_formed_and_short() {
        assert_eq!(topic_tags(&["0000000a".into()]).unwrap()[0].as_slice(), ["t", "0000000a"]);
        assert!(topic_tags(&["zz".into()]).is_err());
        assert!(topic_tags(&(0..6).map(|i| format!("{i:08x}")).collect::<Vec<_>>()).is_err());
        let tags = [Tag::custom("t", ["0000000a"]), Tag::custom("t", ["nope"]), Tag::custom("t", ["0000000a"])];
        assert_eq!(post_tags_from_tags(tags.iter()), ["0000000a"]);
    }

    #[test]
    fn each_field_takes_the_newest_change_its_author_may_make() {
        let (owner, moderator, author, stranger) = (Keys::generate(), Keys::generate(), Keys::generate(), Keys::generate());
        let ctx = forum_ctx(&owner, &moderator, EVERYONE, ForumSettings { tags: vec![tag("0000000a", false), tag("0000000b", false)], ..Default::default() });
        let post = PostFacts { npub: Some(npub(&author)), at: 1_000, title: "First".into(), tags: vec!["0000000a".into()], poll: false };
        let title = |t: &str| PostStateChange { title: Some(t.into()), ..Default::default() };
        let lock = |l: bool| PostStateChange { locked: Some(l), ..Default::default() };

        let v = fold_post(&ctx, &post, &[state("s1", &stranger, 2_000, title("Hijack"))], &[], 3_000);
        assert_eq!((v.title.as_str(), v.edited), ("First", false), "a stranger retitles nothing");
        let v = fold_post(&ctx, &post, &[state("s1", &author, 2_000, title("Mine")), state("s2", &moderator, 1_500, title("Older"))], &[], 3_000);
        assert_eq!((v.title.as_str(), v.edited), ("Mine", true), "the newest valid one wins");
        let v = fold_post(&ctx, &post, &[state("bb", &author, 2_000, title("Higher id")), state("aa", &moderator, 2_000, title("Lower id"))], &[], 3_000);
        assert_eq!(v.title, "Lower id", "a tie goes to the lower rumor id");
        let v = fold_post(&ctx, &post, &[state("s1", &author, 2_000, lock(true))], &[], 3_000);
        assert!(!v.locked, "its author doesn't lock it");
        let v = fold_post(&ctx, &post, &[state("s1", &moderator, 2_000, lock(true))], &[], 3_000);
        assert_eq!((v.locked, v.locked_by.clone(), v.locked_at), (true, Some(npub(&moderator)), Some(2_000)));
        let v = fold_post(&ctx, &post, &[state("s1", &moderator, 2_000, lock(true)), state("s2", &owner, 2_500, lock(false))], &[], 3_000);
        assert!(!v.locked, "the owner reopens it");
        let retag = PostStateChange { tags: Some(vec!["0000000b".into(), "0000000f".into()]), ..Default::default() };
        let v = fold_post(&ctx, &post, &[state("s1", &author, 2_000, retag)], &[], 3_000);
        assert_eq!(v.tags, ["0000000b"], "a tag the forum doesn't offer is dropped");
    }

    #[test]
    fn a_lock_hides_later_comments_but_a_managers() {
        let (owner, moderator, author, member) = (Keys::generate(), Keys::generate(), Keys::generate(), Keys::generate());
        let ctx = forum_ctx(&owner, &moderator, EVERYONE, ForumSettings::default());
        let post = PostFacts { npub: Some(npub(&author)), at: 1_000, title: "Q".into(), tags: vec![], poll: false };
        let lock = |l: bool| PostStateChange { locked: Some(l), ..Default::default() };
        let states = [state("l1", &moderator, 5_000, lock(true)), state("l2", &moderator, 9_000, lock(false))];
        let comments = [comment("before", &member, 4_000), comment("during", &member, 6_000), comment("staff", &moderator, 7_000), comment("after", &member, 10_000)];
        let v = fold_post(&ctx, &post, &states, &comments, 20_000);
        assert_eq!(v.hidden, ["during".to_string()].into_iter().collect(), "only what was said while it was locked");
        assert!(!v.locked);
        assert_eq!(v.last_at, 10_000);
        let v = fold_post(&ctx, &post, &states[..1], &comments, 20_000);
        assert_eq!(v.hidden, ["during", "after"].map(String::from).into_iter().collect());
        assert_eq!(v.last_at, 7_000, "a manager's comment still counts");
    }

    #[test]
    fn a_quiet_post_locks_itself_until_a_manager_reopens_it() {
        let (owner, moderator, author, member) = (Keys::generate(), Keys::generate(), Keys::generate(), Keys::generate());
        let ctx = forum_ctx(&owner, &moderator, EVERYONE, ForumSettings { autolock_secs: 10, ..Default::default() });
        let post = PostFacts { npub: Some(npub(&author)), at: 1_000, title: "Q".into(), tags: vec![], poll: false };
        let comments = [comment("a", &member, 5_000), comment("b", &member, 14_000), comment("late", &member, 30_000)];
        let v = fold_post(&ctx, &post, &[], &comments, 40_000);
        assert_eq!(v.hidden, ["late".to_string()].into_iter().collect(), "quiet from 14s, locked from 24s");
        assert_eq!((v.locked, v.auto_locked, v.locked_at, v.locked_by.clone()), (true, true, Some(24_000), None));
        assert!(!fold_post(&ctx, &post, &[], &comments[..2], 20_000).locked, "not quiet long enough yet");
        let reopen = state("r", &moderator, 29_000, PostStateChange { locked: Some(false), ..Default::default() });
        let v = fold_post(&ctx, &post, &[reopen], &comments, 35_000);
        assert!(v.hidden.is_empty() && !v.locked, "a reopening counts as activity");
    }

    #[test]
    fn a_member_neither_applies_nor_removes_a_moderated_tag() {
        let (owner, moderator, author) = (Keys::generate(), Keys::generate(), Keys::generate());
        let ctx = forum_ctx(&owner, &moderator, EVERYONE, ForumSettings { tags: vec![tag("0000000a", true), tag("0000000b", false)], ..Default::default() });
        let post = PostFacts { npub: Some(npub(&author)), at: 1_000, title: "Q".into(), tags: vec!["0000000a".into(), "0000000b".into()], poll: false };
        assert_eq!(fold_post(&ctx, &post, &[], &[], 2_000).tags, ["0000000b"], "its author couldn't apply it");
        let retag = |by: &Keys, at: u64, tags: &[&str]| state(&format!("s{at}"), by, at, PostStateChange { tags: Some(tags.iter().map(|t| t.to_string()).collect()), ..Default::default() });
        let v = fold_post(&ctx, &post, &[retag(&moderator, 2_000, &["0000000a"]), retag(&author, 3_000, &["0000000b"])], &[], 4_000);
        assert_eq!(v.tags, ["0000000a", "0000000b"], "the moderator's tag stays");
    }

    #[test]
    fn a_read_only_forum_takes_comments_from_its_managers_alone() {
        let (owner, moderator, member) = (Keys::generate(), Keys::generate(), Keys::generate());
        let ctx = forum_ctx(&owner, &moderator, Permissions::VIEW_CHANNEL, ForumSettings::default());
        assert!(!ctx.may_comment(&npub(&member)));
        assert!(ctx.may_comment(&npub(&moderator)) && ctx.may_comment(&npub(&owner)));
        assert!(ctx.manages(&npub(&moderator)) && !ctx.manages(&npub(&member)));
        let post = PostFacts { npub: Some(npub(&owner)), at: 1_000, title: "FAQ".into(), tags: vec![], poll: false };
        let v = fold_post(&ctx, &post, &[], &[comment("m", &member, 2_000), comment("s", &moderator, 3_000)], 4_000);
        assert_eq!(v.hidden, ["m".to_string()].into_iter().collect());
        assert!(ForumContext::default().may_comment(&npub(&member)) && !ForumContext::default().manages(&npub(&member)));
    }
}

/// Armada's forum readers and builders (`src/concord/lib/forum.ts`, `chat.ts`, `channelView.ts`,
/// `channelSeal.ts`) ported line for line, run over what Vector sends.
#[cfg(test)]
mod armada_parity {
    use super::*;
    use crate::community::v2::chat;
    use crate::community::v2::control::ChannelMetadata;
    use crate::community::{ChannelId, Epoch};
    use nostr_sdk::prelude::Keys;

    fn tags_of(e: &UnsignedEvent) -> Vec<Vec<String>> {
        e.tags.iter().map(|t| t.as_slice().to_vec()).collect()
    }

    fn subject_of(kind: u16, tags: &[Vec<String>]) -> Option<String> {
        if kind != 9 {
            return None;
        }
        let raw = tags.iter().find(|t| t[0] == "subject")?.get(1)?;
        let title = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if title.is_empty() {
            return None;
        }
        if title.len() <= 256 {
            return Some(title);
        }
        let mut end = 256;
        while !title.is_char_boundary(end) {
            end -= 1;
        }
        Some(title[..end].trim_end().to_string())
    }

    fn reply_target_of(kind: u16, tags: &[Vec<String>]) -> Option<String> {
        (kind == 1111).then(|| tags.iter().find(|t| t[0] == "E").and_then(|t| t.get(1).cloned())).flatten()
    }

    fn build_concord_comment_tags(id: &str, kind: u16, pubkey: &str, parent_tags: &[Vec<String>]) -> Vec<Vec<String>> {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let mut tags: Vec<Vec<String>> = parent_tags.iter().filter(|t| matches!(t[0].as_str(), "K" | "E" | "P")).cloned().collect();
        if tags.is_empty() {
            tags.push(s(&["K", &kind.to_string()]));
            tags.push(s(&["E", id, "", pubkey]));
            tags.push(s(&["P", pubkey]));
        }
        tags.push(s(&["k", &kind.to_string()]));
        tags.push(s(&["e", id, "", pubkey]));
        tags.push(s(&["p", pubkey]));
        tags
    }

    fn channel_view(meta: &serde_json::Value) -> &'static str {
        match meta.get("view").and_then(|v| v.as_str()) {
            Some("forum") => "forum",
            Some("voice") => "voice",
            None if meta.get("voice") == Some(&serde_json::Value::Bool(true)) => "voice",
            _ => "chat",
        }
    }

    /// `sanitizeChannelFields`: `None` where Armada drops the whole edition.
    fn sanitize_channel_fields(c: &serde_json::Value) -> Option<serde_json::Value> {
        let o = c.as_object()?;
        if !o.get("name")?.is_string() {
            return None;
        }
        if o.get("custom").is_some_and(|c| !c.is_object()) {
            return None;
        }
        Some(c.clone())
    }

    const CH: [u8; 32] = [7; 32];

    #[test]
    fn a_vector_post_and_its_comments_read_as_armada_reads_them() {
        let (author, replier) = (Keys::generate(), Keys::generate());
        let ch = ChannelId(CH);
        let mut extra = vec![subject_tag("  Release   notes ").unwrap()];
        extra.extend(topic_tags(&["0000000a".into()]).unwrap());
        let post = chat::build_message_rumor(author.public_key(), &ch, Epoch(3), "body", None, &[], extra, 1_700_000_000_123);
        let post_id = post.id.unwrap().to_hex();
        let post_tags = tags_of(&post);
        assert_eq!(subject_of(9, &post_tags).as_deref(), Some("Release notes"));
        assert_eq!(&post_tags[..2], [vec!["channel".to_string(), ChannelId(CH).to_hex()], vec!["epoch".to_string(), "3".to_string()]].as_slice());

        let ah = author.public_key().to_hex();
        let c1 = chat::build_comment_rumor(replier.public_key(), &ch, Epoch(3), "hi", &post_id, 9, &ah, None, &[], vec![], 1_700_000_001_000);
        let c1_tags = tags_of(&c1);
        assert_eq!(c1_tags[2..8], build_concord_comment_tags(&post_id, 9, &ah, &post_tags)[..], "the tags Armada's client would send");
        assert_eq!(reply_target_of(1111, &c1_tags), Some(post_id.clone()));

        let c1_id = c1.id.unwrap().to_hex();
        let rh = replier.public_key().to_hex();
        let c2 = chat::build_comment_rumor(author.public_key(), &ch, Epoch(3), "re", &c1_id, 1111, &rh, Some((&post_id, 9, &ah)), &[], vec![], 1_700_000_002_000);
        let c2_tags = tags_of(&c2);
        assert_eq!(c2_tags[2..8], build_concord_comment_tags(&c1_id, 1111, &rh, &c1_tags)[..]);
        assert_eq!(reply_target_of(1111, &c2_tags), Some(post_id.clone()));
        assert_eq!(thread_of(&c2), Some(post_id));
    }

    #[test]
    fn a_vector_poll_post_is_a_post_to_armada() {
        let author = Keys::generate();
        let ch = ChannelId(CH);
        let poll = crate::polls::Poll::compose(&["Yes", "No"], false, Some(1_800_000_000)).unwrap();
        let (content, tags) = poll.on_post("Why not", "Vote in Vector");
        let extra = std::iter::once(subject_tag("Ship it?").unwrap()).chain(tags).collect();
        let post = chat::build_message_rumor(author.public_key(), &ch, Epoch(3), &content, None, &[], extra, 1_700_000_000_123);
        let (id, ah) = (post.id.unwrap().to_hex(), author.public_key().to_hex());
        assert_eq!((post.kind.as_u16(), post.content.as_str()), (9, "Why not\n\nVote in Vector"));
        assert_eq!(subject_of(9, &tags_of(&post)).as_deref(), Some("Ship it?"));
        let comment = chat::build_comment_rumor(author.public_key(), &ch, Epoch(3), "hi", &id, 9, &ah, None, &[], vec![], 1_700_000_001_000);
        assert_eq!(tags_of(&comment)[2..8], build_concord_comment_tags(&id, 9, &ah, &tags_of(&post))[..]);
    }

    #[test]
    fn an_armada_post_reads_as_vector_reads_it() {
        let tags = vec![Tag::custom("channel", [ChannelId(CH).to_hex()]), Tag::custom("epoch", ["0"]), Tag::custom("subject", ["  Two \n words "]), Tag::custom("client", ["Armada"]), Tag::custom("ms", ["123"])];
        assert_eq!(title_from_tags(tags.iter()).as_deref(), Some("Two words"));
        assert!(post_tags_from_tags(tags.iter()).is_empty(), "Armada's posts carry no forum tags");
        let long = "x".repeat(300);
        assert_eq!(title_from_tags([Tag::custom("subject", [long.clone()])].iter()), subject_of(9, &[vec!["subject".into(), long]]));
    }

    #[test]
    fn a_forum_edit_keeps_armadas_fields_and_armada_keeps_reading_it() {
        let armada = serde_json::json!({
            "name": "help", "private": false, "view": "forum", "topic": "Ask here",
            "position": "a0", "category": "ab".repeat(32),
            "custom": { "armada.git": { "repositories": [] }, "x": 1 },
            "armada_future": [1, 2]
        });
        let mut meta: ChannelMetadata = serde_json::from_value(armada.clone()).unwrap();
        let settings = ForumSettings {
            tags: vec![ForumTag { id: "0000000a".into(), name: "Bug".into(), emoji: Some("🐛".into()), moderated: true }],
            require_tag: true,
            sort: ForumSort::Newest,
            layout: ForumLayout::Gallery,
            autolock_secs: 86_400,
        };
        settings.write(&mut meta.extra).unwrap();
        let out = serde_json::to_value(&meta).unwrap();
        for k in ["name", "private", "view", "topic", "position", "category", "custom", "armada_future"] {
            assert_eq!(out[k], armada[k], "{k} round-trips");
        }
        assert_eq!(ForumSettings::read(&meta.extra), settings);
        let read = sanitize_channel_fields(&out).expect("Armada keeps the edition");
        assert_eq!(channel_view(&read), "forum");
        for k in [FIELD_TAGS, FIELD_REQUIRE_TAG, FIELD_SORT, FIELD_AUTOLOCK] {
            assert!(read.get(k).is_some(), "{k} rides as an unknown top-level field Armada round-trips");
        }

        ForumSettings::default().write(&mut meta.extra).unwrap();
        let cleared = serde_json::to_value(&meta).unwrap();
        assert!(cleared.get(FIELD_TAGS).is_none() && cleared["view"] == "forum" && cleared["custom"] == armada["custom"]);
    }
}

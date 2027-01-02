//! Forum posts and the comments under them (CORD-03 §3), one `threads` row per message, and
//! the post states that retitle, retag or lock them (`thread_states`).
//!
//! A titled post is its own root and holds the title, sealed at rest, and its tags; a threaded
//! reply names its post. The feed reads these rows rather than rescanning a channel's timeline,
//! and folds each post's states and comments through [`crate::community::forum::fold_post`].

use std::collections::{HashMap, HashSet};

use crate::community::forum::{self, CommentFact, ForumContext, PostFacts, PostStateChange, PostView, StateRow};
use crate::types::Message;

/// The row a message adds, if it is a post or a comment: `(root, title, tags)`.
fn thread_of(message: &Message) -> Option<(&str, Option<&str>, Option<String>)> {
    match (&message.thread, &message.title) {
        (Some(root), _) => Some((root.as_str(), None, None)),
        (None, Some(title)) => {
            let tags = (!message.forum_tags.is_empty()).then(|| serde_json::to_string(&message.forum_tags).unwrap_or_default());
            Some((message.id.as_str(), Some(title.as_str()), tags))
        }
        (None, None) => None,
    }
}

/// Records a post or comment beside its events row, in the caller's transaction. The first
/// copy stands, as the events row's own text does.
pub(super) fn insert_thread_row(
    conn: &rusqlite::Connection,
    message: &Message,
    chat_id: i64,
    sealer: &mut crate::crypto::AtRestSealer,
) -> Result<(), String> {
    let Some((root, title, tags)) = thread_of(message) else { return Ok(()) };
    let title = title.map(|t| sealer.seal(t)).transpose()?;
    conn.prepare_cached("INSERT OR IGNORE INTO threads (event_id, chat_id, root, title, tags) VALUES (pack(?1), ?2, pack(?3), pack(?4), ?5)")
        .map_err(|e| format!("prepare thread row: {e}"))?
        .execute(rusqlite::params![message.id, chat_id, root, title, tags])
        .map_err(|e| format!("save thread row: {e}"))?;
    Ok(())
}

/// Whether `id` has its Forum row.
pub fn has_row(id: &str) -> bool {
    super::get_db_connection_guard_static()
        .ok()
        .and_then(|c| c.prepare_cached("SELECT 1 FROM threads WHERE event_id = pack(?1)").ok()?.query_row([id], |_| Ok(())).ok())
        .is_some()
}

/// The Forum row of a message held without one: stored by a build that dropped its title or thread.
pub fn restore_thread_row(chat_identifier: &str, message: &Message) -> Result<(), String> {
    let chat_id = super::id_cache::get_chat_id_by_identifier(chat_identifier)?;
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    crate::crypto::seal_batch(|sealer| insert_thread_row(&conn, message, chat_id, sealer))
}

/// What `threads` holds for one message: its root, and a post's title and tags.
pub(super) struct ThreadRow {
    root: String,
    title: Option<String>,
    tags: Vec<String>,
}

fn tags_of(json: Option<String>) -> Vec<String> {
    json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default()
}

/// What `threads` holds for each of `ids`, the title opened.
pub(super) fn threads_for(ids: &[String]) -> Result<HashMap<String, ThreadRow>, String> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare_cached("SELECT unpack(event_id), unpack(root), unpack(title), tags FROM threads WHERE event_id IN (SELECT pack(value) FROM json_each(?1))")
        .map_err(|e| format!("prepare threads: {e}"))?;
    let rows: Vec<(String, String, Option<String>, Option<String>)> = stmt
        .query_map([super::events::id_list_param(ids)], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(|e| format!("threads: {e}"))?
        .filter_map(Result::ok)
        .collect();
    Ok(crate::crypto::open_batch(|at_rest| {
        rows.into_iter()
            .map(|(id, root, title, tags)| (id, ThreadRow { root, title: title.map(|t| at_rest.open_or_keep(t)), tags: tags_of(tags) }))
            .collect()
    }))
}

/// Puts the stored post or comment facts back on a message read from the database.
pub(super) fn apply(message: &mut Message, threads: &mut HashMap<String, ThreadRow>) {
    if let Some(row) = threads.remove(&message.id) {
        if row.root == message.id {
            message.title = row.title;
            message.forum_tags = row.tags;
        } else {
            message.thread = Some(row.root);
        }
    }
}

/// Every post state stored for `chat_id`, or for one post, titles opened.
fn states_in(conn: &rusqlite::Connection, chat_id: i64, post: Option<&str>) -> Result<HashMap<String, Vec<StateRow>>, String> {
    let mut stmt = conn
        .prepare_cached(
            "SELECT unpack(id), unpack(post), show(npub), at_ms, unpack(title), tags, locked FROM thread_states \
             WHERE chat_id = ?1 AND (?2 IS NULL OR post = pack(?2))",
        )
        .map_err(|e| format!("prepare post states: {e}"))?;
    type Raw = (String, String, String, i64, Option<String>, Option<String>, Option<bool>);
    let rows: Vec<Raw> = stmt
        .query_map(rusqlite::params![chat_id, post], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))
        .map_err(|e| format!("post states: {e}"))?
        .filter_map(Result::ok)
        .collect();
    Ok(crate::crypto::open_batch(|at_rest| {
        let mut out: HashMap<String, Vec<StateRow>> = HashMap::new();
        for (id, post, npub, at, title, tags, locked) in rows {
            let change = PostStateChange {
                title: title.map(|t| at_rest.open_or_keep(t)).and_then(|t| forum::read_title(&t)),
                tags: tags.and_then(|j| serde_json::from_str(&j).ok()),
                locked,
            };
            out.entry(post).or_default().push(StateRow { id, npub, at: at.max(0) as u64, change });
        }
        out
    }))
}

/// Whether this device already holds the post state `id`.
pub fn post_state_exists(id: &str) -> bool {
    super::get_db_connection_guard_static()
        .ok()
        .and_then(|c| c.query_row("SELECT 1 FROM thread_states WHERE id = pack(?1)", [id], |_| Ok(())).ok())
        .is_some()
}

/// Keep a post state for `post` in `chat_identifier`, its title sealed at rest. Whether it was new.
pub fn save_post_state(chat_identifier: &str, post: &str, row: &StateRow, expiration: Option<u64>) -> Result<bool, String> {
    let chat_id = super::id_cache::get_or_create_chat_id(chat_identifier)?;
    let tags = row.change.tags.as_ref().map(|t| serde_json::to_string(t).unwrap_or_default());
    let _seal = crate::crypto::gate::sealing();
    let title = crate::crypto::seal_batch(|sealer| row.change.title.as_deref().map(|t| sealer.seal(t)).transpose())?;
    let conn = super::get_write_connection_guard_static()?;
    let added = conn
        .prepare_cached(
            "INSERT OR IGNORE INTO thread_states (id, chat_id, post, npub, at_ms, title, tags, locked, expiration) \
             VALUES (pack(?1), ?2, pack(?3), hide(?4), ?5, pack(?6), ?7, ?8, ?9)",
        )
        .map_err(|e| format!("prepare post state: {e}"))?
        .execute(rusqlite::params![row.id, chat_id, post, row.npub, row.at as i64, title, tags, row.change.locked, expiration.map(|e| e as i64)])
        .map_err(|e| format!("save post state: {e}"))?;
    Ok(added > 0)
}

/// One post as a forum feed lists it, every post state folded in.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct ForumPost {
    pub id: String,
    /// Its title as it stands now.
    pub title: String,
    pub npub: Option<String>,
    pub mine: bool,
    /// Unix ms.
    pub at: u64,
    /// The comments its readers see.
    pub comments: u32,
    /// Unix ms of its newest activity: the post, a comment, a reopening.
    pub last_at: u64,
    /// Who wrote the newest comment, or the post.
    pub last_npub: Option<String>,
    /// Distinct commenters, newest first, at most [`PARTICIPANTS`].
    pub participants: Vec<String>,
    /// Its tags as they stand now: ids of the Channel's `forum_tags`.
    pub tags: Vec<String>,
    /// No one but those who manage threads comments on it.
    pub locked: bool,
    /// Who locked it; `None` while open, or when it locked by going quiet.
    pub locked_by: Option<String>,
    /// Unix ms it locked from.
    pub locked_at: Option<u64>,
    /// It locked by going quiet, by the Forum's auto-lock.
    pub auto_locked: bool,
    /// Its title or tags changed since it was posted.
    pub edited: bool,
    /// Someone else posted or commented since this account last read it, on any device.
    pub unread: bool,
    /// This account follows it (`Some(true)`), muted it (`Some(false)`), or neither.
    pub follow: Option<bool>,
    /// This account wrote it, replied in it or follows it.
    pub joined: bool,
}

pub const PARTICIPANTS: usize = 3;

struct PostRow {
    id: String,
    title: String,
    tags: Vec<String>,
    npub: Option<String>,
    mine: bool,
    at: u64,
    poll: bool,
}

type PostsAndComments = (Vec<PostRow>, HashMap<String, Vec<CommentFact>>);

/// Every post this device holds in `chat_id` (or the one `only`), with each one's comments.
/// `messages` also takes each untitled message that has replies: a text Channel's thread.
fn posts_with_comments(conn: &rusqlite::Connection, chat_id: i64, only: Option<&str>, messages: bool) -> Result<PostsAndComments, String> {
    let now_secs = crate::clock::now_secs();
    let bans = super::events::ban_param(conn, chat_id);
    let filter = super::events::ban_filter_sql(3);
    let posts: Vec<PostRow> = {
        let mut stmt = conn
            .prepare_cached(&format!(
                "SELECT unpack(t.event_id), unpack(t.title), t.tags, show(events.npub), events.mine, events.created_at, show_tags(events.tags) \
                 FROM threads t JOIN events ON events.id = t.event_id \
                 WHERE t.chat_id = ?1 AND t.root = t.event_id AND (?2 IS NULL OR t.event_id = pack(?2)) \
                 AND instr(events.tags, '[\"unauthorized\"]') = 0{filter} \
                 UNION ALL \
                 SELECT unpack(events.id), NULL, NULL, show(events.npub), events.mine, events.created_at, events.tags \
                 FROM (SELECT DISTINCT root FROM threads WHERE chat_id = ?1 AND root <> event_id AND (?2 IS NULL OR root = pack(?2))) c \
                 JOIN events ON events.id = c.root \
                 WHERE ?4 AND events.chat_id = ?1 AND NOT EXISTS (SELECT 1 FROM threads tp WHERE tp.event_id = c.root) \
                 AND instr(events.tags, '[\"unauthorized\"]') = 0{filter}"
            ))
            .map_err(|e| format!("prepare forum posts: {e}"))?;
        type Raw = (String, Option<String>, Option<String>, Option<String>, bool, u64, String);
        let rows: Vec<Raw> = stmt
            .query_map(rusqlite::params![chat_id, only, bans, messages], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i32>(4)? != 0, r.get::<_, i64>(5)? as u64, r.get(6)?))
            })
            .map_err(|e| format!("forum posts: {e}"))?
            .filter_map(Result::ok)
            .collect();
        crate::crypto::open_batch(|at_rest| {
            rows.into_iter()
                .filter(|r| !super::events::expired_json(&r.6, now_secs))
                .filter_map(|(id, title, tags, npub, mine, secs, raw)| {
                    let title = match title {
                        Some(t) => forum::read_title(&at_rest.open_or_keep(t))?,
                        None => String::new(),
                    };
                    Some(PostRow { id, title, tags: tags_of(tags), npub, mine, at: super::events::stored_at_ms(secs, &raw), poll: super::events::is_poll(&raw) })
                })
                .collect()
        })
    };
    let mut stmt = conn
        .prepare_cached(&format!(
            "SELECT unpack(t.event_id), unpack(t.root), show(events.npub), events.created_at, show_tags(events.tags) \
             FROM threads t JOIN events ON events.id = t.event_id \
             WHERE t.chat_id = ?1 AND t.root <> t.event_id AND (?2 IS NULL OR t.root = pack(?2)) \
             AND instr(events.tags, '[\"unauthorized\"]') = 0{filter}"
        ))
        .map_err(|e| format!("prepare forum comments: {e}"))?;
    let mut comments: HashMap<String, Vec<CommentFact>> = HashMap::new();
    let rows = stmt
        .query_map(rusqlite::params![chat_id, only, bans], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, i64>(3)? as u64, r.get::<_, String>(4)?))
        })
        .map_err(|e| format!("forum comments: {e}"))?;
    for (id, root, npub, secs, raw) in rows.filter_map(Result::ok) {
        if super::events::expired_json(&raw, now_secs) {
            continue;
        }
        let writer = serde_json::from_str::<Vec<Vec<String>>>(&raw).is_ok_and(|t| super::events::carried_by_writer(&t));
        comments.entry(root).or_default().push(CommentFact { id, npub, at: super::events::stored_at_ms(secs, &raw), writer });
    }
    Ok((posts, comments))
}

/// Muted people and blocked ones: nothing they write is news.
const SILENCED: &str = "SELECT chat_identifier FROM chats WHERE muted = 1 UNION SELECT npub FROM profiles WHERE is_blocked = 1";

fn silenced(conn: &rusqlite::Connection) -> Result<HashSet<String>, String> {
    let mut stmt = conn.prepare_cached(&format!("SELECT show(chat_identifier) FROM ({SILENCED})")).map_err(|e| format!("prepare silenced: {e}"))?;
    let out = stmt.query_map([], |r| r.get(0)).map_err(|e| format!("silenced: {e}"))?.filter_map(Result::ok).collect();
    Ok(out)
}

/// A post as its feed entry shows it, with the comments its readers don't see.
fn judge(ctx: &ForumContext, post: PostRow, states: &[StateRow], comments: &[CommentFact], quiet: &HashSet<String>, now_ms: u64) -> (ForumPost, PostView) {
    let titled = !post.title.is_empty();
    let facts = PostFacts { npub: post.npub.clone(), at: post.at, title: post.title, tags: post.tags, poll: post.poll };
    let view = forum::fold_post(ctx, &facts, states, comments, now_ms);
    let mut seen: Vec<&CommentFact> = comments.iter().filter(|c| !view.hidden.contains(&c.id)).collect();
    seen.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    let mut participants: Vec<String> = Vec::new();
    for npub in seen.iter().filter_map(|c| c.npub.clone()) {
        if participants.len() < PARTICIPANTS && !participants.contains(&npub) {
            participants.push(npub);
        }
    }
    let last_npub = seen.first().map_or_else(|| post.npub.clone(), |c| c.npub.clone());
    let me = crate::state::my_public_key().and_then(|p| nostr_sdk::prelude::ToBech32::to_bech32(&p).ok());
    let others = |npub: &Option<String>| me.is_none() || npub.as_deref() != me.as_deref();
    let news = |npub: &Option<String>| others(npub) && !npub.as_ref().is_some_and(|n| quiet.contains(n));
    // A message a thread hangs from was read in its Channel; only replies are its news.
    let post_is_news = titled && news(&post.npub) && !post.mine;
    let newest_by_others = seen.iter().filter(|c| news(&c.npub)).map(|c| c.at).max().into_iter().chain(post_is_news.then_some(post.at)).max();
    let follow = forum::post_follow(&post.id);
    let newest_mine = seen.iter().filter(|c| !others(&c.npub) && c.npub.is_some()).map(|c| c.at).max();
    let joined = post.mine || follow == Some(true) || newest_mine.is_some();
    let unread = newest_by_others.is_some_and(|at| {
        if !titled && joined {
            newest_mine.is_none_or(|mine| at > mine) && !forum::thread_read(&post.id, at)
        } else {
            !forum::post_read(&ctx.channel_hex, &post.id, at)
        }
    });
    let entry = ForumPost {
        unread,
        follow,
        joined,
        id: post.id,
        title: view.title.clone(),
        npub: post.npub,
        mine: post.mine,
        at: post.at,
        comments: seen.len() as u32,
        last_at: view.last_at,
        last_npub,
        participants,
        tags: view.tags.clone(),
        locked: view.locked,
        locked_by: view.locked_by.clone(),
        locked_at: view.locked_at,
        auto_locked: view.auto_locked,
        edited: view.edited,
    };
    (entry, view)
}

/// Every post this device holds in a channel, ordered as its Forum sorts them (newest activity
/// first, or newest post), each with its states folded in and its visible comments counted.
pub fn forum_posts(chat_identifier: &str) -> Result<Vec<ForumPost>, String> {
    let ctx = ForumContext::of_chat(chat_identifier);
    forum_posts_in(chat_identifier, &ctx, crate::clock::now_ms())
}

/// [`forum_posts`] judged by `ctx` at `now_ms`.
pub fn forum_posts_in(chat_identifier: &str, ctx: &ForumContext, now_ms: u64) -> Result<Vec<ForumPost>, String> {
    listed(chat_identifier, ctx, now_ms, false)
}

/// The threads of a text Channel: every message with replies its readers see, the one replied to
/// most recently first. A thread hanging from an untitled message has an empty title.
pub fn channel_threads(chat_identifier: &str) -> Result<Vec<ForumPost>, String> {
    let ctx = ForumContext::of_chat(chat_identifier);
    let mut out = listed(chat_identifier, &ctx, crate::clock::now_ms(), true)?;
    out.retain(|p| p.comments > 0);
    out.sort_by(|a, b| b.last_at.cmp(&a.last_at).then_with(|| a.id.cmp(&b.id)));
    Ok(out)
}

fn listed(chat_identifier: &str, ctx: &ForumContext, now_ms: u64, messages: bool) -> Result<Vec<ForumPost>, String> {
    let Ok(chat_id) = super::id_cache::get_chat_id_by_identifier(chat_identifier) else { return Ok(Vec::new()) };
    let (posts, mut comments, mut states, quiet) = {
        let conn = super::get_db_connection_guard_static()?;
        let (posts, comments) = posts_with_comments(&conn, chat_id, None, messages)?;
        (posts, comments, states_in(&conn, chat_id, None)?, silenced(&conn)?)
    };
    let mut out: Vec<ForumPost> = posts
        .into_iter()
        .map(|p| {
            let (s, c) = (states.remove(&p.id).unwrap_or_default(), comments.remove(&p.id).unwrap_or_default());
            judge(ctx, p, &s, &c, &quiet, now_ms).0
        })
        .collect();
    match ctx.settings.sort {
        forum::ForumSort::Active => out.sort_by(|a, b| b.last_at.cmp(&a.last_at).then_with(|| b.at.cmp(&a.at)).then_with(|| a.id.cmp(&b.id))),
        forum::ForumSort::Newest => out.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id))),
    }
    Ok(out)
}

/// A text Channel thread this account is in, holding replies it hasn't read.
#[derive(Debug, Clone, PartialEq)]
pub struct UnreadThread {
    pub channel: String,
    pub root: String,
    /// Unix ms of its newest activity.
    pub last_at: u64,
}

/// Every unread thread this account wrote the root of, replied in or follows, muted ones aside.
pub fn unread_threads() -> Result<Vec<UnreadThread>, String> {
    let rows: Vec<(String, String, u64, bool)> = {
        let conn = super::get_db_connection_guard_static()?;
        // Narrowed here to replies newer than our own, so few threads are ever folded in full.
        let mut stmt = conn
            .prepare_cached(&format!(
                "SELECT show(c.chat_identifier), unpack(t.root), \
                 MAX(CASE WHEN e.mine = 0 AND instr(e.tags, '[\"unauthorized\"]') = 0 \
                      AND (e.npub IS NULL OR e.npub NOT IN ({SILENCED})) THEN e.created_at END) AS theirs, \
                 MAX(CASE WHEN e.mine = 1 THEN e.created_at END) AS ours, \
                 MAX(r.mine) \
                 FROM threads t JOIN events e ON e.id = t.event_id JOIN chats c ON c.id = t.chat_id \
                 JOIN events r ON r.id = t.root \
                 WHERE t.root <> t.event_id AND NOT EXISTS (SELECT 1 FROM threads tp WHERE tp.event_id = t.root) \
                 GROUP BY t.chat_id, t.root HAVING theirs > COALESCE(ours, 0)"
            ))
            .map_err(|e| format!("prepare unread threads: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                let theirs = r.get::<_, i64>(2)?.max(0) as u64;
                let joined = r.get::<_, Option<i64>>(3)?.is_some() || r.get::<_, i64>(4)? != 0;
                Ok((r.get(0)?, r.get(1)?, theirs, joined))
            })
            .map_err(|e| format!("unread threads: {e}"))?
            .filter_map(Result::ok)
            .collect();
        rows
    };
    let mut contexts: HashMap<String, ForumContext> = HashMap::new();
    let now = crate::clock::now_ms();
    let mut out = Vec::new();
    for (channel, root, theirs, joined) in rows {
        if forum::thread_read(&root, theirs * 1000) {
            continue;
        }
        let follow = forum::post_follow(&root);
        if follow == Some(false) || !(joined || follow == Some(true)) {
            continue;
        }
        let ctx = contexts.entry(channel.clone()).or_insert_with(|| ForumContext::of_chat(&channel));
        if let Some((post, _)) = one_post(&channel, ctx, &root, now)?.filter(|(p, _)| p.unread && p.joined) {
            out.push(UnreadThread { channel, root, last_at: post.last_at });
        }
    }
    Ok(out)
}

/// One post as its feed entry shows it, with the comments its readers don't see.
fn one_post(chat_identifier: &str, ctx: &ForumContext, root: &str, now_ms: u64) -> Result<Option<(ForumPost, PostView)>, String> {
    let Ok(chat_id) = super::id_cache::get_chat_id_by_identifier(chat_identifier) else { return Ok(None) };
    let conn = super::get_db_connection_guard_static()?;
    let (mut posts, mut comments) = posts_with_comments(&conn, chat_id, Some(root), true)?;
    let mut states = states_in(&conn, chat_id, Some(root))?;
    let quiet = silenced(&conn)?;
    drop(conn);
    let Some(post) = posts.pop() else { return Ok(None) };
    let (s, c) = (states.remove(root).unwrap_or_default(), comments.remove(root).unwrap_or_default());
    Ok(Some(judge(ctx, post, &s, &c, &quiet, now_ms)))
}

/// One post as the feed lists it, if this device holds it.
pub fn forum_post(chat_identifier: &str, post_id: &str) -> Result<Option<ForumPost>, String> {
    let ctx = ForumContext::of_chat(chat_identifier);
    Ok(one_post(chat_identifier, &ctx, post_id, crate::clock::now_ms())?.map(|(p, _)| p))
}

/// A post's comments this device holds and its readers see, oldest first.
pub async fn thread_messages(chat_identifier: &str, root: &str) -> Result<Vec<Message>, String> {
    let ctx = ForumContext::of_chat(chat_identifier);
    thread_messages_in(chat_identifier, root, &ctx, crate::clock::now_ms()).await
}

/// [`thread_messages`] judged by `ctx` at `now_ms`.
pub async fn thread_messages_in(chat_identifier: &str, root: &str, ctx: &ForumContext, now_ms: u64) -> Result<Vec<Message>, String> {
    let Ok(chat_id) = super::id_cache::get_chat_id_by_identifier(chat_identifier) else { return Ok(Vec::new()) };
    let events = {
        let conn = super::get_db_connection_guard_static()?;
        let bans = super::events::ban_param(&conn, chat_id);
        let filter = super::events::ban_filter_sql(3);
        let mut stmt = conn
            .prepare_cached(&format!(
                "SELECT events.id, events.kind, events.chat_id, events.user_id, events.content, show_tags(events.tags), events.reference_id, \
                 events.created_at, events.received_at, events.mine, events.pending, events.failed, events.wrapper_event_id, \
                 show(events.npub), events.preview_metadata \
                 FROM threads t JOIN events ON events.id = t.event_id \
                 WHERE t.chat_id = ?1 AND t.root = pack(?2) AND t.event_id <> pack(?2) \
                 AND instr(events.tags, '[\"unauthorized\"]') = 0{filter} \
                 ORDER BY events.created_at ASC, events.received_at ASC"
            ))
            .map_err(|e| format!("prepare thread: {e}"))?;
        let rows: Vec<crate::stored_event::StoredEvent> = stmt
            .query_map(rusqlite::params![chat_id, root, bans], super::events::parse_event_row)
            .map_err(|e| format!("thread: {e}"))?
            .filter_map(Result::ok)
            .collect();
        rows
    };
    let events = super::events::open_message_contents(events);
    let mut messages = super::events::compose_message_views(events).await?;
    crate::self_destruct::strip_expired(&mut messages);
    if let Some((_, view)) = one_post(chat_identifier, ctx, root, now_ms)? {
        messages.retain(|m| !view.hidden.contains(&m.id));
    }
    messages.sort_by_key(|m| m.at);
    Ok(messages)
}

/// Whether a comment `message` in `chat_identifier` is one its readers don't see: dated after its
/// post locked, or by someone who can't comment there.
pub fn comment_hidden(chat_identifier: &str, message: &Message) -> bool {
    let Some(root) = message.thread.as_deref() else { return false };
    let ctx = ForumContext::of_chat(chat_identifier);
    let Ok(Some((_, view))) = one_post(chat_identifier, &ctx, root, crate::clock::now_ms()) else {
        return !message.writer && !message.npub.as_deref().is_some_and(|n| ctx.may_comment(n));
    };
    if view.hidden.contains(&message.id) {
        return true;
    }
    let npub = message.npub.as_deref().unwrap_or_default();
    if ctx.manages(npub) {
        return false;
    }
    let locked = view.locked_at.is_some_and(|at| message.at > at);
    locked || (!message.writer && !ctx.may_comment(npub))
}

/// Puts each post's current title and tags on `messages` read from the database.
pub(super) fn apply_states(messages: &mut [Message]) -> Result<(), String> {
    let ids: Vec<String> = messages.iter().filter(|m| m.title.is_some()).map(|m| m.id.clone()).collect();
    if ids.is_empty() {
        return Ok(());
    }
    let rows: Vec<(String, String)> = {
        let conn = super::get_db_connection_guard_static()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT DISTINCT unpack(s.post), show(c.chat_identifier) FROM thread_states s JOIN chats c ON c.id = s.chat_id \
                 WHERE s.post IN (SELECT pack(value) FROM json_each(?1))",
            )
            .map_err(|e| format!("prepare post titles: {e}"))?;
        let rows = stmt
            .query_map([super::events::id_list_param(&ids)], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| format!("post titles: {e}"))?
            .filter_map(Result::ok)
            .collect();
        rows
    };
    let mut contexts: HashMap<String, ForumContext> = HashMap::new();
    let now = crate::clock::now_ms();
    for (post, chat) in rows {
        let ctx = contexts.entry(chat.clone()).or_insert_with(|| ForumContext::of_chat(&chat));
        let Some(m) = messages.iter_mut().find(|m| m.id == post) else { continue };
        let chat_id = super::id_cache::get_chat_id_by_identifier(&chat)?;
        let states = {
            let conn = super::get_db_connection_guard_static()?;
            states_in(&conn, chat_id, Some(&post))?.remove(&post).unwrap_or_default()
        };
        let facts = PostFacts { npub: m.npub.clone(), at: m.at, title: m.title.clone().unwrap_or_default(), tags: std::mem::take(&mut m.forum_tags), poll: m.poll.is_some() };
        let view = forum::fold_post(ctx, &facts, &states, &[], now);
        m.title = Some(view.title);
        m.forum_tags = view.tags;
    }
    Ok(())
}

/// Whether this account has replied in the thread under `root`.
pub fn replied_in(root: &str) -> bool {
    super::get_db_connection_guard_static()
        .ok()
        .and_then(|c| {
            c.prepare_cached(
                "SELECT 1 FROM events WHERE mine = 1 AND id IN \
                 (SELECT event_id FROM threads WHERE chat_id = (SELECT chat_id FROM events WHERE id = pack(?1)) AND root = pack(?1)) LIMIT 1",
            )
            .ok()?
            .query_row([root], |_| Ok(()))
            .ok()
        })
        .is_some()
}

/// The Channel threads this account has replied in, newest first: `(channel, root)`. A Forum
/// post's comments don't count, since its readers follow it by asking.
pub fn joined_threads(limit: usize) -> Result<Vec<(String, String)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut q = conn
        .prepare_cached(
            "SELECT show(c.chat_identifier), unpack(t.root), MAX(e.created_at) AS newest FROM threads t \
             JOIN events e ON e.id = t.event_id JOIN chats c ON c.id = t.chat_id \
             WHERE e.mine = 1 AND t.root != t.event_id AND NOT EXISTS (SELECT 1 FROM threads p WHERE p.event_id = t.root) \
             GROUP BY t.root ORDER BY newest DESC LIMIT ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = q.query_map([limit as i64], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

/// The author and post of a stored post or comment `id`: `(author npub, root)`.
pub fn thread_author(id: &str) -> Option<(Option<String>, String)> {
    let conn = super::get_db_connection_guard_static().ok()?;
    conn.query_row(
        "SELECT show(events.npub), unpack(t.root) FROM threads t JOIN events ON events.id = t.event_id WHERE t.event_id = pack(?1)",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .ok()
}

#[cfg(test)]
#[allow(clippy::await_holding_lock)] // the DB test guard serialises the whole test
mod tests {
    use super::*;
    use crate::db::events::{delete_event, get_message_views, save_message};

    const CHAT: &str = "forum_channel";

    fn msg(id: &str, at_s: u64, npub: &str) -> Message {
        Message { id: id.into(), content: format!("body of {id}"), at: at_s * 1000 + 7, npub: Some(npub.into()), ..Default::default() }
    }

    fn post(id: &str, at_s: u64, npub: &str, title: &str) -> Message {
        Message { title: Some(title.into()), ..msg(id, at_s, npub) }
    }

    fn comment(id: &str, at_s: u64, npub: &str, root: &str) -> Message {
        Message { thread: Some(root.into()), replied_to: root.into(), ..msg(id, at_s, npub) }
    }

    #[tokio::test]
    async fn the_feed_counts_comments_and_takes_activity_from_the_newest() {
        let (_tmp, _guard) = crate::db::community::test_db();
        save_message(CHAT, &post("p_old", 1_000, "npub1alice", "Old post")).await.unwrap();
        save_message(CHAT, &post("p_new", 2_000, "npub1bob", "New post")).await.unwrap();
        save_message(CHAT, &msg("plain", 2_500, "npub1carol")).await.unwrap();
        save_message(CHAT, &comment("c1", 3_000, "npub1carol", "p_old")).await.unwrap();
        save_message(CHAT, &comment("c2", 4_000, "npub1dave", "p_old")).await.unwrap();
        save_message(CHAT, &comment("c3", 5_000, "npub1carol", "p_old")).await.unwrap();

        let posts = forum_posts(CHAT).unwrap();
        assert_eq!(posts.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["p_old", "p_new"], "posts only, newest activity first");
        let old = &posts[0];
        assert_eq!((old.title.as_str(), old.comments, old.last_at), ("Old post", 3, 5_000_007));
        assert_eq!(old.last_npub.as_deref(), Some("npub1carol"));
        assert_eq!(old.participants, ["npub1carol", "npub1dave"], "distinct, newest first");
        assert_eq!((posts[1].comments, posts[1].last_at), (0, 2_000_007));
    }

    #[tokio::test]
    async fn a_post_and_its_comments_read_back_with_their_title_and_thread() {
        let (_tmp, _guard) = crate::db::community::test_db();
        save_message(CHAT, &post("p", 1_000, "npub1alice", "Hello")).await.unwrap();
        save_message(CHAT, &comment("c2", 3_000, "npub1bob", "p")).await.unwrap();
        save_message(CHAT, &comment("c1", 2_000, "npub1bob", "p")).await.unwrap();

        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(CHAT).unwrap();
        let page = get_message_views(chat_id, 10, 0).await.unwrap();
        let p = page.iter().find(|m| m.id == "p").unwrap();
        assert_eq!((p.title.as_deref(), p.thread.as_deref()), (Some("Hello"), None));
        let c = page.iter().find(|m| m.id == "c1").unwrap();
        assert_eq!((c.title.as_deref(), c.thread.as_deref()), (None, Some("p")));

        let thread = thread_messages(CHAT, "p").await.unwrap();
        assert_eq!(thread.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["c1", "c2"]);
    }

    #[tokio::test]
    async fn a_held_comment_is_neither_counted_nor_listed() {
        let (_tmp, _guard) = crate::db::community::test_db();
        save_message(CHAT, &post("p", 1_000, "npub1alice", "Hello")).await.unwrap();
        save_message(CHAT, &comment("c1", 2_000, "npub1bob", "p")).await.unwrap();
        save_message(CHAT, &Message { unauthorized: true, ..comment("held", 3_000, "npub1mallory", "p") }).await.unwrap();
        assert_eq!(forum_posts(CHAT).unwrap()[0].comments, 1);
        let thread = thread_messages(CHAT, "p").await.unwrap();
        assert_eq!(thread.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["c1"]);
    }

    #[tokio::test]
    async fn an_expired_post_and_comment_leave_the_feed_unswept() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let past = crate::clock::now_secs() - 5;
        save_message(CHAT, &Message { expiration: Some(past), ..post("gone", 1_000, "npub1alice", "Gone") }).await.unwrap();
        save_message(CHAT, &post("p", 1_000, "npub1alice", "Stays")).await.unwrap();
        save_message(CHAT, &comment("c1", 2_000, "npub1bob", "p")).await.unwrap();
        save_message(CHAT, &Message { expiration: Some(past), ..comment("c2", 3_000, "npub1bob", "p") }).await.unwrap();
        let posts = forum_posts(CHAT).unwrap();
        assert_eq!(posts.iter().map(|p| (p.id.as_str(), p.comments)).collect::<Vec<_>>(), [("p", 1)]);
        let thread = thread_messages(CHAT, "p").await.unwrap();
        assert_eq!(thread.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["c1"]);
    }

    #[tokio::test]
    async fn a_title_is_never_left_in_the_plain_tags() {
        let (_tmp, _guard) = crate::db::community::test_db();
        save_message(CHAT, &post("p", 1_000, "npub1alice", "Secret plans")).await.unwrap();
        let conn = crate::db::get_db_connection_guard_static().unwrap();
        let tags: String = conn.query_row("SELECT show_tags(tags) FROM events WHERE id = 'p'", [], |r| r.get(0)).unwrap();
        assert!(!tags.contains("Secret"), "{tags}");
    }

    #[tokio::test]
    async fn deleting_a_post_drops_it_from_the_feed() {
        let (_tmp, _guard) = crate::db::community::test_db();
        save_message(CHAT, &post("p", 1_000, "npub1alice", "Gone soon")).await.unwrap();
        save_message(CHAT, &comment("c", 2_000, "npub1bob", "p")).await.unwrap();
        delete_event("p").await.unwrap();
        assert!(forum_posts(CHAT).unwrap().is_empty());
    }

    use crate::community::forum::{ForumContext, PostStateChange, StateRow};
    use nostr_sdk::prelude::{Keys, ToBech32};

    fn npub(k: &Keys) -> String {
        k.public_key().to_bech32().unwrap()
    }

    fn change(title: Option<&str>, locked: Option<bool>) -> PostStateChange {
        PostStateChange { title: title.map(String::from), tags: None, locked }
    }

    /// Judged with `manager` as the Community's owner.
    fn managed_by(manager: &Keys) -> ForumContext {
        ForumContext { owner_hex: Some(manager.public_key().to_hex()), channel_hex: CHAT.into(), ..Default::default() }
    }

    #[tokio::test]
    async fn post_states_fold_into_the_feed_its_thread_and_a_reload() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let (author, moderator, member) = (Keys::generate(), Keys::generate(), Keys::generate());
        save_message(CHAT, &Message { forum_tags: vec!["0000000a".into()], ..post("p", 1_000, &npub(&author), "Draft") }).await.unwrap();
        save_message(CHAT, &comment("c1", 2_000, &npub(&member), "p")).await.unwrap();
        save_message(CHAT, &comment("c2", 4_000, &npub(&member), "p")).await.unwrap();
        let row = |id: &str, by: &Keys, at: u64, c: PostStateChange| StateRow { id: id.into(), npub: npub(by), at, change: c };
        assert!(save_post_state(CHAT, "p", &row("s1", &author, 1_500, change(Some("Final"), None)), None).unwrap());
        assert!(!save_post_state(CHAT, "p", &row("s1", &author, 1_500, change(Some("Final"), None)), None).unwrap(), "kept once");
        assert!(post_state_exists("s1"));
        save_post_state(CHAT, "p", &row("s2", &member, 1_600, change(Some("Vandal"), Some(true))), None).unwrap();
        save_post_state(CHAT, "p", &row("s3", &moderator, 3_000_000, change(None, Some(true))), None).unwrap();

        let ctx = managed_by(&moderator);
        let posts = forum_posts_in(CHAT, &ctx, 10_000_000).unwrap();
        let p = &posts[0];
        assert_eq!((p.title.as_str(), p.edited, p.tags.clone()), ("Final", true, vec!["0000000a".to_string()]));
        assert_eq!((p.locked, p.locked_by.clone(), p.locked_at), (true, Some(npub(&moderator)), Some(3_000_000)));
        assert_eq!(p.comments, 1, "the comment after the lock is hidden");
        let thread = thread_messages_in(CHAT, "p", &ctx, 10_000_000).await.unwrap();
        assert_eq!(thread.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["c1"]);

        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(CHAT).unwrap();
        let page = get_message_views(chat_id, 10, 0).await.unwrap();
        let p = page.iter().find(|m| m.id == "p").unwrap();
        assert_eq!((p.title.as_deref(), p.forum_tags.clone()), (Some("Final"), vec!["0000000a".to_string()]), "a reload shows its title as it stands");

        delete_event("p").await.unwrap();
        assert!(!post_state_exists("s1"), "a post's states go with it");
    }

    #[tokio::test]
    async fn a_post_state_title_is_sealed_at_rest() {
        struct Vault;
        impl Drop for Vault {
            fn drop(&mut self) {
                crate::state::ENCRYPTION_KEY.clear(&[]);
                crate::state::set_encryption_enabled(false);
            }
        }
        let (_tmp, _guard) = crate::db::community::test_db();
        let _vault = Vault;
        crate::state::ENCRYPTION_KEY.set([0x41; 32], &[]);
        crate::state::set_encryption_enabled(true);
        let author = Keys::generate();
        save_message(CHAT, &post("p", 1_000, &npub(&author), "Plain")).await.unwrap();
        let row = StateRow { id: "s".into(), npub: npub(&author), at: 2_000, change: change(Some("Hidden plans"), None) };
        save_post_state(CHAT, "p", &row, None).unwrap();
        let on_disk: String = crate::db::get_db_connection_guard_static().unwrap().query_row("SELECT unpack(title) FROM thread_states WHERE id = 's'", [], |r| r.get(0)).unwrap();
        assert!(!on_disk.contains("Hidden"), "{on_disk}");
        assert_eq!(forum_posts(CHAT).unwrap()[0].title, "Hidden plans");
    }

    #[tokio::test]
    async fn a_post_is_unread_until_read_and_never_for_my_own_activity() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let (me, other) = (Keys::generate(), Keys::generate());
        crate::state::set_my_public_key(me.public_key());
        let now = crate::clock::now_ms();
        let mine = Message { mine: true, ..post("p", now / 1000 - 100, &npub(&me), "Mine") };
        save_message(CHAT, &mine).await.unwrap();
        save_message(CHAT, &Message { mine: true, ..comment("c0", now / 1000 - 90, &npub(&me), "p") }).await.unwrap();
        assert!(!forum_posts(CHAT).unwrap()[0].unread, "my own post and comment");
        save_message(CHAT, &comment("c1", now / 1000 - 50, &npub(&other), "p")).await.unwrap();
        assert!(forum_posts(CHAT).unwrap()[0].unread);
        assert!(crate::community::forum::post_unread(CHAT, "p"));
        crate::community::forum::mark_post_read("p", (now / 1000 - 50) * 1000 + 7);
        assert!(!crate::community::forum::post_unread(CHAT, "p"), "read up to the newest comment");
        save_message(CHAT, &comment("c2", now / 1000 - 10, &npub(&other), "p")).await.unwrap();
        assert!(forum_posts(CHAT).unwrap()[0].unread, "a newer one is news again");
        assert_eq!(crate::read_sync::post_mark("p").read as u64, now / 1000 - 50);
    }
}

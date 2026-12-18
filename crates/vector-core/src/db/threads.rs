//! Forum posts and the comments under them (CORD-03 §3), one `threads` row per message.
//!
//! A titled post is its own root and holds the title, sealed at rest; a threaded reply names
//! its post. The feed reads these rows rather than rescanning a channel's timeline.

use std::collections::HashMap;

use crate::types::Message;

/// The row a message adds, if it is a post or a comment: `(root, title)`.
fn thread_of(message: &Message) -> Option<(&str, Option<&str>)> {
    match (&message.thread, &message.title) {
        (Some(root), _) => Some((root.as_str(), None)),
        (None, Some(title)) => Some((message.id.as_str(), Some(title.as_str()))),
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
    let Some((root, title)) = thread_of(message) else { return Ok(()) };
    let title = title.map(|t| sealer.seal(t)).transpose()?;
    conn.prepare_cached("INSERT OR IGNORE INTO threads (event_id, chat_id, root, title) VALUES (?1, ?2, ?3, ?4)")
        .map_err(|e| format!("prepare thread row: {e}"))?
        .execute(rusqlite::params![message.id, chat_id, root, title])
        .map_err(|e| format!("save thread row: {e}"))?;
    Ok(())
}

/// What `threads` holds for each of `ids`: `(root, title)`, the title opened.
pub(super) fn threads_for(ids: &[String]) -> Result<HashMap<String, (String, Option<String>)>, String> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare_cached("SELECT event_id, root, title FROM threads WHERE event_id IN (SELECT value FROM json_each(?1))")
        .map_err(|e| format!("prepare threads: {e}"))?;
    let rows: Vec<(String, String, Option<String>)> = stmt
        .query_map([super::events::id_list_param(ids)], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(|e| format!("threads: {e}"))?
        .filter_map(Result::ok)
        .collect();
    Ok(crate::crypto::open_batch(|at_rest| {
        rows.into_iter().map(|(id, root, title)| (id, (root, title.map(|t| at_rest.open_or_keep(t))))).collect()
    }))
}

/// Puts the stored post or comment facts back on a message read from the database.
pub(super) fn apply(message: &mut Message, threads: &mut HashMap<String, (String, Option<String>)>) {
    if let Some((root, title)) = threads.remove(&message.id) {
        if root == message.id {
            message.title = title;
        } else {
            message.thread = Some(root);
        }
    }
}

/// One post as a forum feed lists it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct ForumPost {
    pub id: String,
    pub title: String,
    pub npub: Option<String>,
    pub mine: bool,
    /// Unix ms.
    pub at: u64,
    pub comments: u32,
    /// Unix ms of the newest comment, or the post's own time.
    pub last_at: u64,
    /// Who wrote the newest comment, or the post.
    pub last_npub: Option<String>,
    /// Distinct commenters, newest first, at most [`PARTICIPANTS`].
    pub participants: Vec<String>,
}

pub const PARTICIPANTS: usize = 3;

/// Every post this device holds in a channel, newest first, with its comments counted.
pub fn forum_posts(chat_identifier: &str) -> Result<Vec<ForumPost>, String> {
    let Ok(chat_id) = super::id_cache::get_chat_id_by_identifier(chat_identifier) else { return Ok(Vec::new()) };
    let conn = super::get_db_connection_guard_static()?;
    let bans = super::events::ban_param(&conn, chat_id);
    let filter = super::events::ban_filter_sql(2);
    let mut posts: Vec<ForumPost> = {
        let mut stmt = conn
            .prepare_cached(&format!(
                "SELECT t.event_id, t.title, events.npub, events.mine, events.created_at, events.tags \
                 FROM threads t JOIN events ON events.id = t.event_id \
                 WHERE t.chat_id = ?1 AND t.root = t.event_id AND instr(events.tags, '[\"unauthorized\"]') = 0{filter}"
            ))
            .map_err(|e| format!("prepare forum posts: {e}"))?;
        let rows: Vec<(String, Option<String>, Option<String>, bool, u64, String)> = stmt
            .query_map(rusqlite::params![chat_id, bans], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, i32>(3)? != 0, r.get::<_, i64>(4)? as u64, r.get(5)?))
            })
            .map_err(|e| format!("forum posts: {e}"))?
            .filter_map(Result::ok)
            .collect();
        crate::crypto::open_batch(|at_rest| {
            rows.into_iter()
                .filter_map(|(id, title, npub, mine, secs, tags)| {
                    let title = crate::community::forum::read_title(&at_rest.open_or_keep(title?))?;
                    let at = super::events::stored_at_ms(secs, &tags);
                    Some(ForumPost { id, title, last_npub: npub.clone(), npub, mine, at, last_at: at, ..Default::default() })
                })
                .collect()
        })
    };
    let index: HashMap<String, usize> = posts.iter().enumerate().map(|(i, p)| (p.id.clone(), i)).collect();
    let mut stmt = conn
        .prepare_cached(&format!(
            "SELECT t.root, events.npub, events.created_at, events.tags \
             FROM threads t JOIN events ON events.id = t.event_id \
             WHERE t.chat_id = ?1 AND t.root <> t.event_id AND instr(events.tags, '[\"unauthorized\"]') = 0{filter} \
             ORDER BY events.created_at DESC"
        ))
        .map_err(|e| format!("prepare forum comments: {e}"))?;
    let comments = stmt
        .query_map(rusqlite::params![chat_id, bans], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, i64>(2)? as u64, r.get::<_, String>(3)?))
        })
        .map_err(|e| format!("forum comments: {e}"))?;
    for (root, npub, secs, tags) in comments.filter_map(Result::ok) {
        let Some(post) = index.get(&root).map(|&i| &mut posts[i]) else { continue };
        post.comments += 1;
        let at = super::events::stored_at_ms(secs, &tags);
        if at > post.last_at {
            post.last_at = at;
            post.last_npub = npub.clone();
        }
        if let Some(npub) = npub {
            if post.participants.len() < PARTICIPANTS && !post.participants.contains(&npub) {
                post.participants.push(npub);
            }
        }
    }
    posts.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    Ok(posts)
}

/// A post's comments this device holds, oldest first.
pub async fn thread_messages(chat_identifier: &str, root: &str) -> Result<Vec<Message>, String> {
    let Ok(chat_id) = super::id_cache::get_chat_id_by_identifier(chat_identifier) else { return Ok(Vec::new()) };
    let events = {
        let conn = super::get_db_connection_guard_static()?;
        let bans = super::events::ban_param(&conn, chat_id);
        let filter = super::events::ban_filter_sql(3);
        let mut stmt = conn
            .prepare_cached(&format!(
                "SELECT events.id, events.kind, events.chat_id, events.user_id, events.content, events.tags, events.reference_id, \
                 events.created_at, events.received_at, events.mine, events.pending, events.failed, events.wrapper_event_id, \
                 events.npub, events.preview_metadata \
                 FROM threads t JOIN events ON events.id = t.event_id \
                 WHERE t.chat_id = ?1 AND t.root = ?2 AND t.event_id <> ?2{filter} \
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
    messages.sort_by_key(|m| m.at);
    Ok(messages)
}

#[cfg(test)]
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
        assert_eq!(posts.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["p_new", "p_old"], "posts only, newest first");
        let old = &posts[1];
        assert_eq!((old.title.as_str(), old.comments, old.last_at), ("Old post", 3, 5_000_007));
        assert_eq!(old.last_npub.as_deref(), Some("npub1carol"));
        assert_eq!(old.participants, ["npub1carol", "npub1dave"], "distinct, newest first");
        assert_eq!((posts[0].comments, posts[0].last_at), (0, 2_000_007));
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
    async fn a_title_is_never_left_in_the_plain_tags() {
        let (_tmp, _guard) = crate::db::community::test_db();
        save_message(CHAT, &post("p", 1_000, "npub1alice", "Secret plans")).await.unwrap();
        let conn = crate::db::get_db_connection_guard_static().unwrap();
        let tags: String = conn.query_row("SELECT tags FROM events WHERE id = 'p'", [], |r| r.get(0)).unwrap();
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
}

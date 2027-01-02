//! Attachments table operations.
//!
//! Attachments are normalized into one row per attachment (see migration 74), keyed to their event
//! (`ON DELETE CASCADE`) and indexed by content hash. This module is the single source of truth for
//! attachment persistence; the legacy `["attachments", …]` tag in `events.tags` is left in place on
//! pre-migration events as an untouched safety net but is never read.
//!
//! With Local Encryption on, the fields that open or describe a file (`key`, `nonce`, `name`,
//! `url`, `fallback_urls`, `img_meta`, `stream`) are sealed at rest; an empty one stays empty so `<> ''`
//! still means "unset". `hash` stays readable: dedup and file sharing look rows up by it.

use std::collections::HashMap;
use super::pack::Packed;

use crate::types::Attachment;

const SELECT_COLS: &str = "event_id, att_index, hash, key, nonce, extension, name, url, \
    path, size, img_meta, downloaded, webxdc_topic, group_id, original_hash, fallback_urls, verified, stream";

/// Rebuild `(event_id, Attachment)` from a row selecting `SELECT_COLS`. `downloading` is transient
/// runtime state and is never persisted (always false on load).
fn row_to_attachment(row: &rusqlite::Row, at_rest: &mut crate::crypto::AtRestOpener) -> rusqlite::Result<(String, Attachment)> {
    let text = |i: usize| row.get::<_, Packed>(i).map(|p| p.0);
    let maybe = |i: usize| Ok::<_, rusqlite::Error>(row.get::<_, Option<Packed>>(i)?.map(|p| p.0));
    let event_id = text(0)?;
    let id = text(2)?;
    // Held or kept right now: worked out on every read, never stored.
    let resident = crate::simd::hex::hex_to_bytes_32_checked(&id).is_some_and(|h| crate::media::resident(&h));
    let img_meta_json = maybe(10)?;
    let mut open = |i: usize| -> rusqlite::Result<String> { Ok(at_rest.open_or_keep(text(i)?)) };
    let att = Attachment {
        id,
        key: open(3)?,
        nonce: open(4)?,
        extension: row.get(5)?,
        name: open(6)?,
        url: open(7)?,
        path: row.get(8)?,
        size: row.get::<_, i64>(9)? as u64,
        img_meta: img_meta_json.and_then(|j| serde_json::from_str(&at_rest.open_or_keep(j)).ok()),
        downloading: false,
        downloaded: row.get::<_, i64>(11)? != 0,
        webxdc_topic: row.get(12)?,
        group_id: row.get(13)?,
        original_hash: maybe(14)?,
        fallback_urls: at_rest
            .open_or_keep(text(15)?)
            .split_whitespace()
            .map(|s| s.to_string())
            .collect(),
        verified: row.get::<_, i64>(16)? != 0,
        resident,
        stream: maybe(17)?.map(|s| at_rest.open_or_keep(s)).filter(|s| !s.is_empty()),
    };
    Ok((event_id, att))
}

/// Upsert a message's attachment rows onto the given connection or transaction, so `save_message`
/// can commit them ATOMICALLY with the event row (an event + no attachments would render as a broken
/// file message with no fallback). Upserts on `(event_id, att_index)`. The mutable local state is
/// handled so a re-save never regresses a completed download: `downloaded` and `verified` are
/// MONOTONIC (`MAX(existing, incoming)`), and `hash`/`path` only take the incoming values when the
/// incoming carries a completed download (`downloaded=1`) — the nonce→content-hash rewrite the
/// download path performs. A proven blob (`verified=1`) also takes the incoming `hash`. So a relay re-delivery (downloaded=0) preserves the downloaded file, its content-hash
/// key, and its path; a completed download persists all three in one pass. Explicit un-download goes
/// through `clear_attachment_download`, never here. Sealed with the caller's sealer, inside its
/// at-rest ticket.
pub fn insert_attachment_rows(
    conn: &rusqlite::Connection,
    event_id: &str,
    attachments: &[Attachment],
    seal: &mut crate::crypto::AtRestSealer,
) -> Result<(), String> {
    if attachments.is_empty() {
        return Ok(());
    }
    // prepare_cached: the statement survives on the connection across calls (and transactions),
    // so bulk-sync batches don't re-parse the SQL per message.
    let mut stmt = conn.prepare_cached(
        "INSERT INTO attachments (event_id, att_index, hash, key, nonce, extension, name, url, \
         path, size, img_meta, downloaded, webxdc_topic, group_id, original_hash, fallback_urls, verified, stream) \
         VALUES (pack(?1),?2,pack(?3),pack(?4),pack(?5),?6,pack(?7),pack(?8),?9,?10,pack(?11),?12,?13,?14,pack(?15),pack(?16),?17,pack(?18)) \
         ON CONFLICT(event_id, att_index) DO UPDATE SET \
            key=excluded.key, nonce=excluded.nonce, extension=excluded.extension, \
            name=excluded.name, url=excluded.url, size=excluded.size, img_meta=excluded.img_meta, \
            webxdc_topic=excluded.webxdc_topic, group_id=excluded.group_id, \
            original_hash=excluded.original_hash, \
            stream=COALESCE(excluded.stream, stream), \
            fallback_urls=CASE WHEN excluded.fallback_urls='' THEN fallback_urls ELSE excluded.fallback_urls END, \
            downloaded=MAX(downloaded, excluded.downloaded), \
            verified=MAX(verified, excluded.verified), \
            hash=CASE WHEN excluded.downloaded=1 OR excluded.verified=1 THEN excluded.hash ELSE hash END, \
            path=CASE WHEN excluded.downloaded=1 THEN excluded.path ELSE path END",
    ).map_err(|e| format!("prepare insert attachment: {e}"))?;
    for (i, a) in attachments.iter().enumerate() {
        let img_meta_json = a.img_meta.as_ref().and_then(|m| serde_json::to_string(m).ok());
        stmt.execute(
            rusqlite::params![
                event_id, i as i64, a.id, seal.seal_set(&a.key)?, seal.seal_set(&a.nonce)?, a.extension,
                seal.seal_set(&a.name)?, seal.seal_set(&a.url)?, a.path, a.size as i64,
                img_meta_json.as_deref().map(|j| seal.seal(j)).transpose()?, a.downloaded as i64,
                a.webxdc_topic, a.group_id, a.original_hash,
                seal.seal_set(&a.fallback_urls.join(" "))?, a.verified as i64,
                a.stream.as_deref().map(|s| seal.seal(s)).transpose()?,
            ],
        ).map_err(|e| format!("insert attachment: {e}"))?;
    }
    Ok(())
}

/// Attachments for a set of events, `event_id → Vec<Attachment>` ordered by `att_index`. Batched
/// (one `IN (…)` query) for a message window, mirroring the reactions/edits loaders.
pub fn get_attachments_for_events(event_ids: &[String]) -> Result<HashMap<String, Vec<Attachment>>, String> {
    let mut out: HashMap<String, Vec<Attachment>> = HashMap::new();
    if event_ids.is_empty() {
        return Ok(out);
    }
    let conn = super::get_db_connection_guard_static()?;
    let sql = format!(
        "SELECT {SELECT_COLS} FROM attachments WHERE event_id IN (SELECT pack(value) FROM json_each(?1)) ORDER BY event_id, att_index"
    );
    let mut stmt = conn.prepare_cached(&sql).map_err(|e| format!("prepare get_attachments: {e}"))?;
    crate::crypto::open_batch(|at_rest| {
        let rows = stmt
            .query_map([super::events::id_list_param(event_ids)], |row| row_to_attachment(row, at_rest))
            .map_err(|e| format!("query get_attachments: {e}"))?;
        for r in rows.flatten() {
            out.entry(r.0).or_default().push(r.1);
        }
        Ok(out)
    })
}

/// Attachments for a single event, ordered by `att_index`.
pub fn get_attachments_for_event(event_id: &str) -> Result<Vec<Attachment>, String> {
    let map = get_attachments_for_events(std::slice::from_ref(&event_id.to_string()))?;
    Ok(map.into_values().next().unwrap_or_default())
}

/// The Mini App message carrying `topic` in one chat: `(event id, attachment)`.
/// Scoped to the chat because a topic is only a session id there; anyone can
/// paste the same topic onto an app sent from elsewhere.
pub fn find_by_webxdc_topic_in(chat_identifier: &str, topic: &str) -> Result<Option<(String, Attachment)>, String> {
    let Ok(chat) = super::id_cache::get_chat_id_by_identifier(chat_identifier) else { return Ok(None) };
    let conn = super::get_db_connection_guard_static()?;
    let cols = SELECT_COLS.split(", ").map(|c| format!("a.{}", c.trim())).collect::<Vec<_>>().join(", ");
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {cols} FROM attachments a JOIN events e ON e.id = a.event_id \
             WHERE a.webxdc_topic = ?1 AND e.chat_id = ?2 ORDER BY e.created_at ASC LIMIT 1"
        ))
        .map_err(|e| format!("prepare topic lookup: {e}"))?;
    let mut rows = stmt.query(rusqlite::params![topic, chat]).map_err(|e| format!("topic lookup: {e}"))?;
    match rows.next().map_err(|e| format!("topic lookup: {e}"))? {
        Some(row) => crate::crypto::open_batch(|at_rest| row_to_attachment(row, at_rest))
            .map(Some)
            .map_err(|e| format!("topic row: {e}")),
        None => Ok(None),
    }
}

/// The message carrying an attachment with this content hash, newest first.
///
/// One blob can ride many messages (a forward, a re-post, forty accounts in a
/// raid posting the same image), so this answers "where did I see this?" rather
/// than "which message is it". `Attachment.id` IS the content hash, so a
/// citation's `content_hash` and an attachment's id are the same key.
pub fn events_with_attachment_hash(hash: &str) -> Result<Vec<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare(
            // rowid completes the order: forty accounts posting one image inside
            // a second is exactly this query's interesting case, and created_at
            // alone leaves that cluster in whatever order SQLite fancies.
            "SELECT unpack(a.event_id) FROM attachments a JOIN events e ON e.id = a.event_id \
             WHERE a.hash = pack(?1) ORDER BY e.created_at DESC, e.received_at DESC, e.rowid DESC",
        )
        .map_err(|e| format!("prepare events_with_attachment_hash: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params![hash], |r| r.get::<_, String>(0))
        .map_err(|e| format!("query events_with_attachment_hash: {e}"))?;
    Ok(rows.flatten().collect())
}

/// Where a file with this content hash was shared, newest first: (message id, chat identifier,
/// a DM's npub, a group's or a channel's id).
pub fn chats_with_attachment_hash(hash: &str) -> Result<Vec<(String, String)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare(
            "SELECT unpack(a.event_id), show(c.chat_identifier) FROM attachments a JOIN events e ON e.id = a.event_id \
             JOIN chats c ON c.id = e.chat_id \
             WHERE a.hash = pack(?1) ORDER BY e.created_at DESC, e.received_at DESC, e.rowid DESC LIMIT 64",
        )
        .map_err(|e| format!("prepare chats_with_attachment_hash: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params![hash], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| format!("query chats_with_attachment_hash: {e}"))?;
    Ok(rows.flatten().collect())
}

/// Flip one attachment's downloaded state — a single-row UPDATE keyed by (event_id, content hash),
/// replacing the old read-modify-write of the whole tags blob.
pub fn set_attachment_downloaded(event_id: &str, hash: &str, downloaded: bool, path: &str) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "UPDATE attachments SET downloaded=?1, path=?2 WHERE event_id=pack(?3) AND hash=pack(?4)",
        rusqlite::params![downloaded as i64, path, event_id, hash],
    ).map_err(|e| format!("set_attachment_downloaded: {e}"))?;
    Ok(())
}

/// Record the size of an attachment that arrived without one.
pub fn set_attachment_size(event_id: &str, hash: &str, size: u64) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "UPDATE attachments SET size=?1 WHERE event_id=pack(?2) AND hash=pack(?3) AND size=0",
        rusqlite::params![size as i64, event_id, hash],
    ).map_err(|e| format!("set_attachment_size: {e}"))?;
    Ok(())
}

/// Mark every OTHER attachment sharing this content hash as downloaded to the same path — the
/// download-sharing dedup, now an indexed `WHERE hash = ?` instead of a `LIKE '%hash%'` table scan.
/// Returns the affected event ids so the caller can reconcile in-memory STATE.
pub fn backfill_downloaded_by_hash(hash: &str, path: &str, exclude_event_id: &str) -> Result<Vec<String>, String> {
    let conn = super::get_write_connection_guard_static()?;
    let affected: Vec<String> = {
        let mut stmt = conn.prepare(
            "SELECT DISTINCT unpack(event_id) FROM attachments WHERE hash=pack(?1) AND event_id!=pack(?2) AND downloaded=0"
        ).map_err(|e| format!("prepare backfill_by_hash: {e}"))?;
        let rows = stmt.query_map(rusqlite::params![hash, exclude_event_id], |r| r.get::<_, String>(0))
            .map_err(|e| format!("query backfill_by_hash: {e}"))?;
        rows.flatten().collect()
    };
    conn.execute(
        "UPDATE attachments SET downloaded=1, path=?1 WHERE hash=pack(?2) AND event_id!=pack(?3) AND downloaded=0",
        rusqlite::params![path, hash, exclude_event_id],
    ).map_err(|e| format!("backfill_by_hash update: {e}"))?;
    Ok(affected)
}

/// A downloaded attachment's on-disk path, for the integrity sweep. Returns (event_id, hash, path)
/// for every attachment claiming `downloaded=1`; an empty path is a copy kept in the media store.
/// An indexed read, no per-event JSON parse.
pub fn downloaded_attachment_paths() -> Result<Vec<(String, String, String)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn.prepare(
        "SELECT unpack(event_id), unpack(hash), path FROM attachments WHERE downloaded=1"
    ).map_err(|e| format!("prepare downloaded_paths: {e}"))?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(|e| format!("query downloaded_paths: {e}"))?;
    Ok(rows.flatten().collect())
}

/// Attachments of `hash` whose only copy was the one the store kept are no longer downloaded.
pub fn clear_kept(hash: &str) -> Result<usize, String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute("UPDATE attachments SET downloaded=0 WHERE hash=pack(?1) AND downloaded=1 AND path=''", [hash])
        .map_err(|e| format!("clear kept: {e}"))
}

/// Rows that name a file without marking it downloaded: (row id, hash, path, size).
pub fn unmarked_downloads() -> Result<Vec<(i64, String, String, u64)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare("SELECT id, unpack(hash), path, size FROM attachments WHERE downloaded=0 AND path!=''")
        .map_err(|e| format!("prepare unmarked_downloads: {e}"))?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)? as u64)))
        .map_err(|e| format!("query unmarked_downloads: {e}"))?;
    Ok(rows.flatten().collect())
}

/// Mark row `id` downloaded while it still names `path`; false if it changed meanwhile.
pub fn mark_downloaded(id: i64, path: &str) -> Result<bool, String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute("UPDATE attachments SET downloaded=1 WHERE id=?1 AND downloaded=0 AND path=?2", rusqlite::params![id, path])
        .map(|n| n == 1)
        .map_err(|e| format!("mark_downloaded: {e}"))
}

/// Downloads still shown from a file of their own: (hash, path, extension), one row per pair.
pub fn downloads_on_disk() -> Result<Vec<(String, String, String)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare("SELECT unpack(hash), path, MAX(extension) FROM attachments WHERE downloaded=1 AND path!='' GROUP BY hash, path")
        .map_err(|e| format!("prepare downloads_on_disk: {e}"))?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(|e| format!("query downloads_on_disk: {e}"))?;
    Ok(rows.flatten().collect())
}

/// A file is leaving, under every name rows give it: rows of `hash` show the store's copy, and
/// any claiming other bytes there are no longer downloaded. Returns the events touched.
pub fn move_to_store(hash: &str, paths: &[&str]) -> Result<Vec<String>, String> {
    let conn = super::get_write_connection_guard_static()?;
    // Immediate: a read-first transaction can't always become a write once another has written.
    let tx = rusqlite::Transaction::new_unchecked(&conn, rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| format!("move_to_store: {e}"))?;
    // A Mini App opened from that file opens from the kept copy now.
    let held = crate::media::MediaRef::held(&crate::simd::hex::hex_to_bytes_32(hash));
    let mut events = Vec::new();
    for path in paths {
        events.extend(events_at_path(&tx, path)?);
        tx.execute("UPDATE attachments SET path='' WHERE path=?1 AND hash=pack(?2)", [path, hash])
            .map_err(|e| format!("move_to_store: {e}"))?;
        tx.execute("UPDATE attachments SET downloaded=0, path='' WHERE path=?1", [path])
            .map_err(|e| format!("move_to_store: {e}"))?;
        tx.execute("UPDATE miniapps_history SET attachment_ref=?2 WHERE attachment_ref=?1", [path, held.as_str()])
            .map_err(|e| format!("move_to_store: {e}"))?;
        tx.execute("UPDATE miniapps_history SET src_url=?2 WHERE src_url=?1", [path, held.as_str()])
            .map_err(|e| format!("move_to_store: {e}"))?;
    }
    tx.commit().map_err(|e| format!("move_to_store: {e}"))?;
    events.sort();
    events.dedup();
    Ok(events)
}

/// Rows shown from the store's copy of `hash` show the plain file at `path` instead. Returns the
/// events touched.
pub fn out_of_store(hash: &str, path: &str) -> Result<Vec<String>, String> {
    let conn = super::get_write_connection_guard_static()?;
    let tx = rusqlite::Transaction::new_unchecked(&conn, rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| format!("out_of_store: {e}"))?;
    let events: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT DISTINCT unpack(event_id) FROM attachments WHERE hash=pack(?1) AND path='' AND downloaded=1")
            .map_err(|e| format!("out_of_store: {e}"))?;
        let rows = stmt.query_map([hash], |r| r.get::<_, String>(0)).map_err(|e| format!("out_of_store: {e}"))?;
        rows.flatten().collect()
    };
    tx.execute("UPDATE attachments SET path=?2 WHERE hash=pack(?1) AND path='' AND downloaded=1", [hash, path])
        .map_err(|e| format!("out_of_store: {e}"))?;
    let held = crate::media::MediaRef::held(&crate::simd::hex::hex_to_bytes_32(hash));
    tx.execute("UPDATE miniapps_history SET attachment_ref=?2 WHERE attachment_ref=?1", [held.as_str(), path])
        .map_err(|e| format!("out_of_store: {e}"))?;
    tx.execute("UPDATE miniapps_history SET src_url=?2 WHERE src_url=?1", [held.as_str(), path])
        .map_err(|e| format!("out_of_store: {e}"))?;
    tx.commit().map_err(|e| format!("out_of_store: {e}"))?;
    Ok(events)
}

/// Each kept file with the name and extension one of its messages gave it.
pub fn kept_names() -> Result<Vec<([u8; 32], String, String)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare(
            "SELECT unpack(a.hash), unpack(a.name), a.extension FROM attachments a JOIN media_store m ON m.hash = unpack(a.hash) \
             WHERE a.path='' AND a.downloaded=1 ORDER BY a.hash",
        )
        .map_err(|e| format!("kept_names: {e}"))?;
    crate::crypto::open_batch(|at_rest| {
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
            .map_err(|e| format!("kept_names: {e}"))?;
        let mut out: Vec<([u8; 32], String, String)> = Vec::new();
        for (hash, name, extension) in rows.flatten() {
            let Some(hash) = crate::simd::hex::hex_to_bytes_32_checked(&hash) else { continue };
            let name = at_rest.open_or_keep(name);
            match out.last_mut() {
                Some(last) if last.0 == hash => {
                    if last.1.is_empty() {
                        last.1 = name;
                    }
                }
                _ => out.push((hash, name, extension)),
            }
        }
        Ok(out)
    })
}

/// A file this account no longer shows, under every name rows give it. Returns the events touched.
pub fn let_go(paths: &[&str]) -> Result<Vec<String>, String> {
    let conn = super::get_write_connection_guard_static()?;
    let tx = rusqlite::Transaction::new_unchecked(&conn, rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| format!("let_go: {e}"))?;
    let mut events = Vec::new();
    for path in paths {
        events.extend(events_at_path(&tx, path)?);
        tx.execute("UPDATE attachments SET downloaded=0, path='' WHERE path=?1", [path])
            .map_err(|e| format!("let_go: {e}"))?;
    }
    tx.commit().map_err(|e| format!("let_go: {e}"))?;
    events.sort();
    events.dedup();
    Ok(events)
}

/// Whether anything this account keeps still opens `path`.
pub fn names_path(path: &str) -> Result<bool, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM attachments WHERE path=?1)
             OR EXISTS(SELECT 1 FROM miniapps_history WHERE attachment_ref=?1 OR src_url=?1)",
        [path],
        |r| r.get(0),
    )
    .map_err(|e| format!("names_path: {e}"))
}

/// Rows of `hash` at `path` show the store's copy, and the file stays: it holds other bytes now.
/// Returns the events touched.
pub fn keep_at_store(hash: &str, path: &str) -> Result<Vec<String>, String> {
    let conn = super::get_write_connection_guard_static()?;
    let events = events_at_path(&conn, path)?;
    conn.execute("UPDATE attachments SET path='' WHERE path=?1 AND hash=pack(?2)", [path, hash])
        .map_err(|e| format!("keep_at_store: {e}"))?;
    Ok(events)
}

/// Rows of `hash` stop showing `path`, which holds other bytes. Returns the events touched.
pub fn forget_path(hash: &str, path: &str) -> Result<Vec<String>, String> {
    let conn = super::get_write_connection_guard_static()?;
    let events = events_at_path(&conn, path)?;
    conn.execute("UPDATE attachments SET downloaded=0, path='' WHERE path=?1 AND hash=pack(?2)", [path, hash])
        .map_err(|e| format!("forget_path: {e}"))?;
    Ok(events)
}

fn events_at_path(conn: &rusqlite::Connection, path: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare("SELECT DISTINCT unpack(event_id) FROM attachments WHERE path=?1")
        .map_err(|e| format!("prepare events_at_path: {e}"))?;
    let rows = stmt.query_map([path], |r| r.get::<_, String>(0)).map_err(|e| format!("query events_at_path: {e}"))?;
    Ok(rows.flatten().collect())
}

/// Mark an attachment not-downloaded (its file went missing). Clears the path.
pub fn clear_attachment_download(event_id: &str, hash: &str) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "UPDATE attachments SET downloaded=0, path='' WHERE event_id=pack(?1) AND hash=pack(?2)",
        rusqlite::params![event_id, hash],
    ).map_err(|e| format!("clear_attachment_download: {e}"))?;
    Ok(())
}

/// Repoint downloaded-file paths from old download directories to a new one (Android download-dir
/// migration). For each downloaded attachment whose path starts with an old prefix: move it to
/// `new_dir/<filename>` if that exists, else mark it not-downloaded. Returns the affected event ids.
pub fn rewrite_downloaded_paths(old_prefixes: &[String], new_dir: &std::path::Path) -> Result<Vec<String>, String> {
    let conn = super::get_write_connection_guard_static()?;
    let rows: Vec<(i64, String, String)> = {
        let mut stmt = conn.prepare("SELECT id, unpack(event_id), path FROM attachments WHERE downloaded=1 AND path!=''")
            .map_err(|e| format!("prepare rewrite_paths: {e}"))?;
        let mapped = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
            .map_err(|e| format!("query rewrite_paths: {e}"))?;
        mapped.flatten().collect()
    };
    let mut affected = Vec::new();
    for (rowid, event_id, path) in rows {
        if !old_prefixes.iter().any(|p| path.starts_with(p.as_str())) {
            continue;
        }
        let Some(name) = std::path::Path::new(&path).file_name() else { continue };
        let new_path = new_dir.join(name);
        let res = if new_path.exists() {
            conn.execute("UPDATE attachments SET path=?1 WHERE id=?2",
                rusqlite::params![new_path.to_string_lossy().to_string(), rowid])
        } else {
            conn.execute("UPDATE attachments SET downloaded=0, path='' WHERE id=?1", rusqlite::params![rowid])
        };
        if res.is_ok() {
            affected.push(event_id);
        }
    }
    Ok(affected)
}

/// A prior upload of this exact plaintext, reusable by reference: the blob is
/// already on a Blossom server and `key`/`nonce` decrypt it.
#[derive(Debug, Clone)]
pub struct ReusableUpload {
    pub url: String,
    pub key: String,
    pub nonce: String,
    pub size: u64,
    /// Whether the event that carried it was ours — a foreign blob's lifetime
    /// belongs to its uploader, so a reuse of it wants a background mirror.
    pub mine: bool,
}

/// The verified on-disk copy of a claimed attachment, if any: the store's (an empty path), else
/// the ledger's recorded paths for the hash plus the download dir under the
/// wire name, size-gated cheaply (wire size is ciphertext length, 16 AES-GCM
/// bytes over the plaintext), then content-hashed on the blocking pool. The
/// claim is never trusted without the hash passing — same bar as a download.
pub async fn verify_local_copy(att: &crate::types::Attachment) -> Option<String> {
    let expected = att.id.clone();
    // The store keeps only bytes proven to hash to their key.
    if crate::simd::hex::hex_to_bytes_32_checked(&expected).is_some_and(|h| crate::media::store::holds(&h)) {
        return Some(String::new());
    }
    let mut candidates: Vec<std::path::PathBuf> = downloaded_paths_by_hash(&expected)
        .unwrap_or_default()
        .into_iter()
        .map(Into::into)
        .collect();
    if !att.name.is_empty() {
        candidates.push(crate::db::get_download_dir().join(&att.name));
    }
    let size = att.size;
    #[cfg(target_arch = "wasm32")]
    {
        for p in candidates {
            let Some(len) = crate::webfiles::size(&p).await else { continue };
            if size != 0 && len != size && len + 16 != size {
                continue;
            }
            if let Ok(bytes) = crate::webfiles::read(&p).await {
                if crate::crypto::sha256_hex(&bytes) == expected {
                    return Some(p.to_string_lossy().to_string());
                }
            }
        }
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        candidates.retain(|p| match std::fs::metadata(p) {
            Ok(m) => size == 0 || m.len() == size || m.len() + 16 == size,
            Err(_) => false,
        });
        if candidates.is_empty() {
            return None;
        }
        crate::rt::spawn_blocking(move || {
            candidates.into_iter().find_map(|p| {
                let bytes = std::fs::read(&p).ok()?;
                (crate::crypto::sha256_hex(&bytes) == expected)
                    .then(|| p.to_string_lossy().to_string())
            })
        })
        .await
        .ok()
        .flatten()
    }
}

/// Run [`verify_local_copy`] over a message's undownloaded attachments,
/// converting verified claims in place. No-op for messages whose files are
/// unknown (indexed probe misses) or already resident.
///
/// `chat_hint` also patches the already-ingested STATE copy (community folds
/// put the message into STATE before this can run); pass `None` when the
/// verified copy is the one still headed for STATE.
pub async fn verify_message_attachments(msg: &mut crate::types::Message, chat_hint: Option<&str>) {
    let mut converted: Vec<(String, String)> = Vec::new();
    for att in &mut msg.attachments {
        if !att.downloaded {
            if let Some(path) = verify_local_copy(att).await {
                att.downloaded = true;
                att.path = path.clone();
                converted.push((att.id.clone(), path));
            }
        }
    }
    if let Some(chat) = chat_hint {
        if !converted.is_empty() {
            let mut state = crate::state::STATE.lock().await;
            for (att_id, path) in converted {
                state.update_attachment(chat, &msg.id, &att_id, |a| {
                    a.set_downloaded(true);
                    a.set_path(path);
                });
            }
        }
    }
}

/// Paths where these bytes already landed: every `downloaded=1` row for the
/// hash, wherever the file was saved (collision suffixes included — the name
/// on the message says nothing about the name on disk). Rows are CLAIMS: the
/// caller must hash-verify a path before treating it as the content.
pub fn downloaded_paths_by_hash(hash: &str) -> Result<Vec<String>, String> {
    let conn = crate::db::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare("SELECT DISTINCT path FROM attachments WHERE hash = pack(?1) AND downloaded = 1 AND path != ''")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([hash], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(rows)
}

/// The smart-forward ledger read: has this exact plaintext (by SHA-256) ever
/// crossed this account with a decryptable blob behind it?
///
/// `verified = 1` is the trust gate: only a download that opened THIS row's blob
/// with its key, or our own send, sets it. `downloaded` is no proof: a local file
/// matching a sender's claimed hash sets it, with that sender's url and key on the
/// row. Own uploads win the ordering: their blobs live on our servers under our
/// delete authority.
pub fn find_reusable_by_hash(hash: &str) -> Result<Option<ReusableUpload>, String> {
    if hash.is_empty() {
        return Ok(None);
    }
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare(
            "SELECT unpack(a.url), unpack(a.key), unpack(a.nonce), a.size, COALESCE(e.mine, 0)
             FROM attachments a JOIN events e ON e.id = a.event_id
             WHERE a.hash = pack(?1) AND a.url <> '' AND a.key <> '' AND a.nonce <> '' AND a.verified = 1
             ORDER BY COALESCE(e.mine, 0) DESC, a.id DESC LIMIT 1",
        )
        .map_err(|e| format!("find_reusable_by_hash prepare: {e}"))?;
    // A row that won't open would hand a forward its ciphertext as the file reference.
    let row = crate::crypto::open_batch(|at_rest| {
        let (url, key, nonce, size, mine) = stmt
            .query_row(rusqlite::params![hash], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(4)?))
            })
            .ok()?;
        Some(ReusableUpload {
            url: at_rest.open(url).ok()?,
            key: at_rest.open(key).ok()?,
            nonce: at_rest.open(nonce).ok()?,
            size: size as u64,
            mine: mine != 0,
        })
    });
    Ok(row)
}

/// Of `urls`, the ones NO other event's attachment still points at — the only
/// ones a delete may scrub from Blossom. One blob can back many messages
/// (smart-forward), and the shared copy must outlive every send but the last.
/// DB-backed on purpose: the in-memory STATE windows to recent messages, so a
/// reference in an older message is invisible there. Sealed URLs can't be
/// matched in SQL, so every other row's URL is opened and compared here.
pub fn urls_unreferenced_elsewhere(urls: &[String], excluding_event_id: &str) -> Result<Vec<String>, String> {
    if urls.is_empty() {
        return Ok(Vec::new());
    }
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare("SELECT unpack(url), unpack(fallback_urls) FROM attachments WHERE (url <> '' OR fallback_urls <> '') AND event_id <> pack(?1)")
        .map_err(|e| format!("urls_unreferenced prepare: {e}"))?;
    // A URL that won't open could be any of them, so it refuses the whole scrub.
    let referenced: std::collections::HashSet<String> = crate::crypto::open_batch(|at_rest| {
        let mut rows = stmt.query([excluding_event_id]).map_err(|e| format!("urls_unreferenced query: {e}"))?;
        let mut set = std::collections::HashSet::new();
        while let Some(row) = rows.next().map_err(|e| format!("urls_unreferenced row: {e}"))? {
            for i in 0..2 {
                let field: String = row.get(i).map_err(|e| format!("urls_unreferenced row: {e}"))?;
                if field.is_empty() {
                    continue;
                }
                let opened = at_rest
                    .open(field)
                    .map_err(|_| "An attachment URL could not be opened, so nothing was scrubbed".to_string())?;
                set.extend(opened.split_whitespace().map(str::to_string));
            }
        }
        Ok::<_, String>(set)
    })?;
    Ok(urls.iter().filter(|u| !referenced.contains(*u)).cloned().collect())
}

/// Whether any OTHER event's attachment shares this plaintext hash — the local
/// file half of the same refcount: the decrypted file on disk serves every
/// message that names its hash, windowed out of memory or not.
pub fn hash_referenced_elsewhere(hash: &str, excluding_event_id: &str) -> Result<bool, String> {
    if hash.is_empty() {
        return Ok(false);
    }
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare("SELECT 1 FROM attachments WHERE hash = pack(?1) AND event_id <> pack(?2) LIMIT 1")
        .map_err(|e| format!("hash_referenced prepare: {e}"))?;
    stmt.exists(rusqlite::params![hash, excluding_event_id])
        .map_err(|e| format!("hash_referenced query: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Attachment, Message};

    static TEST_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(74000);

    fn make_test_npub(n: u32) -> String {
        const BECH32: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
        let mut payload = vec![b'q'; 58];
        let mut x = n as u64;
        let mut i = 58;
        while x > 0 && i > 0 {
            i -= 1;
            payload[i] = BECH32[(x as usize) % 32];
            x /= 32;
        }
        format!("npub1{}", std::str::from_utf8(&payload).unwrap())
    }

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let tmp = tempfile::tempdir().unwrap();
        let n = TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let account = make_test_npub(n);
        std::fs::create_dir_all(tmp.path().join(&account)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        (tmp, guard)
    }

    /// A row as a real download leaves it: `downloaded` rows opened their own blob.
    fn att(hash: &str, url: &str, keyed: bool, downloaded: bool) -> Attachment {
        Attachment {
            id: hash.to_string(),
            key: if keyed { "k".into() } else { String::new() },
            nonce: if keyed { "n".into() } else { String::new() },
            url: url.to_string(),
            size: 42,
            downloaded,
            verified: downloaded,
            ..Default::default()
        }
    }

    async fn save(chat: &str, event_id: &str, mine: bool, a: Attachment) {
        let msg = Message {
            id: event_id.to_string(),
            content: String::new(),
            mine,
            at: 1_000_000,
            attachments: vec![a],
            ..Default::default()
        };
        crate::db::events::save_message(chat, &msg).await.unwrap();
    }

    /// A realtime topic resolves to the one Mini App message that carries it,
    /// and to the chat it was shared in: a session is only that chat's.
    #[tokio::test]
    async fn a_topic_resolves_to_its_app_message_only_within_its_chat() {
        let (_tmp, _guard) = init_test_db();
        let mut game = att("HG", "https://b.example/g", true, true);
        game.extension = "xdc".into();
        game.webxdc_topic = Some("TOPICA".into());
        save("npub1chatq", "evt_game", false, game).await;
        save("npub1chatq", "evt_photo", false, att("HP", "https://b.example/p", true, true)).await;

        let (event_id, found) = find_by_webxdc_topic_in("npub1chatq", "TOPICA").unwrap().expect("the topic's message");
        assert_eq!(event_id, "evt_game");
        assert_eq!(found.id, "HG");
        assert!(find_by_webxdc_topic_in("npub1chatq", "TOPICB").unwrap().is_none());
        // The same topic pasted onto an app in another chat is not this session.
        let mut copy = att("HG", "https://b.example/g2", true, true);
        copy.extension = "xdc".into();
        copy.webxdc_topic = Some("TOPICA".into());
        save("npub1stranger", "evt_copy", false, copy).await;
        assert_eq!(find_by_webxdc_topic_in("npub1chatq", "TOPICA").unwrap().unwrap().0, "evt_game");
        assert_eq!(find_by_webxdc_topic_in("npub1stranger", "TOPICA").unwrap().unwrap().0, "evt_copy");
        assert!(find_by_webxdc_topic_in("npub1nobody", "TOPICA").unwrap().is_none());
    }

    /// The smart-forward ledger: a verified prior send/download of the same
    /// plaintext is reusable, our own upload wins over a foreign one, and a
    /// row that never proved itself (undownloaded, or keyless) never qualifies.
    #[tokio::test]
    async fn the_ledger_finds_a_prior_upload_and_prefers_our_own() {
        let (_tmp, _guard) = init_test_db();
        save("chat_a", "evt_foreign", false, att("H1", "https://b.example/foreign", true, true)).await;
        save("chat_b", "evt_mine", true, att("H1", "https://b.example/mine", true, true)).await;
        save("chat_c", "evt_unverified", false, att("H2", "https://b.example/x", true, false)).await;
        save("chat_d", "evt_keyless", true, att("H3", "https://b.example/y", false, true)).await;

        let hit = find_reusable_by_hash("H1").unwrap().expect("H1 is reusable");
        assert_eq!(hit.url, "https://b.example/mine", "own upload preferred");
        assert!(hit.mine);
        assert_eq!(hit.key, "k");
        assert_eq!(hit.size, 42);

        assert!(find_reusable_by_hash("H2").unwrap().is_none(), "unverified rows never qualify");
        assert!(find_reusable_by_hash("H3").unwrap().is_none(), "keyless rows never qualify");
        assert!(find_reusable_by_hash("H9").unwrap().is_none());
    }

    /// A local file that matches a sender's claimed hash marks their row downloaded, but
    /// their url and key were never opened: the forward must take the proven blob, and a
    /// re-delivery must not unprove it.
    #[tokio::test]
    async fn a_claim_matched_by_a_local_file_never_lends_its_blob_to_a_forward() {
        let (_tmp, _guard) = init_test_db();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("photo.jpg");
        std::fs::write(&file, b"a photo we really hold").unwrap();
        let hash = crate::crypto::sha256_hex(b"a photo we really hold");

        let mut honest = att(&hash, "https://b.example/honest", true, true);
        honest.path = file.to_string_lossy().to_string();
        save("chat_a", "evt_honest", false, honest.clone()).await;

        let mut claim = att(&hash, "https://evil.example/other", true, false);
        claim.key = "attacker".into();
        claim.size = b"a photo we really hold".len() as u64 + 16;
        let mut msg = Message {
            id: "evt_claim".into(), content: String::new(), at: 2_000_000,
            attachments: vec![claim], ..Default::default()
        };
        verify_message_attachments(&mut msg, None).await;
        assert!(msg.attachments[0].downloaded, "the local file still renders for the claim");
        crate::db::events::save_message("chat_b", &msg).await.unwrap();

        let stored = get_attachments_for_event("evt_claim").unwrap();
        assert!(stored[0].downloaded && !stored[0].verified, "matched, never proven");
        let hit = find_reusable_by_hash(&hash).unwrap().expect("the honest blob is reusable");
        assert_eq!(hit.url, "https://b.example/honest", "the newer, unproven claim never wins");

        honest.verified = false;
        honest.downloaded = false;
        save("chat_a", "evt_honest", false, honest).await;
        assert!(get_attachments_for_event("evt_honest").unwrap()[0].verified, "proof survives a re-delivery");
    }

    /// A re-received file must resolve to the copy already on disk, wherever
    /// it landed — the ledger's path, not the message's display name, is the
    /// authority. Undownloaded and pathless rows stay invisible.
    #[tokio::test]
    async fn the_ledger_knows_where_the_bytes_already_landed() {
        let (_tmp, _guard) = init_test_db();
        let mut on_disk = att("HP", "https://b.example/p", true, true);
        on_disk.path = "/dl/counter-strike-1.xdc".to_string();
        save("chat_a", "evt_disk", true, on_disk).await;
        let mut ghost = att("HP", "https://b.example/p2", true, false);
        ghost.path = "/dl/never-finished.xdc".to_string();
        save("chat_b", "evt_ghost", false, ghost).await;
        save("chat_c", "evt_pathless", true, att("HP", "https://b.example/p3", true, true)).await;

        assert_eq!(
            downloaded_paths_by_hash("HP").unwrap(),
            vec!["/dl/counter-strike-1.xdc".to_string()],
            "only the downloaded row with a real path answers"
        );
        assert!(downloaded_paths_by_hash("H9").unwrap().is_empty());
    }

    /// Arrival-time verification: a claimed hash resolves to the on-disk copy
    /// only when the CONTENT matches — a ledger row pointing at the wrong
    /// bytes (or nothing) never converts a claim into a download.
    #[tokio::test]
    async fn a_claim_verifies_against_real_bytes_or_not_at_all() {
        let (_tmp, _guard) = init_test_db();
        let dir = tempfile::tempdir().unwrap();
        let good = dir.path().join("counter-strike.xdc");
        std::fs::write(&good, b"the actual game bytes").unwrap();
        let real_hash = crate::crypto::sha256_hex(b"the actual game bytes");

        let mut row = att(&real_hash, "https://b.example/cs", true, true);
        row.path = good.to_string_lossy().to_string();
        save("chat_a", "evt_cs", true, row).await;

        let claim = |hash: &str, size: u64| crate::types::Attachment {
            id: hash.to_string(),
            size,
            ..Default::default()
        };
        // Exact plaintext size and ciphertext size (+16) both pass the gate.
        let plain_len = b"the actual game bytes".len() as u64;
        assert!(verify_local_copy(&claim(&real_hash, plain_len)).await.is_some());
        assert!(verify_local_copy(&claim(&real_hash, plain_len + 16)).await.is_some());
        assert!(verify_local_copy(&claim(&real_hash, 0)).await.is_some(), "sizeless claims still verify by content");
        // Wrong size: cheap gate refuses before any read.
        assert!(verify_local_copy(&claim(&real_hash, plain_len + 1)).await.is_none());

        // A row whose file was swapped out from under it: hash fails, no trust.
        std::fs::write(&good, b"not the game").unwrap();
        assert!(verify_local_copy(&claim(&real_hash, plain_len)).await.is_none());

        // Bytes the store keeps are the copy, whatever lies in the download folder.
        crate::media::store::keep_sealed(b"the actual game bytes", crate::simd::hex::hex_to_bytes_32(&real_hash), "application/zip", crate::db::media_store::Origin::Imported).unwrap();
        assert_eq!(verify_local_copy(&claim(&real_hash, plain_len)).await.as_deref(), Some(""));
    }

    /// Sealed URLs still protect a shared blob, mirrors included, and a URL that won't open
    /// refuses the scrub rather than counting as unused.
    #[tokio::test]
    async fn a_sealed_or_unreadable_reference_never_frees_a_blob() {
        struct Vault;
        impl Drop for Vault {
            fn drop(&mut self) {
                crate::state::ENCRYPTION_KEY.clear(&[]);
                crate::state::set_encryption_enabled(false);
            }
        }
        let (_tmp, _guard) = init_test_db();
        let _vault = Vault;
        crate::state::ENCRYPTION_KEY.set([0x71; 32], &[]);
        crate::state::set_encryption_enabled(true);
        let url = "https://b.example/shared".to_string();
        save("chat_a", "evt_first", true, att("HH", &url, true, true)).await;
        let mirror = Attachment { fallback_urls: vec![url.clone()], ..att("JJ", "https://c.example/own", true, true) };
        save("chat_b", "evt_mirror", true, mirror).await;
        assert!(urls_unreferenced_elsewhere(&[url.clone()], "evt_first").unwrap().is_empty(), "a sealed mirror URL still holds the blob");

        crate::state::ENCRYPTION_KEY.set([0x72; 32], &[]);
        assert!(urls_unreferenced_elsewhere(&[url.clone()], "evt_first").is_err(), "unreadable references scrub nothing");
        assert!(find_reusable_by_hash("HH").unwrap().is_none(), "nor hand out ciphertext for a forward");
    }

    /// One blob, many messages: the shared copy must outlive every send but
    /// the last. The gate answers from the DB, not memory — an old message
    /// windowed out of STATE still holds its reference here.
    #[tokio::test]
    async fn a_shared_blob_survives_every_delete_but_the_last() {
        let (_tmp, _guard) = init_test_db();
        let url = "https://b.example/shared".to_string();
        save("chat_a", "evt_first", true, att("HH", &url, true, true)).await;
        save("chat_b", "evt_second", true, att("HH", &url, true, true)).await;

        // Deleting either message alone: the other still rides the blob.
        assert!(urls_unreferenced_elsewhere(&[url.clone()], "evt_first").unwrap().is_empty());
        assert!(urls_unreferenced_elsewhere(&[url.clone()], "evt_second").unwrap().is_empty());
        assert!(hash_referenced_elsewhere("HH", "evt_first").unwrap());

        // The sibling's row goes (its event deleted) — NOW the last delete may scrub.
        crate::db::events::delete_event("evt_second").await.unwrap();
        assert_eq!(urls_unreferenced_elsewhere(&[url.clone()], "evt_first").unwrap(), vec![url]);
        assert!(!hash_referenced_elsewhere("HH", "evt_first").unwrap());
    }
}

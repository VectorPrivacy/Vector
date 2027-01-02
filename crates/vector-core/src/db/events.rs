//! Event storage — save_event for the flat event architecture.

use super::pack::Packed;
use crate::stored_event::{StoredEvent, event_kind};
use rusqlite::OptionalExtension;
use crate::types::{Message, Attachment, Reaction};

/// An event's content and link preview as stored: message, file caption and edit text and every
/// preview sealed at rest, other kinds' content as-is.
fn seal_event_fields(event: &StoredEvent, sealer: &mut crate::crypto::AtRestSealer) -> Result<(String, Option<String>), String> {
    let content = if event.kind == event_kind::CHAT_MESSAGE
        || event.kind == event_kind::PRIVATE_DIRECT_MESSAGE
        || event.kind == event_kind::FILE_ATTACHMENT
        || event.kind == event_kind::MESSAGE_EDIT
    {
        sealer.seal_set(&event.content)?
    } else {
        event.content.clone()
    };
    let preview = event.preview_metadata.as_deref().map(|p| sealer.seal(p)).transpose()?;
    Ok((content, preview))
}

/// A file message's caption: its stored content less the file's own URL, which NIP-17 puts there.
fn file_caption(content: &str, attachments: &[crate::types::Attachment]) -> String {
    let rest = crate::community::attachments::strip_attachment_urls(content, attachments);
    let bare_link = !rest.contains(char::is_whitespace) && (rest.starts_with("https://") || rest.starts_with("http://"));
    let names_a_file = bare_link
        && attachments.iter().any(|a| {
            rest.contains(a.id.as_str()) || a.original_hash.as_deref().is_some_and(|h| !h.is_empty() && rest.contains(h))
        });
    if names_a_file { String::new() } else { rest }
}

// A stored message's text and tags are its original, written once: edits are their own rows, so a
// re-save from memory (which holds the latest edit, or whatever a failed open left) never replaces them.
const _: () = assert!(
    event_kind::CHAT_MESSAGE == 9 && event_kind::PRIVATE_DIRECT_MESSAGE == 14 && event_kind::FILE_ATTACHMENT == 15
);

/// Upsert the event row onto the given connection or transaction (so it can commit atomically with
/// its attachment rows), sealing its content with the caller's sealer, inside its at-rest ticket.
///
/// UPSERT (not INSERT OR REPLACE) so a re-save (reaction/edit) UPDATES in place and PRESERVES the
/// rowid. get_messages_around's (created_at, received_at, rowid) cursor needs a stable final
/// tiebreak to page through same-timestamp bursts; INSERT OR REPLACE churns the rowid and drops rows.
/// `received_at` stays the first save's for the same reason.
fn insert_event_row(
    conn: &rusqlite::Connection,
    event: &StoredEvent,
    tags_json: &str,
    sealer: &mut crate::crypto::AtRestSealer,
) -> Result<(), String> {
    let (content, preview) = seal_event_fields(event, sealer)?;
    // prepare_cached: this is the hottest write statement in the app — the cache lives on the
    // connection, so bulk-sync batches and every realtime save skip the SQL re-parse.
    let mut stmt = conn.prepare_cached(
        r#"
        INSERT INTO events (
            id, kind, chat_id, user_id, content, tags, reference_id,
            created_at, received_at, mine, pending, failed, wrapper_event_id, npub, preview_metadata
        ) VALUES (pack(?1), ?2, ?3, ?4, pack(?5), hide_tags(?6), pack(?7), ?8, ?9, ?10, ?11, ?12, pack(?13), hide(?14), pack(?15))
        ON CONFLICT(id) DO UPDATE SET
            kind = excluded.kind, chat_id = excluded.chat_id, user_id = excluded.user_id,
            content = CASE WHEN events.kind IN (9, 14, 15) THEN events.content ELSE excluded.content END,
            tags = CASE WHEN events.kind IN (9, 14, 15) THEN events.tags ELSE excluded.tags END,
            reference_id = excluded.reference_id,
            created_at = excluded.created_at,
            mine = excluded.mine, pending = excluded.pending, failed = excluded.failed,
            wrapper_event_id = COALESCE(excluded.wrapper_event_id, events.wrapper_event_id),
            npub = excluded.npub, preview_metadata = excluded.preview_metadata
        -- The row as it stands: an update would rewrite it in every index.
        WHERE events.kind NOT IN (9, 14, 15) OR (
            events.kind, events.chat_id, events.user_id, events.reference_id, events.created_at,
            events.mine, events.pending, events.failed, events.wrapper_event_id, events.npub, events.preview_metadata
        ) IS NOT (
            excluded.kind, excluded.chat_id, excluded.user_id, excluded.reference_id, excluded.created_at,
            excluded.mine, excluded.pending, excluded.failed, COALESCE(excluded.wrapper_event_id, events.wrapper_event_id),
            excluded.npub, excluded.preview_metadata
        )
        "#,
    ).map_err(|e| format!("prepare save event: {}", e))?;
    stmt.execute(
        rusqlite::params![
            event.id, event.kind as i32, event.chat_id, event.user_id, &content, tags_json,
            event.reference_id, event.created_at as i64, event.received_at as i64,
            event.mine as i32, event.pending as i32, event.failed as i32,
            event.wrapper_event_id, event.npub, preview,
        ],
    ).map_err(|e| format!("Failed to save event: {}", e))?;
    Ok(())
}

/// A stored community message a restricted Channel's writer address carried (CORD-03 §1).
const WRITER_TAG: &str = "writer";

pub(super) fn carried_by_writer(tags: &[Vec<String>]) -> bool {
    tags.iter().any(|t| t.len() == 1 && t[0] == WRITER_TAG)
}

/// A stored community message its writers' rules don't stand behind, kept for managers.
const UNAUTHORIZED_TAG: &str = "unauthorized";

/// An `@here` that found this device online; local to it, never on the wire.
const HERE_TAG: &str = "here";

fn is_here(tags: &[Vec<String>]) -> bool {
    tags.iter().any(|t| t.len() == 1 && t[0] == HERE_TAG)
}

fn held_unauthorized(tags: &[Vec<String>]) -> bool {
    tags.iter().any(|t| t.len() == 1 && t[0] == UNAUTHORIZED_TAG)
}

/// Save a StoredEvent to the events table, its message content sealed at rest.
pub async fn save_event(event: &StoredEvent) -> Result<(), String> {
    let tags_json = serde_json::to_string(&event.tags).unwrap_or_else(|_| "[]".to_string());
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    crate::crypto::seal_batch(|sealer| insert_event_row(&conn, event, &tags_json, sealer))
}

/// Extract persisted `["bot", npub]` routing tags (the write side lives in
/// `message_to_stored_event`).
fn extract_bot_tags(tags: &[Vec<String>]) -> Vec<String> {
    tags.iter()
        .filter(|t| t.len() >= 2 && t[0] == "bot")
        .map(|t| t[1].clone())
        .collect()
}

/// Parse the NIP-40 `["expiration", <unix secs>]` tag, if present. Drives the
/// self-destruct countdown + purge for messages rehydrated from the DB.
fn extract_expiration_tag(tags: &[Vec<String>]) -> Option<u64> {
    tags.iter()
        .find(|t| t.len() >= 2 && t[0] == "expiration")
        .and_then(|t| t[1].parse::<u64>().ok())
}

/// Check if an event exists in the database.
pub fn event_exists(event_id: &str) -> Result<bool, String> {
    let conn = super::get_db_connection_guard_static()?;
    event_exists_on(&conn, event_id)
}

/// What a stored poll's tags JSON holds; a quote inside any other tag is escaped, so nothing else does.
const POLL_MARK: &str = "[\"polltype\",";

/// Whether a stored message's tags JSON describes a poll.
pub(super) fn is_poll(tags_json: &str) -> bool {
    tags_json.contains(POLL_MARK)
}

/// Whether the stored message `id` carries a poll.
pub fn holds_poll(id: &str) -> bool {
    super::get_db_connection_guard_static().is_ok_and(|c| {
        c.query_row("SELECT 1 FROM events WHERE id = pack(?1) AND instr(tags, ?2) > 0", rusqlite::params![id, POLL_MARK], |_| Ok(())).is_ok()
    })
}

/// Put `poll`, and the text without its note, on a stored post a build kept without them.
pub fn restore_poll(id: &str, content: &str, poll: &crate::polls::Poll) -> Result<(), String> {
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    let held: Option<String> = conn
        .query_row("SELECT show_tags(tags) FROM events WHERE id = pack(?1)", [id], |r| r.get(0))
        .optional()
        .map_err(|e| format!("read post tags: {e}"))?;
    let Some(held) = held.filter(|t| !is_poll(t)) else { return Ok(()) };
    let mut tags: Vec<Vec<String>> = serde_json::from_str(&held).unwrap_or_default();
    tags.extend(poll.describe());
    let tags = serde_json::to_string(&tags).map_err(|e| e.to_string())?;
    crate::crypto::seal_batch(|sealer| {
        conn.execute("UPDATE events SET content = pack(?2), tags = hide_tags(?3) WHERE id = pack(?1)", rusqlite::params![id, sealer.seal_set(content)?, tags])
            .map_err(|e| format!("restore poll: {e}"))
    })
    .map(|_| ())
}

/// Which of `event_ids` are stored: [`event_exists`] for a whole page in one read.
pub fn existing_event_ids(event_ids: &[String]) -> Result<std::collections::HashSet<String>, String> {
    if event_ids.is_empty() {
        return Ok(Default::default());
    }
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare_cached("SELECT unpack(id) FROM events WHERE id IN (SELECT pack(value) FROM json_each(?1))")
        .map_err(|e| format!("prepare event existence: {e}"))?;
    let rows = stmt
        .query_map([id_list_param(event_ids)], |row| row.get::<_, String>(0))
        .map_err(|e| format!("Failed to check event existence: {e}"))?;
    rows.collect::<Result<_, _>>().map_err(|e| format!("Failed to check event existence: {e}"))
}

/// `event_exists` against a caller-held connection or transaction — an in-transaction check
/// sees the batch's own uncommitted rows, which the pooled read connection cannot.
fn event_exists_on(conn: &rusqlite::Connection, event_id: &str) -> Result<bool, String> {
    let mut stmt = conn.prepare_cached("SELECT EXISTS(SELECT 1 FROM events WHERE id = pack(?1))")
        .map_err(|e| format!("prepare event existence: {}", e))?;
    stmt.query_row(rusqlite::params![event_id], |row| row.get(0))
        .map_err(|e| format!("Failed to check event existence: {}", e))
}

/// Build the kind=7 StoredEvent for a reaction (shared by the single-save and batch paths).
fn reaction_to_stored_event(
    reaction: &Reaction,
    chat_id: i64,
    user_id: Option<i64>,
    mine: bool,
    wrapper_event_id: Option<String>,
) -> StoredEvent {
    // Persist the NIP-30 emoji tag alongside the `e` reference so the
    // image URL survives reload — pure `arrEmojiPacks` lookup would
    // fail when the user hasn't yet opened the picker or unsubscribed.
    let mut tags: Vec<Vec<String>> = vec![
        vec!["e".to_string(), reaction.reference_id.clone()],
    ];
    if let Some(url) = &reaction.emoji_url {
        if reaction.emoji.starts_with(':') && reaction.emoji.ends_with(':') && reaction.emoji.len() >= 3 {
            let shortcode = &reaction.emoji[1..reaction.emoji.len() - 1];
            if !shortcode.is_empty() && !url.is_empty() {
                tags.push(vec!["emoji".to_string(), shortcode.to_string(), url.clone()]);
            }
        }
    }
    StoredEvent {
        id: reaction.id.clone(),
        kind: event_kind::REACTION,
        chat_id,
        user_id,
        content: reaction.emoji.clone(),
        tags,
        reference_id: Some(reaction.reference_id.clone()),
        created_at: crate::clock::now_secs(),
        received_at: crate::clock::now_ms(),
        mine,
        pending: false,
        failed: false,
        wrapper_event_id,
        npub: Some(reaction.author_id.clone()),
        preview_metadata: None,
    }
}

/// Save a reaction as a kind=7 event referencing the message.
pub async fn save_reaction_event(
    reaction: &Reaction,
    chat_id: i64,
    user_id: Option<i64>,
    mine: bool,
    wrapper_event_id: Option<String>,
) -> Result<(), String> {
    let event = reaction_to_stored_event(reaction, chat_id, user_id, mine, wrapper_event_id);
    save_event(&event).await
}

// ============================================================================
// save_message — Message → StoredEvent → DB
// ============================================================================

/// Save a single message to the database.
///
/// Converts Message to StoredEvent and saves via the flat event architecture.
/// Also saves reactions as separate kind=7 events.
pub async fn save_message(chat_id: &str, message: &Message) -> Result<(), String> {
    let chat_int_id = super::id_cache::get_or_create_chat_id(chat_id)?;

    let user_int_id = if let Some(ref npub_str) = message.npub {
        super::id_cache::get_or_create_user_id(npub_str)?
    } else {
        None
    };

    let event = message_to_stored_event(message, chat_int_id, user_int_id);

    // Commit the event row and its attachment rows (the dedicated table is the sole source of truth;
    // pre-migration events keep their legacy tag as an un-read fallback) in ONE transaction, so a
    // file message can never persist without its attachments — new events have no tag to fall back
    // on.
    let tags_json = serde_json::to_string(&event.tags).unwrap_or_else(|_| "[]".to_string());
    {
        let _seal = crate::crypto::gate::sealing();
        let conn = super::get_write_connection_guard_static()?;
        let tx = conn.unchecked_transaction().map_err(|e| format!("save_message tx: {e}"))?;
        crate::crypto::seal_batch(|sealer| {
            insert_event_row(&tx, &event, &tags_json, sealer)?;
            super::threads::insert_thread_row(&tx, message, chat_int_id, sealer)?;
            super::attachments::insert_attachment_rows(&tx, &message.id, &message.attachments, sealer)
        })?;
        tx.commit().map_err(|e| format!("save_message commit: {e}"))?;
    }

    save_reactions_in(chat_int_id, message).await
}

/// Store the message's reactions this database does not hold yet, leaving the message's own row
/// alone: rewriting it from memory would put its latest edit over the original text.
pub async fn save_new_reactions(chat_id: &str, message: &Message) -> Result<(), String> {
    let chat_int_id = super::id_cache::get_or_create_chat_id(chat_id)?;
    save_reactions_in(chat_int_id, message).await
}

async fn save_reactions_in(chat_int_id: i64, message: &Message) -> Result<(), String> {
    for reaction in &message.reactions {
        if !event_exists(&reaction.id)? {
            let user_id = super::id_cache::get_or_create_user_id(&reaction.author_id)?;
            let is_mine = super::get_current_account()
                .map(|npub| reaction.author_id == npub)
                .unwrap_or(false);
            save_reaction_event(reaction, chat_int_id, user_id, is_mine, None).await?;
        }
    }
    Ok(())
}

/// One fully-prepared batch row: the message, its event row (sealed as phase 2 writes it), its
/// prepared reaction rows, and (DM stream only) the gift-wrap ledger entry that must commit in the
/// SAME transaction — everything phase 2 needs with zero async work and zero id_cache calls.
struct BatchRow<'a> {
    message: &'a Message,
    event: StoredEvent,
    tags_json: String,
    reactions: Vec<(StoredEvent, String)>,
    /// `(wrapper_id_bytes, wrapper_created_at)` — written to `processed_wrappers` only
    /// AFTER this row lands. The ledger is the negentropy fingerprint set: a wrapper
    /// ledgered before its row commits marks the message "have" forever if the row is lost.
    wrapper: Option<([u8; 32], u64)>,
}

/// `(wrapper_id_bytes, wrapper_created_at)` of the gift wrap a message arrived in.
pub(crate) type WrapperStamp = ([u8; 32], u64);
/// One chat's messages in a multi-chat batch save.
pub(crate) type ChatBatch<'a> = (String, Vec<(&'a Message, Option<WrapperStamp>)>);

/// Phase 1 of a batched save (async): resolve ids and build StoredEvents.
/// ALL id_cache lookups happen here — get_or_create can write a fresh chat/user row, so it
/// must never run while phase 2 holds the write-connection guard.
async fn prepare_batch_rows<'a>(
    chat_id: &str,
    messages: &[(&'a Message, Option<WrapperStamp>)],
    rows: &mut Vec<BatchRow<'a>>,
) -> Result<(), String> {
    let chat_int_id = super::id_cache::get_or_create_chat_id(chat_id)?;
    let my_npub = super::get_current_account();
    for (message, wrapper) in messages {
        let user_int_id = match &message.npub {
            Some(npub_str) => super::id_cache::get_or_create_user_id(npub_str)?,
            None => None,
        };
        let event = message_to_stored_event(message, chat_int_id, user_int_id);
        let tags_json = serde_json::to_string(&event.tags).unwrap_or_else(|_| "[]".to_string());
        let mut reactions: Vec<(StoredEvent, String)> = Vec::with_capacity(message.reactions.len());
        for reaction in &message.reactions {
            let user_id = super::id_cache::get_or_create_user_id(&reaction.author_id)?;
            let is_mine = my_npub.as_deref().map(|n| reaction.author_id == n).unwrap_or(false);
            let rev = reaction_to_stored_event(reaction, chat_int_id, user_id, is_mine, None);
            let rtags = serde_json::to_string(&rev.tags).unwrap_or_else(|_| "[]".to_string());
            reactions.push((rev, rtags));
        }
        rows.push(BatchRow { message, event, tags_json, reactions, wrapper: *wrapper });
    }
    Ok(())
}

/// Phase 2 of a batched save (sync): ONE transaction for every event + attachment + reaction +
/// wrapper-ledger row. Insert order follows slice order, preserving the rowid tiebreak
/// that same-timestamp pagination depends on. A poison message SKIPS (logged) rather than
/// aborting the batch — one bad row must not lose the other 49. Returns how many messages
/// were written.
fn write_batch_rows(rows: &[BatchRow<'_>]) -> Result<usize, String> {
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    let tx = conn.unchecked_transaction().map_err(|e| format!("batch tx: {e}"))?;
    // One sealer for the page: the vault is read once, not once per message.
    let saved = crate::crypto::seal_batch(|sealer| write_batch_rows_in(&tx, rows, sealer))?;
    tx.commit().map_err(|e| format!("batch commit: {e}"))?;
    Ok(saved)
}

fn write_batch_rows_in(
    tx: &rusqlite::Transaction,
    rows: &[BatchRow<'_>],
    sealer: &mut crate::crypto::AtRestSealer,
) -> Result<usize, String> {
    let mut saved = 0usize;
    for row in rows {
        // Per-row savepoint = save_message's per-message atomicity inside the batch: a
        // failed event/attachment write unwinds THIS row completely — including partial
        // attachment upserts onto a pre-existing row, which a bare DELETE would destroy
        // (a re-saved old file message must keep its download record on a transient error).
        // Cached statements: `execute_batch` parses its text again on every row.
        tx.prepare_cached("SAVEPOINT batch_row").and_then(|mut s| s.execute([])).map_err(|e| format!("batch savepoint: {e}"))?;
        let row_written = insert_event_row(tx, &row.event, &row.tags_json, sealer)
            .and_then(|_| super::threads::insert_thread_row(tx, row.message, row.event.chat_id, sealer))
            .and_then(|_| super::attachments::insert_attachment_rows(tx, &row.message.id, &row.message.attachments, sealer));
        if let Err(e) = row_written {
            crate::log_warn!("[DB] batch skip {}: {}", &row.message.id[..8.min(row.message.id.len())], e);
            let _ = tx.execute_batch("ROLLBACK TO batch_row; RELEASE batch_row");
            continue;
        }
        saved += 1;
        for (rev, rtags) in &row.reactions {
            // Exists-check ON the tx so a reaction already inserted earlier in this batch dedups
            // (a fresh reaction row must not clobber one that arrived with a wrapper id).
            if event_exists_on(tx, &rev.id).unwrap_or(true) {
                continue;
            }
            if let Err(e) = insert_event_row(tx, rev, rtags, sealer) {
                crate::log_warn!("[DB] batch reaction {}: {}", &rev.id[..8.min(rev.id.len())], e);
            }
        }
        // Ledger the gift-wrap only now that its row is in the tx — commit lands both or neither.
        if let Some((wrapper_id, wrapper_created_at)) = &row.wrapper {
            let mut stmt = tx.prepare_cached(
                "INSERT OR IGNORE INTO processed_wrappers (wrapper_id, wrapper_created_at, transport) VALUES (?1, ?2, ?3)",
            ).map_err(|e| format!("prepare wrapper ledger: {e}"))?;
            if let Err(e) = stmt.execute(rusqlite::params![
                &wrapper_id[..], *wrapper_created_at as i64, super::wrappers::TRANSPORT_NIP17,
            ]) {
                crate::log_warn!("[DB] batch wrapper ledger {}: {}", &row.message.id[..8.min(row.message.id.len())], e);
            }
        }
        tx.prepare_cached("RELEASE batch_row").and_then(|mut s| s.execute([])).map_err(|e| format!("batch release: {e}"))?;
    }
    Ok(saved)
}

/// Save many messages for one chat in a SINGLE transaction — the bulk-sync persist path
/// (community backfill pages, negentropy catch-up). One commit amortizes the per-transaction
/// WAL overhead across the whole page instead of paying it per message.
///
/// Structure mirrors `save_message`: one transaction, under one at-rest ticket and one sealer,
/// writes every event row + its attachment rows + its reaction rows, sealing as it goes.
pub async fn save_messages_batch(
    chat_id: &str,
    messages: &[&Message],
) -> Result<usize, String> {
    crate::db::scoped(async move {
        if messages.is_empty() {
            return Ok(0);
        }
        let with_wrappers: Vec<(&Message, Option<WrapperStamp>)> =
            messages.iter().map(|m| (*m, None)).collect();
        let mut rows = Vec::with_capacity(messages.len());
        prepare_batch_rows(chat_id, &with_wrappers, &mut rows).await?;
        write_batch_rows(&rows)
    })
    .await
}

/// Multi-chat variant for the DM sync stream: gift-wrapped messages span many contacts, and
/// splitting per chat would give back most of the batching win. Each message may carry its
/// gift-wrap ledger entry, committed in the SAME transaction right after its row (see
/// `BatchRow::wrapper`). Groups keep their slice order; everything lands in ONE transaction.
pub async fn save_messages_batch_multi(
    groups: &[ChatBatch<'_>],
) -> Result<usize, String> {
    crate::db::scoped(async move {
        let total: usize = groups.iter().map(|(_, m)| m.len()).sum();
        if total == 0 {
            return Ok(0);
        }
        let mut rows = Vec::with_capacity(total);
        for (chat_id, messages) in groups {
            prepare_batch_rows(chat_id, messages, &mut rows).await?;
        }
        write_batch_rows(&rows)
    })
    .await
}

/// A stored message's poll, with the vote rows that reference it.
fn stored_poll(tags: &[Vec<String>], votes: Vec<StoredEvent>) -> Option<Box<crate::polls::Poll>> {
    let mut poll = crate::polls::Poll::from_tags(tags)?;
    for vote in votes {
        let picks = poll.picks_from_tags(&vote.tags);
        let at = vote.created_at * 1000 + ms_tag(&vote.tags);
        if let Some(voter) = vote.npub {
            poll.add_vote(crate::polls::PollVote { id: vote.id, voter, picks, at });
        }
    }
    Some(Box::new(poll))
}

/// Convert a Message to a StoredEvent.
fn message_to_stored_event(message: &Message, chat_id: i64, user_id: Option<i64>) -> StoredEvent {
    let kind = if !message.attachments.is_empty() {
        event_kind::FILE_ATTACHMENT
    } else {
        event_kind::PRIVATE_DIRECT_MESSAGE
    };

    let mut tags: Vec<Vec<String>> = Vec::new();

    // Millisecond precision tag
    let ms = message.at % 1000;
    if ms > 0 {
        tags.push(vec!["ms".to_string(), ms.to_string()]);
    }

    // Reply reference
    if !message.replied_to.is_empty() {
        tags.push(vec![
            "e".to_string(),
            message.replied_to.clone(),
            "".to_string(),
            "reply".to_string(),
        ]);
    }

    // Attachments are stored in the dedicated `attachments` table (see save_message), not a tag.

    // NIP-30 emoji tags — persist so reload from DB still renders the
    // custom emoji image instead of the literal `:shortcode:`.
    for et in &message.emoji_tags {
        tags.push(vec!["emoji".to_string(), et.shortcode.clone(), et.url.clone()]);
    }
    tags.extend(message.text_spans.iter().map(|s| s.to_tag_parts()));
    tags.extend(crate::community::mentions::to_stored(&message.role_mentions));
    if message.here {
        tags.push(vec![HERE_TAG.to_string()]);
    }
    if message.writer {
        tags.push(vec![WRITER_TAG.to_string()]);
    }
    if message.unauthorized {
        tags.push(vec![UNAUTHORIZED_TAG.to_string()]);
    }
    // Votes are rows of their own; the description is what the message keeps.
    if let Some(poll) = &message.poll {
        tags.extend(poll.describe());
    }
    if let Some(info) = &message.xdc_info {
        tags.push(info.to_tag());
    }
    if let Some(invite) = &message.xdc_invite {
        tags.push(invite.to_tag());
    }
    if let Some(wire) = &message.components {
        tags.push(wire.to_tag());
    }

    // Bot routing targets (npubs) — persist so the passive "ran /cmd with
    // Bot" render survives a reload.
    for npub in &message.addressed_bots {
        tags.push(vec!["bot".to_string(), npub.clone()]);
    }

    // NIP-40 self-destruct expiry — persist so the countdown + purge survive a
    // reload. Rides the same tags column as every other message-shaped tag.
    if let Some(exp) = message.expiration {
        tags.push(vec!["expiration".to_string(), exp.to_string()]);
    }

    let preview_metadata = message.preview_metadata.as_ref()
        .and_then(|m| serde_json::to_string(m).ok());

    StoredEvent {
        id: message.id.clone(),
        kind,
        chat_id,
        user_id,
        content: message.content.clone(),
        tags,
        reference_id: None,
        created_at: message.at / 1000,
        received_at: crate::clock::now_ms(),
        mine: message.mine,
        pending: message.pending,
        failed: message.failed,
        wrapper_event_id: message.wrapper_event_id.clone(),
        npub: message.npub.clone(),
        preview_metadata,
    }
}

/// Save a PIVX payment event, resolving chat_id from conversation identifier.
pub async fn save_pivx_payment_event(
    conversation_id: &str,
    mut event: StoredEvent,
) -> Result<(), String> {
    event.chat_id = super::id_cache::get_or_create_chat_id(conversation_id)?;
    save_event(&event).await
}

/// Save a system event (member joined/left/removed) with dedup.
/// Returns true if inserted, false if duplicate.
pub async fn save_system_event_by_id(
    event_id: &str,
    conversation_id: &str,
    event_type: crate::stored_event::SystemEventType,
    member_npub: &str,
    member_name: Option<&str>,
) -> Result<bool, String> {
    let now_secs = crate::clock::now_secs();
    save_system_event_at(event_id, conversation_id, event_type, member_npub, member_name, now_secs, None, None).await
}

/// [`save_system_event_at`] with `extra` tags after the standard ones.
pub async fn save_system_event_tagged(
    event_id: &str,
    conversation_id: &str,
    event_type: crate::stored_event::SystemEventType,
    member_npub: &str,
    created_at_secs: u64,
    extra: Vec<Vec<String>>,
) -> Result<bool, String> {
    save_system_event_inner(event_id, conversation_id, event_type, member_npub, None, created_at_secs, None, None, extra).await
}

/// Like [`save_system_event_by_id`] but stamps `created_at` from the event's own authenticated timestamp
/// (clamped to not exceed local now, since the inner author sets it) so a HISTORICALLY-synced presence
/// (join/leave) sorts at the time it happened, not at ingest-time now. `received_at` stays local now.
#[allow(clippy::too_many_arguments)]
pub async fn save_system_event_at(
    event_id: &str,
    conversation_id: &str,
    event_type: crate::stored_event::SystemEventType,
    member_npub: &str,
    member_name: Option<&str>,
    created_at_secs: u64,
    // Join attribution (public invites): who minted the link the member joined via, and its label.
    // Stored as queryable tags so per-link join counts fall out of a tag scan.
    invited_by: Option<&str>,
    invited_label: Option<&str>,
) -> Result<bool, String> {
    save_system_event_inner(event_id, conversation_id, event_type, member_npub, member_name, created_at_secs, invited_by, invited_label, Vec::new()).await
}

#[allow(clippy::too_many_arguments)]
async fn save_system_event_inner(
    event_id: &str,
    conversation_id: &str,
    event_type: crate::stored_event::SystemEventType,
    member_npub: &str,
    member_name: Option<&str>,
    created_at_secs: u64,
    invited_by: Option<&str>,
    invited_label: Option<&str>,
    extra: Vec<Vec<String>>,
) -> Result<bool, String> {
    // A blank conversation id is a caller bug, never a conversation. Left to
    // `get_or_create_chat_id` it MINTS a chat row keyed by "" — and since the
    // identifier is UNIQUE, every such write from every community collapses into
    // one phantom row that nothing can open and the boot sweep can only report.
    // A blank conversation id is a caller bug, never a conversation. Left to
    // `get_or_create_chat_id` it MINTS a chat row keyed by "" — and since the
    // identifier is UNIQUE, every such write from every community collapses into
    // one phantom row that nothing can open and the boot sweep can only report.
    if conversation_id.trim().is_empty() {
        return Err("system event has no conversation id".to_string());
    }
    let chat_id = super::id_cache::get_or_create_chat_id(conversation_id)?;

    let now_secs = crate::clock::now_secs();
    // Author-set timestamp: clamp forward so a future-dated event can't jump ahead of real activity.
    let created_at = created_at_secs.min(now_secs);

    let display_name = member_name.unwrap_or(member_npub);
    let content = event_type.display_message(display_name);

    let mut tags: Vec<Vec<String>> = vec![
        vec!["d".to_string(), "system-event".to_string()],
        vec!["event-type".to_string(), event_type.as_u8().to_string()],
        vec!["member".to_string(), member_npub.to_string()],
    ];
    if let Some(by) = invited_by {
        tags.push(vec!["invited-by".to_string(), by.to_string()]);
        if let Some(l) = invited_label.filter(|l| !l.is_empty()) {
            tags.push(vec!["invited-label".to_string(), l.to_string()]);
        }
    }
    tags.extend(extra);
    let tags_json = serde_json::to_string(&tags)
        .map_err(|e| format!("Failed to serialize tags: {}", e))?;

    let conn = super::get_write_connection_guard_static()?;
    let rows = conn.execute(
        r#"INSERT OR IGNORE INTO events (
            id, kind, chat_id, user_id, content, tags, reference_id,
            created_at, received_at, mine, pending, failed, wrapper_event_id, npub
        ) VALUES (pack(?1), ?2, ?3, ?4, pack(hide_all(?5)), hide_tags(?6), ?7, ?8, ?9, ?10, ?11, ?12, ?13, hide(?14))"#,
        rusqlite::params![
            event_id,
            event_kind::APPLICATION_SPECIFIC as i32,
            chat_id, None::<i64>, content, tags_json, None::<String>,
            created_at as i64, now_secs as i64,
            0, 0, 0, None::<String>, member_npub,
        ],
    ).map_err(|e| format!("Failed to save system event: {}", e))?;

    Ok(rows > 0)
}

/// One edit as the reload fold reads it: when, the new content, and its emoji and colour tags.
type FoldedEdit = (u64, String, Vec<crate::types::EmojiTag>, Vec<crate::text_spans::TextSpan>);

/// Oldest first, one revision per timestamp, chosen as a live message chooses between two.
fn settle_edits(edits: &mut Vec<FoldedEdit>) {
    edits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)).then_with(|| crate::types::revision_marks(&a.2, &a.3).cmp(&crate::types::revision_marks(&b.2, &b.3))));
    edits.dedup_by_key(|e| e.0);
}

/// A bot's component update as the reload fold reads it.
struct FoldedUpdate {
    at: u64,
    content: String,
    emoji: Vec<crate::types::EmojiTag>,
    spans: Vec<crate::text_spans::TextSpan>,
    wire: Option<crate::components::Wire>,
}

impl FoldedUpdate {
    fn read(event: &StoredEvent, at_rest: &mut crate::crypto::AtRestOpener) -> FoldedUpdate {
        let content = at_rest.open(event.content.clone()).unwrap_or_else(|_| event.content.clone());
        FoldedUpdate {
            at: event.created_at * 1000 + ms_tag(&event.tags),
            emoji: crate::types::EmojiTag::extract_from_stored(&event.tags),
            spans: crate::text_spans::from_stored(&event.tags, &content),
            wire: crate::components::Wire::from_tags(event.tags.iter().map(Vec::as_slice)),
            content,
        }
    }

    /// Lay this update over the folded text when it is newer than the last edit; returns the
    /// tree and when it was set.
    fn apply(
        update: Option<FoldedUpdate>,
        last_edit: u64,
        content: &mut String,
        emoji: &mut Vec<crate::types::EmojiTag>,
        spans: &mut Vec<crate::text_spans::TextSpan>,
    ) -> Option<(Option<crate::components::Wire>, u64)> {
        let u = update.filter(|u| u.at > last_edit)?;
        *content = u.content;
        *emoji = u.emoji;
        *spans = u.spans;
        Some((u.wire, u.at))
    }
}

/// Store a bot's component update as its message's only update row: older rows go, and an
/// update older than the one held is not written. False when nothing was written.
pub async fn save_component_update(event: &StoredEvent) -> Result<bool, String> {
    let Some(target) = event.reference_id.as_deref() else { return Ok(false) };
    let at = event.created_at * 1000 + ms_tag(&event.tags);
    let kind = event_kind::COMPONENT_UPDATE as i32;
    let tags_json = serde_json::to_string(&event.tags).unwrap_or_else(|_| "[]".to_string());
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    let newer_held = {
        let mut stmt = conn
            .prepare_cached("SELECT unpack(id), created_at, show_tags(tags) FROM events WHERE kind = ?1 AND reference_id = pack(?2)")
            .map_err(|e| format!("prepare update lookup: {e}"))?;
        let rows = stmt
            .query_map(rusqlite::params![kind, target], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?)))
            .map_err(|e| format!("update lookup: {e}"))?;
        let newer = rows.filter_map(Result::ok).any(|(id, secs, tags)| id == event.id || stored_at_ms(secs as u64, &tags) >= at);
        newer
    };
    if newer_held {
        return Ok(false);
    }
    let tx = conn.unchecked_transaction().map_err(|e| format!("save update tx: {e}"))?;
    tx.execute("DELETE FROM events WHERE kind = ?1 AND reference_id = pack(?2)", rusqlite::params![kind, target])
        .map_err(|e| format!("drop older update: {e}"))?;
    crate::crypto::seal_batch(|sealer| insert_event_row(&tx, event, &tags_json, sealer))?;
    tx.commit().map_err(|e| format!("save update commit: {e}"))?;
    Ok(true)
}

/// Save a message edit as a kind=16 event referencing the original message.
#[allow(clippy::too_many_arguments)]
pub async fn save_edit_event(
    edit_id: &str,
    message_id: &str,
    new_content: &str,
    emoji_tags: &[crate::types::EmojiTag],
    text_spans: &[crate::text_spans::TextSpan],
    chat_id: i64,
    user_id: Option<i64>,
    npub: &str,
) -> Result<(), String> {
    let now = std::time::Duration::from_millis(crate::clock::now_ms());

    // Carry NIP-30 emoji tags so a reload renders the edit's custom emoji image
    // (the reload fold reads the latest edit's tags, not the original message's).
    let mut tags = vec![
        vec!["e".to_string(), message_id.to_string(), "".to_string(), "edit".to_string()],
    ];
    for et in emoji_tags {
        tags.push(vec!["emoji".to_string(), et.shortcode.clone(), et.url.clone()]);
    }
    tags.extend(text_spans.iter().map(|s| s.to_tag_parts()));

    let event = StoredEvent {
        id: edit_id.to_string(),
        kind: event_kind::MESSAGE_EDIT,
        chat_id,
        user_id,
        content: new_content.to_string(),
        tags,
        reference_id: Some(message_id.to_string()),
        created_at: now.as_secs(),
        received_at: now.as_millis() as u64,
        mine: true,
        pending: false,
        failed: false,
        wrapper_event_id: None,
        npub: Some(npub.to_string()),
        preview_metadata: None,
    };

    save_event(&event).await
}

/// Delete an event from the events table by ID, with the edits and reactions that name it.
pub async fn delete_event(event_id: &str) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    // If this row is a chat's read marker, retreat it to the newest surviving event before it FIRST.
    // A deleted marker would leave `last_read` dangling and collapse the unread anchor (badge stuck
    // at 99+). The UPDATE fires only when this chat's marker is exactly the row being deleted.
    // An empty id would match every chat whose marker is unset.
    if event_id.is_empty() {
        conn.execute("DELETE FROM events WHERE id = ''", []).map_err(|e| format!("Failed to delete event: {e}"))?;
        return Ok(());
    }
    if let Ok(Some((chat_row, at))) = conn.query_row(
        "SELECT chat_id, created_at FROM events WHERE id = pack(?1)",
        rusqlite::params![event_id],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
    ).optional() {
        conn.execute(
            "UPDATE chats SET last_read = COALESCE(( \
                 SELECT unpack(id) FROM events WHERE chat_id = ?1 AND id != pack(?2) AND created_at <= ?3 \
                 ORDER BY created_at DESC, id DESC LIMIT 1), '') \
             WHERE id = ?1 AND last_read = ?2",
            rusqlite::params![chat_row, event_id, at],
        ).map_err(|e| format!("read-marker retreat: {e}"))?;
        // A "Mark as Unread" from this row moves on to the next message, or ends with none left.
        conn.execute(
            "UPDATE chats SET unread_from = COALESCE(( \
                 SELECT unpack(id) FROM events WHERE chat_id = ?1 AND id != pack(?2) AND created_at >= ?3 \
                   AND kind IN (?4, ?5, ?6) \
                 ORDER BY created_at ASC, id ASC LIMIT 1), '') \
             WHERE id = ?1 AND unread_from = ?2",
            rusqlite::params![chat_row, event_id, at,
                event_kind::CHAT_MESSAGE as i32, event_kind::PRIVATE_DIRECT_MESSAGE as i32, event_kind::FILE_ATTACHMENT as i32],
        ).map_err(|e| format!("unread-from advance: {e}"))?;
    }
    conn.execute(
        "DELETE FROM events WHERE id = pack(?1)",
        rusqlite::params![event_id],
    ).map_err(|e| format!("Failed to delete event: {}", e))?;
    // An edit row holds the message's text, so it must not outlive the message.
    conn.execute(
        "DELETE FROM events WHERE reference_id = pack(?1) AND kind IN (?2, ?3, ?4)",
        rusqlite::params![event_id, event_kind::MESSAGE_EDIT, event_kind::REACTION, crate::polls::KIND_POLL_VOTE],
    ).map_err(|e| format!("Failed to delete dependent events: {}", e))?;
    Ok(())
}

/// Record a durable delete tombstone for `event_id`. The events row is gone after a
/// delete, so this is the only thing that lets ingest refuse a wrap a relay
/// re-serves across restarts (NIP-09 is best-effort — relays ignore it freely).
pub fn add_message_tombstone(event_id: &str) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    let now = crate::clock::now_secs() as i64;
    conn.execute(
        "INSERT OR IGNORE INTO deleted_messages (event_id, deleted_at) VALUES (pack(?1), ?2)",
        rusqlite::params![event_id, now],
    ).map_err(|e| format!("Failed to save delete tombstone: {}", e))?;
    Ok(())
}

/// The most hide requests held for messages not met yet.
const MAX_PENDING_DELETIONS: i64 = 10_000;

/// Hold a hide request from `requester` (hex) for `target`, a message this device hasn't met,
/// until `expires_at` (unix secs). Only the oldest beyond the cap are let go.
pub fn park_pending_deletion(target: &str, requester: &str, expires_at: u64) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    let now = crate::clock::now_secs() as i64;
    conn.execute(
        "INSERT OR REPLACE INTO pending_deletions (target, requester, expires_at) VALUES (?1, hide_all(?2), ?3)",
        rusqlite::params![target, requester, expires_at as i64],
    )
    .map_err(|e| format!("Failed to hold a pending deletion: {}", e))?;
    conn.execute(
        "DELETE FROM pending_deletions WHERE expires_at <= ?1 OR target NOT IN \
         (SELECT target FROM pending_deletions ORDER BY expires_at DESC LIMIT ?2)",
        rusqlite::params![now, MAX_PENDING_DELETIONS],
    )
    .map_err(|e| format!("Failed to prune pending deletions: {}", e))?;
    Ok(())
}

/// Who asked, while it still stands, for `target` to be deleted before it arrived. Taken: it
/// answers once.
pub fn take_pending_deletion(target: &str) -> Option<String> {
    // Read first: every message a sync brings asks, and almost none is held.
    let (requester, expires_at) = super::get_db_connection_guard_static()
        .ok()?
        .prepare_cached("SELECT show(requester), expires_at FROM pending_deletions WHERE target = ?1")
        .and_then(|mut stmt| stmt.query_row(rusqlite::params![target], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))))
        .optional()
        .ok()
        .flatten()?;
    if let Ok(conn) = super::get_write_connection_guard_static() {
        let _ = conn.execute("DELETE FROM pending_deletions WHERE target = ?1", rusqlite::params![target]);
    }
    let now = crate::clock::now_secs() as i64;
    (expires_at > now).then_some(requester)
}

/// Every recorded delete tombstone, for seeding the in-session set at account init.
pub fn load_message_tombstones() -> Result<Vec<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn.prepare("SELECT unpack(event_id) FROM deleted_messages")
        .map_err(|e| format!("Failed to prepare tombstone query: {}", e))?;
    let ids = stmt.query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| format!("Failed to query tombstones: {}", e))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(ids)
}

/// The stored author (npub) of an event, or `None` if the row (or DB) is absent. Lets the
/// out-of-window moderation-hide path authorize against a paged-out message's real author.
pub fn event_author(event_id: &str) -> Result<Option<String>, String> {
    let conn = match super::get_db_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };
    conn.prepare_cached("SELECT show(npub) FROM events WHERE id = pack(?1)")
        .and_then(|mut stmt| stmt.query_row(rusqlite::params![event_id], |row| row.get::<_, Option<String>>(0)))
        .optional()
        .map(|o| o.flatten())
        .map_err(|e| format!("Failed to read event author: {}", e))
}

/// The conversation a derived system line (joins, pins, timers) sits in, or `None` for any other row.
pub fn system_line_chat(event_id: &str) -> Result<Option<String>, String> {
    let conn = match super::get_db_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };
    conn.prepare_cached(
        "SELECT show(c.chat_identifier) FROM events e JOIN chats c ON c.id = e.chat_id \
         WHERE e.id = pack(?1) AND e.kind = ?2 AND e.tags LIKE '[[\"d\",\"system-event\"]%'",
    )
    .and_then(|mut stmt| stmt.query_row(rusqlite::params![event_id, event_kind::APPLICATION_SPECIFIC as i32], |row| row.get::<_, String>(0)))
    .optional()
    .map_err(|e| format!("Failed to read system line: {}", e))
}

/// The message a stored reaction is attached to.
pub fn reaction_target(reaction_id: &str) -> Result<Option<String>, String> {
    let conn = match super::get_db_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };
    conn.prepare_cached("SELECT unpack(reference_id) FROM events WHERE id = pack(?1) AND kind = ?2")
        .and_then(|mut stmt| {
            stmt.query_row(rusqlite::params![reaction_id, event_kind::REACTION], |row| row.get::<_, Option<String>>(0))
        })
        .optional()
        .map(|o| o.flatten())
        .map_err(|e| format!("Failed to read reaction target: {}", e))
}

/// The stored NIP-40 expiry of an event, read from the row itself: no load filter hides
/// an expired one, so a caller can tell "expired" from "permanent".
pub fn event_expiration(event_id: &str) -> Result<Option<u64>, String> {
    let conn = match super::get_db_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };
    let tags: Option<String> = conn
        .prepare_cached("SELECT show_tags(tags) FROM events WHERE id = pack(?1)")
        .and_then(|mut stmt| stmt.query_row(rusqlite::params![event_id], |row| row.get(0)))
        .optional()
        .map_err(|e| format!("Failed to read event expiry: {}", e))?;
    Ok(tags
        .and_then(|t| serde_json::from_str::<Vec<Vec<String>>>(&t).ok())
        .and_then(|t| extract_expiration_tag(&t)))
}

/// The owning chat identifier, `mine` flag, and stored author (npub) of an event, or
/// `None` if the row (or DB) is absent. Lets delete-affordance resolution give paged-out
/// rows the same verdict as resident ones — residency is a cache detail, not a verdict.
pub fn event_delete_context(event_id: &str) -> Result<Option<(String, bool, Option<String>)>, String> {
    let conn = match super::get_db_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };
    conn.query_row(
        "SELECT show(c.chat_identifier), e.mine, show(e.npub) \
         FROM events e JOIN chats c ON c.id = e.chat_id \
         WHERE e.id = pack(?1)",
        rusqlite::params![event_id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i32>(1)? != 0,
                row.get::<_, Option<String>>(2)?,
            ))
        },
    )
    .optional()
    .map_err(|e| format!("Failed to read event delete context: {}", e))
}

/// Check if a message/event exists in the database. Returns false if DB unavailable.
pub fn message_exists_in_db(message_id: &str) -> Result<bool, String> {
    let conn = match super::get_db_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(false),
    };
    conn.prepare_cached("SELECT EXISTS(SELECT 1 FROM events WHERE id = pack(?1))")
        .and_then(|mut stmt| stmt.query_row(rusqlite::params![message_id], |row| row.get(0)))
        .map_err(|e| format!("Failed to check event existence: {}", e))
}

/// The stored message whose id starts with these 16 bytes.
pub fn message_starting(first: &[u8; 16]) -> Option<String> {
    let hex = crate::simd::hex::bytes_to_hex_string(first);
    let conn = super::get_db_connection_guard_static().ok()?;
    let mut q = conn.prepare_cached("SELECT unpack(id) FROM events WHERE id BETWEEN pack(?1) AND pack(?2) LIMIT 1").ok()?;
    q.query_row([format!("{hex}{}", "0".repeat(32)), format!("{hex}{}", "f".repeat(32))], |r| r.get(0)).ok()
}

/// Check if a wrapper (giftwrap) event ID exists. Returns false if DB unavailable.
pub fn wrapper_event_exists(wrapper_event_id: &str) -> Result<bool, String> {
    let conn = match super::get_db_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(false),
    };
    conn.prepare_cached("SELECT EXISTS(SELECT 1 FROM events WHERE wrapper_event_id = pack(?1))")
        .and_then(|mut stmt| stmt.query_row(rusqlite::params![wrapper_event_id], |row| row.get(0)))
        .map_err(|e| format!("Failed to check wrapper event existence: {}", e))
}

/// The gift wrap that carried event `event_id` to this account, when it was read off a relay.
pub fn wrapper_event_id_of(event_id: &str) -> Option<nostr_sdk::prelude::EventId> {
    let conn = super::get_db_connection_guard_static().ok()?;
    let hex: Option<String> = conn
        .prepare_cached("SELECT unpack(wrapper_event_id) FROM events WHERE id = pack(?1)")
        .and_then(|mut stmt| stmt.query_row(rusqlite::params![event_id], |row| row.get(0)))
        .ok()?;
    nostr_sdk::prelude::EventId::from_hex(&hex?).ok()
}

/// The ids of the stored edits of `message_id`, which only its author can have made.
pub fn edits_of(message_id: &str) -> Result<Vec<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare_cached("SELECT unpack(id) FROM events WHERE reference_id = pack(?1) AND kind = ?2")
        .map_err(|e| format!("edits of: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params![message_id, event_kind::MESSAGE_EDIT], |row| row.get::<_, String>(0))
        .map_err(|e| format!("edits of: {e}"))?;
    rows.collect::<Result<_, _>>().map_err(|e| format!("edits of: {e}"))
}

/// The community wraps among `wrapper_event_ids` whose message is stored with nothing left to
/// learn from opening it again: someone else's, or mine with its delete key kept.
pub fn community_wraps_settled(wrapper_event_ids: &[String]) -> std::collections::HashSet<String> {
    let Ok(conn) = super::get_db_connection_guard_static() else { return Default::default() };
    let Ok(ids) = serde_json::to_string(wrapper_event_ids) else { return Default::default() };
    let Ok(mut stmt) = conn.prepare_cached(
        "SELECT DISTINCT unpack(e.wrapper_event_id) FROM json_each(?1) j JOIN events e ON e.wrapper_event_id = pack(j.value) \
         WHERE e.mine = 0 OR EXISTS(SELECT 1 FROM community_message_keys k WHERE k.message_id = e.id) \
         OR EXISTS(SELECT 1 FROM community_wrap_owners o WHERE o.message_id = e.id)",
    ) else {
        return Default::default();
    };
    let mut settled: std::collections::HashSet<String> = stmt.query_map([ids], |row| row.get::<_, String>(0)).map(|rows| rows.flatten().collect()).unwrap_or_default();
    // A held wrap waits on this device for a later judgment, not on a relay.
    settled.extend(super::community::held_wrap_ids(wrapper_event_ids));
    settled
}

/// The millisecond remainder a row carries past its `created_at` second.
fn ms_tag(tags: &[Vec<String>]) -> u64 {
    tags.iter().find(|t| t.len() == 2 && t[0] == "ms").and_then(|t| t[1].parse::<u64>().ok()).unwrap_or(0)
}

/// A post stored in a chat dated at or after `since_ms`, as the writers' rules judge it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPost {
    pub id: String,
    pub npub: Option<String>,
    pub at_ms: u64,
    /// Read at a restricted Channel's writer address.
    pub writer: bool,
    pub unauthorized: bool,
    pub wrap_id: Option<String>,
    /// For an edit, the message it edits.
    pub edit_of: Option<String>,
}

/// The newest message `chat_identifier` holds dated before `before_secs`, in Unix seconds.
pub fn newest_message_before(chat_identifier: &str, before_secs: u64) -> Option<u64> {
    let chat_id = super::id_cache::get_chat_id_by_identifier(chat_identifier).ok()?;
    let conn = super::get_db_connection_guard_static().ok()?;
    conn.query_row(
        "SELECT MAX(created_at) FROM events WHERE chat_id = ?1 AND kind IN (?2, ?3, ?4) AND created_at < ?5",
        rusqlite::params![chat_id, event_kind::CHAT_MESSAGE as i32, event_kind::FILE_ATTACHMENT as i32, event_kind::PRIVATE_DIRECT_MESSAGE as i32, before_secs as i64],
        |r| r.get::<_, Option<i64>>(0),
    )
    .ok()
    .flatten()
    .map(|s| s.max(0) as u64)
}

/// The messages `chat_identifier` holds dated at or after `since_ms`.
pub fn posts_since(chat_identifier: &str, since_ms: u64) -> Result<Vec<StoredPost>, String> {
    posts_since_by(chat_identifier, since_ms, None)
}

/// [`posts_since`], of one author's (npub) posts only when `author` is given.
pub fn posts_since_by(chat_identifier: &str, since_ms: u64, author: Option<&str>) -> Result<Vec<StoredPost>, String> {
    let Ok(chat_id) = super::id_cache::get_chat_id_by_identifier(chat_identifier) else { return Ok(Vec::new()) };
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare("SELECT unpack(id), show(npub), created_at, show_tags(tags), unpack(wrapper_event_id), kind, unpack(reference_id) FROM events WHERE chat_id = ?1 AND kind IN (?2, ?3, ?5, ?6) AND created_at >= ?4 AND (?7 IS NULL OR npub = hide(?7))")
        .map_err(|e| format!("posts since: {e}"))?;
    let rows = stmt
        .query_map(
            rusqlite::params![chat_id, event_kind::CHAT_MESSAGE as i32, event_kind::FILE_ATTACHMENT as i32, (since_ms / 1000) as i64, event_kind::PRIVATE_DIRECT_MESSAGE as i32, event_kind::MESSAGE_EDIT as i32, author],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?, r.get::<_, Option<String>>(4)?, r.get::<_, i32>(5)?, r.get::<_, Option<String>>(6)?)),
        )
        .map_err(|e| format!("posts since: {e}"))?;
    Ok(rows
        .flatten()
        .filter_map(|(id, npub, secs, tags, wrap_id, kind, reference)| {
            let tags: Vec<Vec<String>> = serde_json::from_str(&tags).unwrap_or_default();
            let at_ms = (secs.max(0) as u64) * 1000 + ms_tag(&tags);
            let edit_of = (kind == event_kind::MESSAGE_EDIT as i32).then_some(reference).flatten();
            (at_ms >= since_ms).then(|| StoredPost { id, npub, at_ms, writer: carried_by_writer(&tags), unauthorized: held_unauthorized(&tags), wrap_id: wrap_id.filter(|w| !w.is_empty()), edit_of })
        })
        .collect())
}

/// Mark a stored message as one its Channel's rules don't stand behind, or clear the mark.
/// Returns whether the message is stored.
pub fn set_event_unauthorized(event_id: &str, held: bool) -> Result<bool, String> {
    let conn = super::get_write_connection_guard_static()?;
    let tags: Option<String> = conn
        .query_row("SELECT show_tags(tags) FROM events WHERE id = pack(?1)", rusqlite::params![event_id], |r| r.get(0))
        .optional()
        .map_err(|e| format!("read tags: {e}"))?;
    let Some(tags) = tags else { return Ok(false) };
    let mut parsed: Vec<Vec<String>> = serde_json::from_str(&tags).unwrap_or_default();
    parsed.retain(|t| !(t.len() == 1 && t[0] == UNAUTHORIZED_TAG));
    if held {
        parsed.push(vec![UNAUTHORIZED_TAG.to_string()]);
    }
    let json = serde_json::to_string(&parsed).map_err(|e| format!("tags: {e}"))?;
    conn.execute("UPDATE events SET tags = ?1 WHERE id = pack(?2)", rusqlite::params![json, event_id]).map_err(|e| format!("write tags: {e}"))?;
    Ok(true)
}

/// Update the wrapper event ID for an existing event.
/// Returns true if updated, false if event already had a wrapper_id.
pub fn update_wrapper_event_id(event_id: &str, wrapper_event_id: &str) -> Result<bool, String> {
    let conn = match super::get_write_connection_guard_static() {
        Ok(c) => c,
        Err(_) => return Ok(false),
    };
    let rows = conn.execute(
        "UPDATE events SET wrapper_event_id = pack(?1) WHERE id = pack(?2) AND (wrapper_event_id IS NULL OR wrapper_event_id = '')",
        rusqlite::params![wrapper_event_id, event_id],
    ).map_err(|e| format!("Failed to update wrapper event ID: {}", e))?;
    Ok(rows > 0)
}

/// Get message count for a chat.
pub fn get_chat_message_count(chat_id: i64) -> Result<usize, String> {
    let conn = super::get_db_connection_guard_static()?;
    // Must count the SAME kinds get_message_views returns (community chat 9, DM 14, file 15). A
    // narrower set under-counts vs. the rows actually loaded, which latches the frontend cache's
    // `isFullyLoaded` flag true and wedges the local back-pager — community channels then never
    // page DB history past the first screen.
    let count: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM events WHERE chat_id = ?1 AND kind IN ({}, {}, {})",
            event_kind::CHAT_MESSAGE, event_kind::PRIVATE_DIRECT_MESSAGE, event_kind::FILE_ATTACHMENT
        ),
        rusqlite::params![chat_id],
        |row| row.get(0),
    ).map_err(|e| format!("Failed to count messages: {}", e))?;
    Ok(count as usize)
}

/// DM peers the user has actually written to: chat identifiers of DirectMessage chats holding
/// at least one own message. The contact pickers list these, not every profile ever seen.
pub fn get_dm_contact_npubs() -> Result<Vec<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn.prepare(&format!(
        "SELECT show(c.chat_identifier) FROM chats c \
         WHERE c.chat_type = 0 AND EXISTS (\
             SELECT 1 FROM events e WHERE e.chat_id = c.id AND e.mine = 1 AND e.kind IN ({}, {}))",
        event_kind::PRIVATE_DIRECT_MESSAGE, event_kind::FILE_ATTACHMENT
    )).map_err(|e| format!("Failed to prepare DM contact query: {}", e))?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| format!("Failed to query DM contacts: {}", e))?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

/// Get PIVX payment events for a chat.
pub fn get_pivx_payments_for_chat(conversation_id: &str) -> Result<Vec<StoredEvent>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let chat_id: i64 = conn.query_row(
        "SELECT id FROM chats WHERE chat_identifier = hide(?1)",
        rusqlite::params![conversation_id], |row| row.get(0)
    ).map_err(|_| "Chat not found")?;

    let mut stmt = conn.prepare(
        "SELECT id, kind, chat_id, user_id, content, show_tags(tags), reference_id, \
         created_at, received_at, mine, pending, failed, wrapper_event_id, show(npub), NULL \
         FROM events WHERE chat_id = ?1 AND kind = ?2 ORDER BY created_at ASC, received_at ASC"
    ).map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt.query_map(
        rusqlite::params![chat_id, event_kind::APPLICATION_SPECIFIC as i32],
        parse_event_row,
    ).map_err(|e| format!("Failed to query: {}", e))?;

    let mut payments = Vec::new();
    for row in rows {
        let event = row.map_err(|e| format!("Failed to read event: {}", e))?;
        if event.tags.iter().any(|t| t.len() >= 2 && t[0] == "d" && t[1] == "pivx-payment") {
            payments.push(event);
        }
    }
    Ok(payments)
}

/// Get system events (member joined/left) for a chat.
///
/// Join/leave lines carry their member in `npub`, so a banned member's arrival is
/// dropped by the same rule that hides what they said. These have their OWN query —
/// the chat page never sees them — so filtering the message page alone left a wall of
/// "has joined" from accounts the client otherwise refuses to render.
pub fn get_system_events_for_chat(conversation_id: &str) -> Result<Vec<StoredEvent>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let chat_id: i64 = conn.query_row(
        "SELECT id FROM chats WHERE chat_identifier = hide(?1)",
        rusqlite::params![conversation_id], |row| row.get(0)
    ).map_err(|_| "Chat not found")?;

    let mut stmt = conn.prepare(
        &format!("SELECT id, kind, chat_id, user_id, content, show_tags(tags), reference_id, \
         created_at, received_at, mine, pending, failed, wrapper_event_id, show(npub), NULL \
         FROM events WHERE chat_id = ?1 AND kind = ?2{} ORDER BY created_at ASC, received_at ASC",
         ban_filter_sql(3))
    ).map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt.query_map(
        rusqlite::params![chat_id, event_kind::APPLICATION_SPECIFIC as i32, ban_param(&conn, chat_id)],
        parse_event_row,
    ).map_err(|e| format!("Failed to query: {}", e))?;

    let mut events = Vec::new();
    for row in rows {
        let event = row.map_err(|e| format!("Failed to read event: {}", e))?;
        if event.tags.iter().any(|t| t.len() >= 2 && t[0] == "d" && t[1] == "system-event") {
            events.push(event);
        }
    }
    drop(stmt);
    drop(conn);
    // A moderator's hide keeps the row (the member list folds Join/Leave lines) and only stops it showing.
    events.retain(|e| !crate::state::was_message_deleted(&e.id));
    // Join/Leave lines are kept even where they don't show: the member list reads them.
    let is_presence = |e: &StoredEvent| e.tags.iter().any(|t| t.len() >= 2 && t[0] == "event-type" && (t[1] == "0" || t[1] == "1"));
    if events.iter().any(is_presence) && !super::community::presence_lines_shown_in(conversation_id)? {
        events.retain(|e| !is_presence(e));
    }
    Ok(events)
}

// ============================================================================
// Event Read Operations
// ============================================================================

/// Helper to parse a SQLite row into a StoredEvent.
/// Message rows' text opened from at-rest sealing, as every reader shows it.
pub(super) fn open_message_contents(events: Vec<StoredEvent>) -> Vec<StoredEvent> {
    crate::crypto::open_batch(|at_rest| events.into_iter().map(|mut event| {
        if event.kind == event_kind::CHAT_MESSAGE || event.kind == event_kind::PRIVATE_DIRECT_MESSAGE {
            event.content = at_rest.open(event.content)
                .unwrap_or_else(|_| "[Decryption failed]".to_string());
        } else if event.kind == event_kind::FILE_ATTACHMENT {
            event.content = at_rest.open_or_keep(event.content);
        }
        event
    }).collect())
}

pub(super) fn parse_event_row(row: &rusqlite::Row) -> rusqlite::Result<StoredEvent> {
    let tags_json = super::hide::show_key(&row.get::<_, String>(5)?);
    let tags: Vec<Vec<String>> = serde_json::from_str(&tags_json).unwrap_or_default();

    let kind = row.get::<_, i32>(1)? as u16;
    let mut content = row.get::<_, Packed>(4)?.0;
    // A system line names its member in its text, which a sealed store hides.
    if kind == event_kind::APPLICATION_SPECIFIC && super::hide::is_hidden(&content) {
        content = super::hide::show_text(&content);
    }

    Ok(StoredEvent {
        id: row.get::<_, Packed>(0)?.0,
        kind,
        chat_id: row.get(2)?,
        user_id: row.get(3)?,
        content,
        tags,
        reference_id: row.get::<_, Option<Packed>>(6)?.map(|p| p.0),
        created_at: row.get::<_, i64>(7)? as u64,
        received_at: row.get::<_, i64>(8)? as u64,
        mine: row.get::<_, i32>(9)? != 0,
        pending: row.get::<_, i32>(10)? != 0,
        failed: row.get::<_, i32>(11)? != 0,
        wrapper_event_id: row.get::<_, Option<Packed>>(12)?.map(|p| p.0),
        npub: row.get(13)?,
        preview_metadata: row.get::<_, Option<Packed>>(14)?.map(|p| p.0),
    })
}

/// The community this chat's channel belongs to, or `None` for a DM.
///
/// Resolved once per query rather than joined per row: the ban predicate then
/// seeks `community_bans`' primary key instead of walking chats -> channels for
/// every candidate event.
fn community_of_chat(conn: &rusqlite::Connection, chat_id: i64) -> Option<String> {
    conn.prepare_cached(
        "SELECT cc.community_id FROM community_channels cc \
         JOIN chats c ON c.chat_identifier = cc.channel_id WHERE c.id = ?1",
    )
    .ok()?
    .query_row(rusqlite::params![chat_id], |r| r.get::<_, String>(0))
    .ok()
}

/// An id list as one JSON array parameter, read in SQL through `json_each(?)`: one statement
/// for any list length, so it prepares once per connection and stays cached.
pub(super) fn id_list_param(ids: &[String]) -> String {
    serde_json::to_string(ids).unwrap_or_else(|_| "[]".into())
}

/// Excludes a banned author's events BEFORE `LIMIT`.
///
/// A ban has to hide what they already posted, not just stop the next message —
/// and it has to do it here, in SQL. Filtering the page after it is fetched
/// returns fewer rows than asked for, which reads to the caller as "end of
/// history": backscroll stops early, and a wall of banned events hides
/// everything older than itself. `?{n}` is NULL for a DM, where the whole
/// predicate short-circuits.
pub(super) fn ban_filter_sql(param: usize) -> String {
    format!(
        " AND (?{param} IS NULL OR events.npub IS NULL OR events.npub NOT IN ( \
            SELECT hide(value) FROM json_each(?{param})))"
    )
}

/// The banned authors of a chat's community as a JSON array of npubs, the parameter
/// `ban_filter_sql` reads; `None` for a DM or a community with no bans. Bans are sealed at
/// rest, so SQL is handed the opened list, from the write-through cache.
pub(super) fn ban_param(conn: &rusqlite::Connection, chat_id: i64) -> Option<String> {
    banned_npubs_json(&community_of_chat(conn, chat_id)?)
}

fn banned_npubs_json(community_id: &str) -> Option<String> {
    use nostr_sdk::prelude::ToBech32;
    let set = super::community::banned_set(community_id);
    if set.is_empty() {
        return None;
    }
    let npubs: Vec<String> = set
        .iter()
        .filter_map(|b| nostr_sdk::prelude::PublicKey::from_slice(b).ok()?.to_bech32().ok())
        .collect();
    serde_json::to_string(&npubs).ok()
}

/// A banned member's votes go with their messages; they stay stored, for an un-ban.
fn drop_banned_votes(votes: &mut std::collections::HashMap<String, Vec<StoredEvent>>) -> Result<(), String> {
    if votes.is_empty() {
        return Ok(());
    }
    let conn = super::get_db_connection_guard_static()?;
    let mut banned = std::collections::HashMap::new();
    for list in votes.values_mut() {
        list.retain(|v| {
            let set = banned.entry(v.chat_id).or_insert_with(|| community_of_chat(&conn, v.chat_id).map(|c| super::community::banned_npubs(&c)).unwrap_or_default());
            v.npub.as_ref().is_none_or(|n| !set.contains(n))
        });
    }
    Ok(())
}

/// Every community's bans as `"<community_id> <npub>"` strings, for the all-chats unread count.
fn all_ban_pairs_json(conn: &rusqlite::Connection) -> String {
    use nostr_sdk::prelude::ToBech32;
    let communities: Vec<String> = conn
        .prepare_cached("SELECT DISTINCT community_id FROM community_bans")
        .and_then(|mut st| st.query_map([], |r| r.get::<_, String>(0)).map(|rows| rows.flatten().collect()))
        .unwrap_or_default();
    let mut pairs = Vec::new();
    for cid in communities {
        for b in super::community::banned_set(&cid).iter() {
            if let Some(npub) = nostr_sdk::prelude::PublicKey::from_slice(b).ok().and_then(|pk| pk.to_bech32().ok()) {
                pairs.push(format!("{cid} {npub}"));
            }
        }
    }
    serde_json::to_string(&pairs).unwrap_or_else(|_| "[]".into())
}

/// Get events for a chat with pagination, optionally filtered by kind.
/// Message/edit content is decrypted in one at-rest batch.
pub async fn get_events(
    chat_id: i64,
    kinds: Option<&[u16]>,
    limit: usize,
    offset: usize,
) -> Result<Vec<StoredEvent>, String> {
    let events: Vec<StoredEvent> = {
        let conn = super::get_db_connection_guard_static()?;
        let community = ban_param(&conn, chat_id);

        if let Some(k) = kinds {
            let kind_placeholders: String = (0..k.len())
                .map(|i| format!("?{}", i + 2))
                .collect::<Vec<_>>()
                .join(",");
            let limit_param = k.len() + 2;
            let offset_param = k.len() + 3;
            let community_param = k.len() + 4;

            let sql = format!(
                "SELECT id, kind, chat_id, user_id, content, show_tags(tags), reference_id, \
                 created_at, received_at, mine, pending, failed, wrapper_event_id, show(npub), preview_metadata \
                 FROM events WHERE chat_id = ?1 AND kind IN ({}){} \
                 ORDER BY created_at DESC, received_at DESC \
                 LIMIT ?{} OFFSET ?{}",
                kind_placeholders, ban_filter_sql(community_param), limit_param, offset_param
            );

            let mut stmt = conn.prepare_cached(&sql)
                .map_err(|e| format!("Failed to prepare events query: {}", e))?;

            match k.len() {
                1 => {
                    let rows = stmt.query_map(
                        rusqlite::params![chat_id, k[0] as i32, limit as i64, offset as i64, community],
                        parse_event_row
                    ).map_err(|e| format!("Failed to query events: {}", e))?;
                    rows.filter_map(|r| r.ok()).collect()
                },
                2 => {
                    let rows = stmt.query_map(
                        rusqlite::params![chat_id, k[0] as i32, k[1] as i32, limit as i64, offset as i64, community],
                        parse_event_row
                    ).map_err(|e| format!("Failed to query events: {}", e))?;
                    rows.filter_map(|r| r.ok()).collect()
                },
                3 => {
                    let rows = stmt.query_map(
                        rusqlite::params![chat_id, k[0] as i32, k[1] as i32, k[2] as i32, limit as i64, offset as i64, community],
                        parse_event_row
                    ).map_err(|e| format!("Failed to query events: {}", e))?;
                    rows.filter_map(|r| r.ok()).collect()
                },
                _ => return Err("Unsupported number of kinds".to_string()),
            }
        } else {
            let mut stmt = conn.prepare_cached(
                &format!("SELECT id, kind, chat_id, user_id, content, show_tags(tags), reference_id, \
                 created_at, received_at, mine, pending, failed, wrapper_event_id, show(npub), preview_metadata \
                 FROM events WHERE chat_id = ?1{} \
                 ORDER BY created_at DESC, received_at DESC \
                 LIMIT ?2 OFFSET ?3", ban_filter_sql(4))
            ).map_err(|e| format!("Failed to prepare events query: {}", e))?;

            let rows = stmt.query_map(
                rusqlite::params![chat_id, limit as i64, offset as i64, community],
                parse_event_row
            ).map_err(|e| format!("Failed to query events: {}", e))?;
            rows.filter_map(|r| r.ok()).collect()
        }
    };

    Ok(open_message_contents(events))
}

/// Get events that reference specific message IDs (reactions, edits).
pub async fn get_related_events(
    reference_ids: &[String],
) -> Result<Vec<StoredEvent>, String> {
    if reference_ids.is_empty() {
        return Ok(Vec::new());
    }

    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn.prepare_cached(
        "SELECT id, kind, chat_id, user_id, content, show_tags(tags), reference_id, \
         created_at, received_at, mine, pending, failed, wrapper_event_id, show(npub), preview_metadata \
         FROM events WHERE reference_id IN (SELECT pack(value) FROM json_each(?1)) \
         ORDER BY created_at ASC, received_at ASC",
    )
    .map_err(|e| format!("Failed to prepare related events query: {}", e))?;

    let events: Vec<StoredEvent> = stmt.query_map([id_list_param(reference_ids)], parse_event_row)
        .map_err(|e| format!("Failed to query related events: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(events)
}

/// Context data for a replied-to message.
pub struct ReplyContext {
    pub content: String,
    pub npub: Option<String>,
    pub has_attachment: bool,
    /// Extension of the attachment, when the replied-to message is a file, so
    /// the reply quote can label the type even when the target is off-screen.
    pub extension: Option<String>,
    /// The target's NIP-30 emoji tags — without them an off-screen quote
    /// renders raw `:shortcodes:` and nothing ever corrects it.
    pub emoji_tags: Vec<crate::types::EmojiTag>,
}

/// Fetch reply context for a list of message IDs.
pub async fn get_reply_contexts(
    message_ids: &[String],
) -> Result<std::collections::HashMap<String, ReplyContext>, String> {
    use std::collections::HashMap;

    if message_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let (events, edits) = {
        let conn = super::get_db_connection_guard_static()?;
        let ids = id_list_param(message_ids);

        // Query original messages (tags carry the file-type/name for attachment quotes)
        let mut stmt = conn
            .prepare_cached("SELECT id, kind, content, show(npub), show_tags(tags) FROM events WHERE id IN (SELECT pack(value) FROM json_each(?1))")
            .map_err(|e| format!("Failed to prepare reply context query: {}", e))?;

        let rows = stmt.query_map([&ids], |row| {
            Ok((row.get::<_, Packed>(0)?.0, row.get::<_, i32>(1)?,
                row.get::<_, Packed>(2)?.0, row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?))
        }).map_err(|e| format!("Failed to query reply contexts: {}", e))?;
        let events_result: Vec<_> = rows.filter_map(|r| r.ok()).collect();
        drop(stmt);

        // Query latest edits
        let mut edit_stmt = conn
            .prepare_cached(
                "SELECT reference_id, content, show_tags(tags), created_at FROM events \
                 WHERE kind = ?2 AND reference_id IN (SELECT pack(value) FROM json_each(?1))",
            )
            .map_err(|e| format!("Failed to prepare edit query: {}", e))?;
        let edit_rows = edit_stmt.query_map(rusqlite::params![&ids, event_kind::MESSAGE_EDIT as i32], |row| {
            Ok((row.get::<_, Packed>(0)?.0, row.get::<_, i64>(3)?.max(0) as u64, row.get::<_, Packed>(1)?.0,
                row.get::<_, Option<String>>(2)?))
        }).map_err(|e| format!("Failed to query edits: {}", e))?;
        let edits_result: Vec<_> = edit_rows.filter_map(|r| r.ok()).collect();

        (events_result, edits_result)
    };

    // Batch the file replies' attachments (one query, not one per reply) for the extension below.
    let file_ids: Vec<String> = events.iter()
        .filter(|(_, kind, _, _, _)| *kind == event_kind::FILE_ATTACHMENT as i32)
        .map(|(id, _, _, _, _)| id.clone())
        .collect();
    let atts_by_event = super::attachments::get_attachments_for_events(&file_ids).unwrap_or_default();

    // Decrypt and build contexts
    let mut contexts = HashMap::new();
    crate::crypto::open_batch(|at_rest| {
        let parse_tags = |json: &Option<String>| -> Vec<Vec<String>> {
            json.as_deref().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default()
        };
        // The revision on screen, picked as the message loader picks it.
        let mut newest: HashMap<String, Vec<(u64, Option<String>, String, Option<String>)>> = HashMap::new();
        for (ref_id, secs, content, tags) in edits {
            let at = secs * 1000 + ms_tag(&parse_tags(&tags));
            let held = newest.entry(ref_id).or_default();
            if held.first().is_none_or(|h| h.0 < at) {
                held.clear();
            }
            if held.first().is_none_or(|h| h.0 == at) {
                held.push((at, None, content, tags));
            }
        }
        let latest_edits: HashMap<String, (String, Option<String>)> = newest
            .into_iter()
            .filter_map(|(id, mut held)| {
                if held.len() > 1 {
                    for h in &mut held {
                        h.1 = at_rest.open(h.2.clone()).ok();
                    }
                    held.sort_by(|a, b| {
                        let marks = |t: &Option<String>| {
                            let tags = parse_tags(t);
                            let text = crate::text_spans::from_stored(&tags, a.1.as_deref().unwrap_or_default());
                            let emoji = crate::types::EmojiTag::extract_from_stored(&tags);
                            let (e, s) = crate::types::revision_marks(&emoji, &text);
                            (e.into_iter().map(|(c, u)| (c.to_string(), u.to_string())).collect::<Vec<_>>(), s)
                        };
                        a.1.cmp(&b.1).then_with(|| marks(&a.3).cmp(&marks(&b.3)))
                    });
                }
                held.into_iter().next().map(|(_, _, content, tags)| (id, (content, tags)))
            })
            .collect();

        for (id, kind, original_content, npub, tags) in events {
            let has_attachment = kind == event_kind::FILE_ATTACHMENT as i32;
            let latest_edit = latest_edits.get(&id);
            let content_to_decrypt = latest_edit
                .map(|(c, _)| c.clone())
                .unwrap_or(original_content);

            // Same rule as the message loader: an edit's tags replace the
            // original's, so the quote's emoji match the content it shows.
            let parse_emoji = |json: &Option<String>| -> Vec<crate::types::EmojiTag> {
                json.as_deref()
                    .and_then(|t| serde_json::from_str::<Vec<Vec<String>>>(t).ok())
                    .map(|parsed| crate::types::EmojiTag::extract_from_stored(&parsed))
                    .unwrap_or_default()
            };
            let emoji_tags = match latest_edit {
                Some((_, edit_tags)) => parse_emoji(edit_tags),
                None => parse_emoji(&tags),
            };

            let decrypted_content = if kind == event_kind::CHAT_MESSAGE as i32
                || kind == event_kind::PRIVATE_DIRECT_MESSAGE as i32
            {
                at_rest.open(content_to_decrypt)
                    .unwrap_or_else(|_| "[Decryption failed]".to_string())
            } else {
                String::new()
            };

            // The first attachment's extension lets the quote show the file type. From the table, with a
            // legacy-tag fallback for an un-backfilled pre-migration row.
            let extension = if has_attachment {
                atts_by_event.get(&id)
                    .and_then(|atts| atts.first())
                    .map(|a| a.extension.to_lowercase())
                    .filter(|e| !e.is_empty())
                    .or_else(|| tags.as_deref()
                        .and_then(|t| serde_json::from_str::<Vec<Vec<String>>>(t).ok())
                        .and_then(|parsed| parsed.into_iter()
                            .find(|t| t.first().map(|k| k == "attachments").unwrap_or(false))
                            .and_then(|t| t.into_iter().nth(1)))
                        .and_then(|json| serde_json::from_str::<Vec<serde_json::Value>>(&json).ok())
                        .and_then(|atts| atts.into_iter().next())
                        .and_then(|a| a.get("extension").and_then(|e| e.as_str()).map(str::to_lowercase))
                        .filter(|e| !e.is_empty()))
            } else {
                None
            };

            contexts.insert(id, ReplyContext { content: decrypted_content, npub, has_attachment, extension, emoji_tags });
        }
    });

    Ok(contexts)
}

/// Populate reply context for a PAGE of messages in one query — the sync/back-page
/// counterpart to [`populate_reply_context`]. Every path that emits a message straight to
/// the UI must resolve the quote first: the frontend renders the emitted payload, and a
/// reply whose parent lies outside the rendered window has no other source for it (a
/// parent inside the window is resolved from memory instead). Messages whose parent isn't
/// persisted yet are left untouched.
pub async fn populate_reply_contexts(messages: Vec<&mut Message>) -> Result<(), String> {
    let ids: Vec<String> = messages
        .iter()
        .filter(|m| !m.replied_to.is_empty())
        .map(|m| m.replied_to.clone())
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    let contexts = get_reply_contexts(&ids).await?;
    for message in messages {
        if let Some(ctx) = contexts.get(&message.replied_to) {
            message.replied_to_content = Some(ctx.content.clone());
            message.replied_to_npub = ctx.npub.clone();
            message.replied_to_has_attachment = Some(ctx.has_attachment);
            message.replied_to_attachment_extension = ctx.extension.clone();
            message.replied_to_emoji_tags = if ctx.emoji_tags.is_empty() { None } else { Some(ctx.emoji_tags.clone()) };
        }
    }
    Ok(())
}

/// Populate reply context for a single message.
/// Used for real-time messages that don't go through get_message_views.
pub async fn populate_reply_context(message: &mut Message) -> Result<(), String> {
    if message.replied_to.is_empty() {
        return Ok(());
    }

    let contexts = get_reply_contexts(std::slice::from_ref(&message.replied_to)).await?;

    if let Some(ctx) = contexts.get(&message.replied_to) {
        message.replied_to_content = Some(ctx.content.clone());
        message.replied_to_npub = ctx.npub.clone();
        message.replied_to_has_attachment = Some(ctx.has_attachment);
        message.replied_to_attachment_extension = ctx.extension.clone();
        message.replied_to_emoji_tags = if ctx.emoji_tags.is_empty() { None } else { Some(ctx.emoji_tags.clone()) };
    }

    Ok(())
}

/// Whether `event_id` is one of our own messages (`mine = 1`). A reply to our
/// own message is an implicit ping, so notifications treat it like a direct
/// @mention (breaks through a muted channel). Missing row → not ours → false.
pub fn is_own_event(event_id: &str) -> bool {
    let Ok(conn) = super::get_db_connection_guard_static() else {
        return false;
    };
    conn.query_row(
        "SELECT mine FROM events WHERE id = pack(?1)",
        [event_id],
        |row| row.get::<_, i64>(0),
    )
    .map(|mine| mine == 1)
    .unwrap_or(false)
}

// ============================================================================
// Message Views — compose full Messages from events + reactions + edits
// ============================================================================

/// Extract a single tag value from raw tags JSON without full allocation.
fn extract_tag_from_json(tags_json: &str, key: &str) -> Option<String> {
    if tags_json.len() <= 2 { return None; }
    let pattern = format!("[\"{}\"", key);
    if !tags_json.contains(&pattern) { return None; }
    let tags: Vec<Vec<String>> = serde_json::from_str(tags_json).ok()?;
    tags.into_iter()
        .find(|tag| tag.first().map(|s| s.as_str()) == Some(key))
        .and_then(|tag| tag.into_iter().nth(1))
}

/// A stored message's time in ms from raw tags JSON, as [`StoredEvent::timestamp_ms`] reads it.
/// A stored row whose NIP-40 expiry has passed: gone for every reader, swept or not.
pub(super) fn expired_json(tags_json: &str, now_secs: u64) -> bool {
    extract_tag_from_json(tags_json, "expiration").and_then(|s| s.parse::<u64>().ok()).is_some_and(|exp| exp <= now_secs)
}

/// A game invite stored before this second no longer previews or badges.
fn stale_invite_secs() -> i64 {
    (crate::clock::now_ms().saturating_sub(crate::xdc_state::invite::GUEST_IDLE_MS) / 1000) as i64
}

pub(super) fn stored_at_ms(created_at: u64, tags_json: &str) -> u64 {
    let ms = extract_tag_from_json(tags_json, "ms").and_then(|s| s.parse::<u64>().ok()).filter(|ms| *ms <= 999);
    created_at * 1000 + ms.unwrap_or(0)
}


/// A stored reaction author written as 64-char hex (an early v2 ingest) reads
/// back as the npub the frontend contract expects — self-heals old rows with no
/// migration; a bech32 or unknown value passes through untouched.
fn normalize_reaction_author(author: String) -> String {
    if author.len() == 64 && author.bytes().all(|b| b.is_ascii_hexdigit()) {
        if let Ok(pk) = nostr_sdk::prelude::PublicKey::from_hex(&author) {
            use nostr_sdk::prelude::ToBech32;
            let Ok(npub) = pk.to_bech32();
            return npub;
        }
    }
    author
}
/// Extract the NIP-30 `["emoji", shortcode, url]` URL from a stored
/// reaction's tags. The reaction's content must be `:shortcode:` form
/// and the matching tag's shortcode must agree — otherwise we get the
/// URL of a stray emoji tag that doesn't actually represent the
/// reaction's chosen emoji.
fn extract_reaction_emoji_url(tags: &[Vec<String>], content: &str) -> Option<String> {
    if !content.starts_with(':') || !content.ends_with(':') || content.len() < 3 {
        return None;
    }
    let sc = &content[1..content.len() - 1];
    tags.iter().find_map(|t| {
        if t.len() >= 3 && t[0] == "emoji" && t[1] == sc {
            Some(t[2].clone())
        } else {
            None
        }
    })
}

/// Extract a NIP-10 reply reference ("e" tag with "reply" marker at position 3).
fn extract_reply_tag_from_json(tags_json: &str) -> Option<String> {
    if tags_json.len() <= 2 { return None; }
    if !tags_json.contains("[\"e\"") { return None; }
    let tags: Vec<Vec<String>> = serde_json::from_str(tags_json).ok()?;
    tags.into_iter()
        .find(|tag| {
            tag.first().map(|s| s.as_str()) == Some("e")
                && tag.get(3).map(|s| s.as_str()) == Some("reply")
        })
        .and_then(|tag| tag.into_iter().nth(1))
}

/// Get message events with reactions, edits, and attachments composed.
///
/// This is the main "get messages" function. Queries events, fetches related
/// reactions/edits, parses attachments, applies edits, resolves reply context.
pub async fn get_message_views(
    chat_id: i64,
    limit: usize,
    offset: usize,
) -> Result<Vec<Message>, String> {
    // Step 1: Get message events (kind 9, 14, 15)
    let message_kinds = [event_kind::CHAT_MESSAGE, event_kind::PRIVATE_DIRECT_MESSAGE, event_kind::FILE_ATTACHMENT];
    let message_events = get_events(chat_id, Some(&message_kinds), limit, offset).await?;

    compose_message_views(message_events).await
}

/// Compose Message views from already-fetched message events (kind 9/14/15):
/// fetch related reactions/edits, parse attachments, apply edits, resolve reply
/// context. Shared by `get_message_views` (offset pager) and `get_messages_around`
/// (anchored window). Input order is preserved in the output.
pub(super) async fn compose_message_views(message_events: Vec<StoredEvent>) -> Result<Vec<Message>, String> {
    use std::collections::HashMap;

    if message_events.is_empty() {
        return Ok(Vec::new());
    }

    // Step 2: Get related events (reactions, edits)
    let message_ids: Vec<String> = message_events.iter().map(|e| e.id.clone()).collect();
    let related_events = get_related_events(&message_ids).await?;

    let mut reactions_by_msg: HashMap<String, Vec<Reaction>> = HashMap::new();
    let mut edits_by_msg: HashMap<String, Vec<FoldedEdit>> = HashMap::new();
    let mut updates_by_msg: HashMap<String, FoldedUpdate> = HashMap::new();
    let mut votes_by_msg: HashMap<String, Vec<StoredEvent>> = HashMap::new();

    crate::crypto::open_batch(|at_rest| {
        for event in related_events {
            if let Some(ref_id) = &event.reference_id {
                match event.kind {
                    crate::polls::KIND_POLL_VOTE => votes_by_msg.entry(ref_id.clone()).or_default().push(event),
                    k if k == event_kind::REACTION && crate::types::is_renderable_reaction(&event.content) => {
                        let emoji_url = extract_reaction_emoji_url(&event.tags, &event.content);
                        let reaction = Reaction {
                            id: event.id.clone(),
                            reference_id: ref_id.clone(),
                            author_id: normalize_reaction_author(event.npub.clone().unwrap_or_default()),
                            emoji: event.content.clone(),
                            emoji_url,
                        };
                        // Rows predating the (author, emoji) rule — or written by a client
                        // that never had it — must not resurrect a double count on reload.
                        let slot = reactions_by_msg.entry(ref_id.clone()).or_default();
                        if !slot.iter().any(|r| r.same_slot(&reaction)) {
                            slot.push(reaction);
                        }
                    }
                    k if k == event_kind::MESSAGE_EDIT => {
                        let decrypted = at_rest.open(event.content.clone())
                            .unwrap_or_else(|_| event.content.clone());
                        let edit_emoji = crate::types::EmojiTag::extract_from_stored(&event.tags);
                        let edit_spans = crate::text_spans::from_stored(&event.tags, &decrypted);
                        edits_by_msg.entry(ref_id.clone()).or_default().push((event.created_at * 1000 + ms_tag(&event.tags), decrypted, edit_emoji, edit_spans));
                    }
                    k if k == event_kind::COMPONENT_UPDATE => {
                        let update = FoldedUpdate::read(&event, at_rest);
                        if updates_by_msg.get(ref_id).is_none_or(|held| held.at < update.at) {
                            updates_by_msg.insert(ref_id.clone(), update);
                        }
                    }
                    _ => {}
                }
            }
        }
    });

    for edits in edits_by_msg.values_mut() {
        settle_edits(edits);
    }

    drop_banned_votes(&mut votes_by_msg)?;

    // Step 3: Attachments from the dedicated table (batched), with a legacy-tag fallback for any
    // file event not represented in the table (an un-backfilled pre-migration row).
    let attach_ids: Vec<String> = message_events.iter()
        .filter(|e| e.kind == event_kind::FILE_ATTACHMENT || e.kind == event_kind::CHAT_MESSAGE)
        .map(|e| e.id.clone())
        .collect();
    let mut attachments_by_msg = super::attachments::get_attachments_for_events(&attach_ids)
        .unwrap_or_default();
    for event in &message_events {
        if event.kind != event_kind::FILE_ATTACHMENT && event.kind != event_kind::CHAT_MESSAGE {
            continue;
        }
        if attachments_by_msg.contains_key(&event.id) {
            continue;
        }
        if let Some(json) = event.get_tag("attachments") {
            if let Ok(atts) = serde_json::from_str::<Vec<Attachment>>(json) {
                if !atts.is_empty() {
                    attachments_by_msg.insert(event.id.clone(), atts);
                }
            }
        }
    }

    // Step 4: Compose Message structs
    let mut messages = Vec::with_capacity(message_events.len());
    for event in message_events {
        let replied_to = event.get_reply_reference().unwrap_or("").to_string();
        let at = event.timestamp_ms();
        let reactions = reactions_by_msg.remove(&event.id).unwrap_or_default();
        let attachments = attachments_by_msg.remove(&event.id).unwrap_or_default();

        let original_content = if event.kind == event_kind::FILE_ATTACHMENT {
            file_caption(&event.content, &attachments)
        } else {
            event.content.clone()
        };

        // Edits carry their own emoji tags; the newest edit's tags win so the
        // displayed (latest) content renders its custom emoji, not the original's.
        let original_emoji = crate::types::EmojiTag::extract_from_stored(&event.tags);
        let original_spans = crate::text_spans::from_stored(&event.tags, &original_content);
        let last_edit = edits_by_msg.get(&event.id).and_then(|e| e.last()).map_or(0, |(ts, ..)| *ts);
        let (mut content, edited, edit_history, mut emoji_tags, mut text_spans) = if let Some(edits) = edits_by_msg.remove(&event.id) {
            let mut history = Vec::with_capacity(edits.len() + 1);
            history.push(crate::types::EditEntry { content: original_content.clone(), edited_at: at });
            for (ts, c, _, _) in &edits {
                history.push(crate::types::EditEntry { content: c.clone(), edited_at: *ts });
            }
            let (latest, latest_emoji, latest_spans) = edits.last()
                .map(|(_, c, e, s)| (c.clone(), e.clone(), s.clone()))
                .unwrap_or_else(|| (original_content.clone(), original_emoji.clone(), original_spans.clone()));
            (latest, true, Some(history), latest_emoji, latest_spans)
        } else {
            (original_content, false, None, original_emoji, original_spans)
        };
        let stored_wire = crate::components::Wire::from_tags(event.tags.iter().map(Vec::as_slice));
        let (components, updated_at) = FoldedUpdate::apply(updates_by_msg.remove(&event.id), last_edit, &mut content, &mut emoji_tags, &mut text_spans)
            .unwrap_or((stored_wire, 0));

        let preview_metadata = event.preview_metadata
            .and_then(|json| serde_json::from_str(&crate::crypto::maybe_decrypt_text(&json)).ok());

        let addressed_bots = extract_bot_tags(&event.tags);
        let expiration = extract_expiration_tag(&event.tags);
        let poll = stored_poll(&event.tags, votes_by_msg.remove(&event.id).unwrap_or_default());
        messages.push(Message {
            expiration,
            id: event.id, content, replied_to,
            replied_to_content: None, replied_to_npub: None, replied_to_has_attachment: None,
            replied_to_attachment_extension: None, replied_to_emoji_tags: None,
            preview_metadata, attachments, reactions, at,
            pending: event.pending, failed: event.failed, mine: event.mine,
            npub: event.npub, wrapper_event_id: event.wrapper_event_id,
            edited, edit_history,
            emoji_tags,
            addressed_bots,
            text_spans,
            role_mentions: crate::community::mentions::from_stored(&event.tags),
            here: is_here(&event.tags),
            title: None,
            thread: None,
            forum_tags: Vec::new(),
            writer: carried_by_writer(&event.tags),
            unauthorized: held_unauthorized(&event.tags),
            poll,
            xdc_info: crate::xdc_state::InfoLine::from_tags(event.tags.iter().map(Vec::as_slice)).map(Box::new),
            xdc_invite: crate::xdc_state::invite::Invite::from_tags(event.tags.iter().map(Vec::as_slice)).map(Box::new),
            components,
            updated_at,
        });
    }

    // Rows whose NIP-40 expiry passed while out of STATE (app closed, chat
    // unopened) must never reach a renderer — strip them here, at the single
    // DB→Message chokepoint, and purge their remnants in the background.
    crate::self_destruct::strip_expired(&mut messages);

    let mut threads = super::threads::threads_for(&message_ids)?;
    for msg in &mut messages {
        super::threads::apply(msg, &mut threads);
    }
    super::threads::apply_states(&mut messages)?;

    // Step 5: Reply context
    let reply_ids: Vec<String> = messages.iter()
        .filter(|m| !m.replied_to.is_empty())
        .map(|m| m.replied_to.clone())
        .collect();

    if !reply_ids.is_empty() {
        let contexts = get_reply_contexts(&reply_ids).await?;
        for msg in &mut messages {
            if let Some(ctx) = contexts.get(&msg.replied_to) {
                msg.replied_to_content = Some(ctx.content.clone());
                msg.replied_to_npub = ctx.npub.clone();
                msg.replied_to_has_attachment = Some(ctx.has_attachment);
                msg.replied_to_attachment_extension = ctx.extension.clone();
                msg.replied_to_emoji_tags = if ctx.emoji_tags.is_empty() { None } else { Some(ctx.emoji_tags.clone()) };
            }
        }
    }

    Ok(messages)
}

/// Anchored (random-access) message window: load `before` messages up to and
/// including the anchor, plus `after` messages strictly newer than it. O(window)
/// regardless of how deep the anchor sits in the chat — unlike the offset pager,
/// which is O(depth) to reach a far-back message.
///
/// Returns ASC by `created_at` (oldest first), composed with reactions/edits/
/// attachments. Errs if the anchor id isn't in the DB so the caller can fall back.
/// One message by its id, composed exactly as the pagers compose theirs —
/// attachments, reactions, edits and reply context — with the chat it was said
/// in. A citation names a message, never the room, so the room comes back too.
///
/// `None` is an ordinary answer: a citation outlives its message (a delete, a
/// moderation hide, an expiry, or simply history this account never synced),
/// and a resolver that errored on absence would make every one of those a fault.
pub async fn get_message_by_id(message_id: &str) -> Result<Option<(String, Message)>, String> {
    let kinds = [event_kind::CHAT_MESSAGE, event_kind::PRIVATE_DIRECT_MESSAGE, event_kind::FILE_ATTACHMENT]
        .map(|k| k.to_string())
        .join(",");
    let found = {
        let conn = super::get_db_connection_guard_static()?;
        // Column order matches `parse_event_row`; the chat identifier rides along at 15.
        let sql = format!(
            "SELECT e.id, e.kind, e.chat_id, e.user_id, e.content, show_tags(e.tags), e.reference_id, \
             e.created_at, e.received_at, e.mine, e.pending, e.failed, e.wrapper_event_id, show(e.npub), \
             e.preview_metadata, show(c.chat_identifier) \
             FROM events e JOIN chats c ON c.id = e.chat_id \
             WHERE e.id = pack(?1) AND e.kind IN ({kinds})"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("prepare get_message_by_id: {e}"))?;
        stmt.query_row(rusqlite::params![message_id], |r| Ok((parse_event_row(r)?, r.get::<_, String>(15)?)))
            .optional()
            .map_err(|e| format!("query get_message_by_id: {e}"))?
    };
    let Some((mut event, chat_identifier)) = found else { return Ok(None) };
    if event.kind == event_kind::CHAT_MESSAGE || event.kind == event_kind::PRIVATE_DIRECT_MESSAGE {
        event.content = crate::crypto::open_batch(|at_rest| at_rest.open(event.content))
            .unwrap_or_else(|_| "[Decryption failed]".to_string());    } else if event.kind == event_kind::FILE_ATTACHMENT {
        event.content = crate::crypto::open_batch(|at_rest| at_rest.open_or_keep(event.content));
    }
    Ok(compose_message_views(vec![event]).await?.pop().map(|m| (chat_identifier, m)))
}

/// Where a message is on this device: the chat it was said in, or whether it was deleted here.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct MessageLocation {
    pub chat: Option<String>,
    pub deleted: bool,
}

/// Locate a message without opening its content. A banned author's message reads as absent,
/// as it does on screen.
pub fn locate_message(message_id: &str) -> Result<MessageLocation, String> {
    let conn = super::get_db_connection_guard_static()?;
    let found = conn
        .query_row(
            "SELECT show(c.chat_identifier), e.chat_id, show(e.npub) FROM events e JOIN chats c ON c.id = e.chat_id \
             WHERE e.id = pack(?1) AND e.kind IN (9, 14, 15)",
            rusqlite::params![message_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Option<String>>(2)?)),
        )
        .optional()
        .map_err(|e| format!("query locate_message: {e}"))?;
    let chat = found.and_then(|(chat, chat_id, npub)| {
        let banned = npub.as_deref().and_then(|n| nostr_sdk::prelude::PublicKey::parse(n).ok()).is_some_and(|author| {
            community_of_chat(&conn, chat_id).is_some_and(|c| super::community::banned_set(&c).contains(&author.to_bytes()))
        });
        (!banned).then_some(chat)
    });
    let deleted = chat.is_none()
        && conn
            .query_row("SELECT 1 FROM deleted_messages WHERE event_id = pack(?1)", rusqlite::params![message_id], |_| Ok(()))
            .optional()
            .map_err(|e| format!("query locate_message tombstone: {e}"))?
            .is_some();
    Ok(MessageLocation { chat, deleted })
}

pub async fn get_messages_around(
    chat_id: i64,
    anchor_id: &str,
    before: usize,
    after: usize,
) -> Result<Vec<Message>, String> {
    let message_kinds = [event_kind::CHAT_MESSAGE, event_kind::PRIVATE_DIRECT_MESSAGE, event_kind::FILE_ATTACHMENT];

    let message_events: Vec<StoredEvent> = {
        let conn = super::get_db_connection_guard_static()?;
        let community = ban_param(&conn, chat_id);

        // Resolve the anchor's FULL sort key (created_at, received_at, rowid). Paging by created_at
        // alone wedges on a wall of equal timestamps (a message burst): the query keeps returning the
        // same newest-N of the cluster, so back-paging stalls before reaching older history. The
        // (received_at, rowid) tiebreak — rowid being the unique final key — gives a strict total
        // order, so every page steps strictly past the previous, through any same-timestamp cluster.
        let (anchor_at, anchor_rt, anchor_rowid): (i64, i64, i64) = conn.query_row(
            "SELECT created_at, received_at, rowid FROM events WHERE id = pack(?1)",
            rusqlite::params![anchor_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        ).map_err(|e| format!("Anchor message not found: {}", e))?;

        // Kinds occupy ?2..?4; then ?5 created_at, ?6 received_at, ?7 rowid, ?8 limit.
        let kind_placeholders: String = (0..message_kinds.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");
        let cols = "id, kind, chat_id, user_id, content, tags, reference_id, \
                    created_at, received_at, mine, pending, failed, wrapper_event_id, show(npub), preview_metadata";

        // Older incl. anchor: strict key <= anchor key; newest-first then reverse to ASC.
        let older_sql = format!(
            "SELECT {} FROM events WHERE chat_id = ?1 AND kind IN ({}) \
             AND (created_at < ?5 OR (created_at = ?5 AND (received_at < ?6 \
                  OR (received_at = ?6 AND rowid <= ?7)))) \
             {} ORDER BY created_at DESC, received_at DESC, rowid DESC LIMIT ?8",
            cols, kind_placeholders, ban_filter_sql(9)
        );
        let mut older_stmt = conn.prepare(&older_sql)
            .map_err(|e| format!("Failed to prepare older window query: {}", e))?;
        let older_rows = older_stmt.query_map(
            rusqlite::params![
                chat_id,
                message_kinds[0] as i32, message_kinds[1] as i32, message_kinds[2] as i32,
                anchor_at, anchor_rt, anchor_rowid, before as i64, community
            ],
            parse_event_row,
        ).map_err(|e| format!("Failed to query older window: {}", e))?;
        let mut older: Vec<StoredEvent> = older_rows.filter_map(|r| r.ok()).collect();
        older.reverse(); // DESC -> ASC

        // Newer: strictly after the anchor key.
        let newer_sql = format!(
            "SELECT {} FROM events WHERE chat_id = ?1 AND kind IN ({}) \
             AND (created_at > ?5 OR (created_at = ?5 AND (received_at > ?6 \
                  OR (received_at = ?6 AND rowid > ?7)))) \
             {} ORDER BY created_at ASC, received_at ASC, rowid ASC LIMIT ?8",
            cols, kind_placeholders, ban_filter_sql(9)
        );
        let mut newer_stmt = conn.prepare(&newer_sql)
            .map_err(|e| format!("Failed to prepare newer window query: {}", e))?;
        let newer_rows = newer_stmt.query_map(
            rusqlite::params![
                chat_id,
                message_kinds[0] as i32, message_kinds[1] as i32, message_kinds[2] as i32,
                anchor_at, anchor_rt, anchor_rowid, after as i64, community
            ],
            parse_event_row,
        ).map_err(|e| format!("Failed to query newer window: {}", e))?;
        let newer: Vec<StoredEvent> = newer_rows.filter_map(|r| r.ok()).collect();

        older.into_iter().chain(newer).collect()
    };

    // Decrypt message content (mirror get_events).
    let decrypted: Vec<StoredEvent> = crate::crypto::open_batch(|at_rest| message_events.into_iter().map(|mut event| {
        if event.kind == event_kind::CHAT_MESSAGE || event.kind == event_kind::PRIVATE_DIRECT_MESSAGE {
            event.content = at_rest.open(event.content)
                .unwrap_or_else(|_| "[Decryption failed]".to_string());
        } else if event.kind == event_kind::FILE_ATTACHMENT {
            event.content = at_rest.open_or_keep(event.content);
        }
        event
    }).collect());

    compose_message_views(decrypted).await
}

/// Where a message sits in its chat: how many messages sort after it and how many there are,
/// in the order and under the ban filter `get_messages_around` uses. None when it isn't held.
#[derive(serde::Serialize, Debug, PartialEq, Eq)]
pub struct MessagePosition {
    pub newer: usize,
    pub total: usize,
}

pub fn get_message_position(chat_id: i64, anchor_id: &str) -> Result<Option<MessagePosition>, String> {
    use rusqlite::OptionalExtension;
    let k = [event_kind::CHAT_MESSAGE, event_kind::PRIVATE_DIRECT_MESSAGE, event_kind::FILE_ATTACHMENT].map(|k| k as i32);
    let conn = super::get_db_connection_guard_static()?;
    let community = ban_param(&conn, chat_id);
    let Some((at, rt, rowid)) = conn.query_row(
        "SELECT created_at, received_at, rowid FROM events WHERE id = pack(?1) AND chat_id = ?2",
        rusqlite::params![anchor_id, chat_id],
        |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, row.get::<_, i64>(2)?)),
    ).optional().map_err(|e| format!("Failed to find message: {}", e))? else {
        return Ok(None);
    };
    let kinds = "chat_id = ?1 AND kind IN (?2, ?3, ?4)";
    let newer: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM events WHERE {kinds} \
             AND (created_at > ?5 OR (created_at = ?5 AND (received_at > ?6 OR (received_at = ?6 AND rowid > ?7)))){}",
            ban_filter_sql(8)
        ),
        rusqlite::params![chat_id, k[0], k[1], k[2], at, rt, rowid, community],
        |row| row.get(0),
    ).map_err(|e| format!("Failed to count messages: {}", e))?;
    let total: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM events WHERE {kinds}{}", ban_filter_sql(5)),
        rusqlite::params![chat_id, k[0], k[1], k[2], community],
        |row| row.get(0),
    ).map_err(|e| format!("Failed to count messages: {}", e))?;
    Ok(Some(MessagePosition { newer: newer as usize, total: total as usize }))
}

/// When the message `newer` places from the newest was sent (ms, to the second), in the order and
/// under the ban filter of `get_message_position`. None past the oldest.
pub fn get_message_time_at(chat_id: i64, newer: usize) -> Result<Option<u64>, String> {
    use rusqlite::OptionalExtension;
    let k = [event_kind::CHAT_MESSAGE, event_kind::PRIVATE_DIRECT_MESSAGE, event_kind::FILE_ATTACHMENT].map(|k| k as i32);
    let conn = super::get_db_connection_guard_static()?;
    let community = ban_param(&conn, chat_id);
    conn.query_row(
        &format!(
            "SELECT created_at FROM events WHERE chat_id = ?1 AND kind IN (?2, ?3, ?4){} \
             ORDER BY created_at DESC, received_at DESC, rowid DESC LIMIT 1 OFFSET ?6",
            ban_filter_sql(5)
        ),
        rusqlite::params![chat_id, k[0], k[1], k[2], community, newer as i64],
        |row| row.get::<_, i64>(0),
    ).optional()
        .map(|at| at.map(|s| s.max(0) as u64 * 1000))
        .map_err(|e| format!("Failed to read message time: {}", e))
}

/// Get the last message for ALL chats in a single batch query.
/// Optimized for app startup (chat list sidebar).
pub async fn get_all_chats_last_messages() -> Result<std::collections::HashMap<String, Vec<Message>>, String> {
    use std::collections::HashMap;

    // Step 1: each chat's newest message. The query returns every message of the chat's newest
    // second and the ms tag picks among them, as the chat view orders them: a preview that differs
    // from the view's newest leaves a read marker it can't find, and the chat badges unread.
    // CROSS JOIN pins the chats outermost: without statistics the planner starts from every message.
    let message_events: Vec<(String, StoredEvent, String)> = {
        let conn = super::get_db_connection_guard_static()?;
        let mut stmt = conn.prepare(
            "WITH newest AS MATERIALIZED ( \
                 SELECT c.id, show(c.chat_identifier) AS chat_identifier, ( \
                     SELECT e2.created_at FROM events e2 WHERE e2.chat_id = c.id \
                     AND e2.kind IN (?1, ?2, ?3) AND instr(e2.tags, '[\"unauthorized\"]') = 0 \
                     AND NOT (e2.created_at < ?4 AND instr(e2.tags, '[\"xdc-invite\"') > 0) \
                     ORDER BY e2.created_at DESC LIMIT 1) AS at \
                 FROM chats c WHERE c.chat_type != 1) \
             SELECT n.chat_identifier, \
             e.id, e.kind, e.chat_id, e.user_id, e.content, show_tags(e.tags), e.reference_id, \
             e.created_at, e.received_at, e.mine, e.pending, e.failed, e.wrapper_event_id, show(e.npub), e.preview_metadata, e.rowid \
             FROM newest n CROSS JOIN events e ON e.chat_id = n.id AND e.created_at = n.at \
             WHERE e.kind IN (?1, ?2, ?3) AND instr(e.tags, '[\"unauthorized\"]') = 0 \
             AND NOT (e.created_at < ?4 AND instr(e.tags, '[\"xdc-invite\"') > 0)"
        ).map_err(|e| format!("Failed to prepare: {}", e))?;

        let rows = stmt.query_map(
            rusqlite::params![
                event_kind::CHAT_MESSAGE as i32,
                event_kind::PRIVATE_DIRECT_MESSAGE as i32,
                event_kind::FILE_ATTACHMENT as i32,
                stale_invite_secs()
            ],
            |row| {
                let chat_id: String = row.get(0)?;
                let tags_json: String = row.get(6)?;
                let event = StoredEvent {
                    id: row.get::<_, Packed>(1)?.0, kind: row.get::<_, i32>(2)? as u16,
                    chat_id: row.get(3)?, user_id: row.get(4)?, content: row.get::<_, Packed>(5)?.0,
                    tags: Vec::new(), // Deferred — parsed on-demand
                    reference_id: row.get::<_, Option<Packed>>(7)?.map(|p| p.0),
                    created_at: row.get::<_, i64>(8)? as u64, received_at: row.get::<_, i64>(9)? as u64,
                    mine: row.get::<_, i32>(10)? != 0, pending: row.get::<_, i32>(11)? != 0,
                    failed: row.get::<_, i32>(12)? != 0, wrapper_event_id: row.get::<_, Option<Packed>>(13)?.map(|p| p.0),
                    npub: row.get(14)?, preview_metadata: row.get::<_, Option<Packed>>(15)?.map(|p| p.0),
                };
                Ok((chat_id, event, tags_json, row.get::<_, i64>(16)?))
            }
        ).map_err(|e| format!("Failed to query: {}", e))?;
        let mut newest: HashMap<String, ((u64, u64, i64), StoredEvent, String)> = HashMap::new();
        for (chat_id, event, tags_json, rowid) in rows.filter_map(|r| r.ok()) {
            let key = (stored_at_ms(event.created_at, &tags_json), event.received_at, rowid);
            match newest.get(&chat_id) {
                Some((held, _, _)) if *held >= key => {}
                _ => { newest.insert(chat_id, (key, event, tags_json)); }
            }
        }
        newest.into_iter().map(|(chat_id, (_, event, tags_json))| (chat_id, event, tags_json)).collect()
    };

    if message_events.is_empty() {
        return Ok(HashMap::new());
    }

    // Step 2: Related events (reactions, edits)
    let message_ids: Vec<String> = message_events.iter().map(|(_, e, _)| e.id.clone()).collect();
    let related_events = get_related_events(&message_ids).await?;

    let mut reactions_by_msg: HashMap<String, Vec<Reaction>> = HashMap::new();
    let mut edits_by_msg: HashMap<String, Vec<FoldedEdit>> = HashMap::new();
    let mut updates_by_msg: HashMap<String, FoldedUpdate> = HashMap::new();

    crate::crypto::open_batch(|at_rest| {
        for event in related_events {
            if let Some(ref_id) = &event.reference_id {
                match event.kind {
                    k if k == event_kind::REACTION && crate::types::is_renderable_reaction(&event.content) => {
                        let emoji_url = extract_reaction_emoji_url(&event.tags, &event.content);
                        let reaction = Reaction {
                            id: event.id.clone(), reference_id: ref_id.clone(),
                            author_id: normalize_reaction_author(event.npub.clone().unwrap_or_default()),
                            emoji: event.content.clone(),
                            emoji_url,
                        };
                        // Rows predating the (author, emoji) rule — or written by a client
                        // that never had it — must not resurrect a double count on reload.
                        let slot = reactions_by_msg.entry(ref_id.clone()).or_default();
                        if !slot.iter().any(|r| r.same_slot(&reaction)) {
                            slot.push(reaction);
                        }
                    }
                    k if k == event_kind::MESSAGE_EDIT => {
                        let decrypted = at_rest.open(event.content.clone())
                            .unwrap_or_else(|_| event.content.clone());
                        let edit_emoji = crate::types::EmojiTag::extract_from_stored(&event.tags);
                        let edit_spans = crate::text_spans::from_stored(&event.tags, &decrypted);
                        edits_by_msg.entry(ref_id.clone()).or_default().push((event.created_at * 1000 + ms_tag(&event.tags), decrypted, edit_emoji, edit_spans));
                    }
                    k if k == event_kind::COMPONENT_UPDATE => {
                        let update = FoldedUpdate::read(&event, at_rest);
                        if updates_by_msg.get(ref_id).is_none_or(|held| held.at < update.at) {
                            updates_by_msg.insert(ref_id.clone(), update);
                        }
                    }
                    _ => {}
                }
            }
        }
    });
    for edits in edits_by_msg.values_mut() {
        settle_edits(edits);
    }

    // Step 3: Attachments from the dedicated table (batched), with a legacy-tag fallback.
    let attach_ids: Vec<String> = message_events.iter()
        .filter(|(_, e, _)| e.kind == event_kind::FILE_ATTACHMENT || e.kind == event_kind::CHAT_MESSAGE)
        .map(|(_, e, _)| e.id.clone())
        .collect();
    let mut attachments_by_msg = super::attachments::get_attachments_for_events(&attach_ids)
        .unwrap_or_default();
    for (_, event, tags_json) in &message_events {
        if event.kind != event_kind::FILE_ATTACHMENT && event.kind != event_kind::CHAT_MESSAGE {
            continue;
        }
        if attachments_by_msg.contains_key(&event.id) {
            continue;
        }
        if let Some(val) = extract_tag_from_json(tags_json, "attachments") {
            if let Ok(atts) = serde_json::from_str::<Vec<Attachment>>(&val) {
                if !atts.is_empty() {
                    attachments_by_msg.insert(event.id.clone(), atts);
                }
            }
        }
    }

    // Step 4: Compose Messages grouped by chat_identifier
    let mut result: HashMap<String, Vec<Message>> = HashMap::new();

    crate::crypto::open_batch(|at_rest| {
        for (chat_identifier, event, tags_json) in message_events {
            let reactions = reactions_by_msg.remove(&event.id).unwrap_or_default();
            let attachments = attachments_by_msg.remove(&event.id).unwrap_or_default();
            let replied_to = extract_reply_tag_from_json(&tags_json).unwrap_or_default();

            // Decrypt content
            let original_content = if event.kind == event_kind::CHAT_MESSAGE
                || event.kind == event_kind::PRIVATE_DIRECT_MESSAGE
            {
                at_rest.open(event.content.clone())
                    .unwrap_or_else(|_| "[Decryption failed]".to_string())
            } else if event.kind == event_kind::FILE_ATTACHMENT {
                file_caption(&at_rest.open_or_keep(event.content.clone()), &attachments)
            } else {
                String::new()
            };

            let stored_tags = serde_json::from_str::<Vec<Vec<String>>>(&tags_json).unwrap_or_default();
            let original_emoji = crate::types::EmojiTag::extract_from_stored(&stored_tags);
            let original_spans = crate::text_spans::from_stored(&stored_tags, &original_content);
            let addressed_bots = extract_bot_tags(&stored_tags);
            let expiration = extract_expiration_tag(&stored_tags);
            // Newest edit's emoji and colour tags win so the latest content renders correctly.
            let last_edit = edits_by_msg.get(&event.id).and_then(|e| e.last()).map_or(0, |(ts, ..)| *ts);
            let (mut content, edited, edit_history, mut emoji_tags, mut text_spans) = if let Some(edits) = edits_by_msg.remove(&event.id) {
                let (latest, latest_emoji, latest_spans) = edits.last()
                    .map(|(_, c, e, s)| (c.clone(), e.clone(), s.clone()))
                    .unwrap_or_else(|| (original_content.clone(), original_emoji.clone(), original_spans.clone()));
                let history: Vec<crate::types::EditEntry> = std::iter::once(crate::types::EditEntry {
                    content: original_content, edited_at: event.created_at * 1000,
                }).chain(edits.into_iter().map(|(ts, c, _, _)| crate::types::EditEntry { content: c, edited_at: ts }))
                .collect();
                (latest, true, Some(history), latest_emoji, latest_spans)
            } else {
                (original_content, false, None, original_emoji, original_spans)
            };
            let stored_wire = crate::components::Wire::from_tags(stored_tags.iter().map(Vec::as_slice));
            let (components, updated_at) = FoldedUpdate::apply(updates_by_msg.remove(&event.id), last_edit, &mut content, &mut emoji_tags, &mut text_spans)
                .unwrap_or((stored_wire, 0));

            let preview_metadata = event.preview_metadata
                .and_then(|json| serde_json::from_str(&at_rest.open_or_keep(json)).ok());

            result.entry(chat_identifier).or_default().push(Message {
                expiration,
                id: event.id, content, replied_to,
                replied_to_content: None, replied_to_npub: None, replied_to_has_attachment: None,
                replied_to_attachment_extension: None, replied_to_emoji_tags: None,
                preview_metadata, attachments, reactions, at: stored_at_ms(event.created_at, &tags_json),
                pending: event.pending, failed: event.failed, mine: event.mine,
                npub: event.npub, wrapper_event_id: event.wrapper_event_id,
                edited, edit_history,
                emoji_tags,
                addressed_bots,
                text_spans,
                role_mentions: crate::community::mentions::from_stored(&stored_tags),
                here: is_here(&stored_tags),
                title: None,
                thread: None,
                forum_tags: Vec::new(),
                writer: carried_by_writer(&stored_tags),
                unauthorized: held_unauthorized(&stored_tags),
                poll: stored_poll(&stored_tags, Vec::new()),
                xdc_info: crate::xdc_state::InfoLine::from_tags(stored_tags.iter().map(Vec::as_slice)).map(Box::new),
                xdc_invite: crate::xdc_state::invite::Invite::from_tags(stored_tags.iter().map(Vec::as_slice)).map(Box::new),
                components,
                updated_at,
            });
        }
    });

    let mut threads = super::threads::threads_for(&message_ids)?;
    for msg in result.values_mut().flatten() {
        super::threads::apply(msg, &mut threads);
    }
    for msgs in result.values_mut() {
        super::threads::apply_states(msgs)?;
    }

    // Step 5: Reply context — the openChat pre-paint renders this boot last-message
    // synchronously (before the richer get_message_views load lands), so without
    // context here a reply shows its quote only on the second open.
    let reply_ids: Vec<String> = result.values()
        .flatten()
        .filter(|m| !m.replied_to.is_empty())
        .map(|m| m.replied_to.clone())
        .collect();

    if !reply_ids.is_empty() {
        let contexts = get_reply_contexts(&reply_ids).await?;
        for msg in result.values_mut().flatten() {
            if let Some(ctx) = contexts.get(&msg.replied_to) {
                msg.replied_to_content = Some(ctx.content.clone());
                msg.replied_to_npub = ctx.npub.clone();
                msg.replied_to_has_attachment = Some(ctx.has_attachment);
                msg.replied_to_attachment_extension = ctx.extension.clone();
                msg.replied_to_emoji_tags = if ctx.emoji_tags.is_empty() { None } else { Some(ctx.emoji_tags.clone()) };
            }
        }
    }

    // An expired self-destruct as a chat's last message must not flash in the
    // chat list — strip + background-purge; the preview shows empty until the
    // next boot resolves the prior message, same as a mid-session sweep.
    for msgs in result.values_mut() {
        crate::self_destruct::strip_expired(msgs);
    }

    Ok(result)
}

/// Holds for an event `e` that is not a reply inside a text Channel's thread. Those are read in
/// their thread, so they neither badge the Channel nor mark it read. A Forum's comments still do:
/// their post has a `threads` row of its own.
fn in_channel(e: &str) -> String {
    format!(
        "NOT EXISTS (SELECT 1 FROM threads th WHERE th.event_id = {e}.id AND th.root <> th.event_id \
         AND NOT EXISTS (SELECT 1 FROM threads tp WHERE tp.event_id = th.root))"
    )
}

/// The most unread a chat is counted to. Badges stop at 99+, and a channel never opened would
/// otherwise have its whole history read on every recount.
pub const UNREAD_COUNT_CAP: i64 = 1000;

/// Per-chat unread count, computed straight from the DB so it's correct even when only the last
/// message is in RAM (the boot state). Mirrors the in-memory walk-back exactly: unread = non-mine
/// messages newer than the most recent "anchor" (our own message OR the `last_read` marker,
/// whichever is latest). A never-read chat (empty `last_read`, no own message) counts all its
/// non-mine messages. Returns `chat_identifier → count`; chats with 0 unread are omitted.
/// CHAT-level muted/blocked filtering is left to the caller (it lives in RAM state, cheaply).
/// SENDER-level filtering happens here: a message whose author's DM is muted or whose profile
/// is blocked never counts, in any chat — muting a person silences their community messages too.
/// A member BANNED from a community likewise stops counting there: a ban that still badges the
/// channel sends the reader to look for a message the client will not render.
pub async fn unread_counts() -> Result<std::collections::HashMap<String, u32>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let bans = all_ban_pairs_json(&conn);
    // Anchor: newest own message, or the chat's `last_read` event of any kind. An unset marker is
    // '' and must not match a stray empty-id event row. A max per kind reads
    // the end of idx_events_unread rather than the whole chat; MATERIALIZED runs each CTE once.
    // A "Mark as Unread" from a chosen message (`unread_from`) replaces the anchor: everything from
    // that message's second on counts (its whole second, like the anchor), own replies after it
    // notwithstanding. Seconds are integers, so `>= anchor + 1` is the `> anchor` cutoff in a form
    // the index can range-seek either way.
    let mut stmt = conn
        .prepare_cached(
            &format!(
            "WITH anchors AS MATERIALIZED ( \
                SELECT c.id AS chat_id, c.chat_identifier AS chat_identifier, MAX( \
                    COALESCE((SELECT MAX(created_at) FROM events WHERE chat_id = c.id AND mine = 1 AND kind = ?1 AND {mine}), 0), \
                    COALESCE((SELECT MAX(created_at) FROM events WHERE chat_id = c.id AND mine = 1 AND kind = ?2 AND {mine}), 0), \
                    COALESCE((SELECT MAX(created_at) FROM events WHERE chat_id = c.id AND mine = 1 AND kind = ?3 AND {mine}), 0), \
                    COALESCE((SELECT created_at FROM events WHERE c.last_read != '' AND id = pack(c.last_read) AND chat_id = c.id), 0) \
                ) AS anchor_ts, \
                (SELECT created_at FROM events WHERE c.unread_from != '' AND id = pack(c.unread_from) AND chat_id = c.id) AS from_ts \
                FROM chats c \
             ), \
             counts AS MATERIALIZED ( \
                SELECT a.chat_identifier AS chat_identifier, ( \
                    SELECT COUNT(*) FROM (SELECT 1 FROM events e \
                    WHERE e.chat_id = a.chat_id AND e.mine = 0 AND e.kind IN (?1, ?2, ?3) AND {theirs} \
                      AND e.created_at >= COALESCE(a.from_ts, a.anchor_ts + 1) \
                      AND instr(e.tags, '[\"unauthorized\"]') = 0 \
                      AND NOT (e.created_at < ?6 AND instr(e.tags, '[\"xdc-invite\"') > 0) \
                      AND (e.npub IS NULL OR e.npub NOT IN ( \
                            SELECT chat_identifier FROM chats WHERE muted = 1 \
                            UNION \
                            SELECT npub FROM profiles WHERE is_blocked = 1)) \
                      AND NOT EXISTS ( \
                            SELECT 1 FROM community_channels cc \
                            WHERE cc.channel_id = a.chat_identifier \
                              AND (cc.community_id || ' ' || show(e.npub)) IN (SELECT value FROM json_each(?5))) \
                    LIMIT ?4) \
                ) AS unread \
                FROM anchors a \
             ) \
             SELECT show(chat_identifier), unread FROM counts WHERE unread > 0",
            mine = in_channel("events"),
            theirs = in_channel("e"),
        ))
        .map_err(|e| format!("prepare unread_counts: {e}"))?;
    let rows = stmt
        .query_map(
            rusqlite::params![
                event_kind::CHAT_MESSAGE as i32,
                event_kind::PRIVATE_DIRECT_MESSAGE as i32,
                event_kind::FILE_ATTACHMENT as i32,
                UNREAD_COUNT_CAP,
                bans,
                stale_invite_secs()
            ],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u32)),
        )
        .map_err(|e| format!("query unread_counts: {e}"))?;
    let mut out = std::collections::HashMap::new();
    for r in rows.flatten() {
        out.insert(r.0, r.1);
    }
    Ok(out)
}

/// Unread count for a SINGLE chat, same semantics as [`unread_counts`]. The RAM cache calls this to
/// reconcile one chat (open / delete / retreat) without recomputing every chat's count.
pub async fn unread_count_for_chat(chat_identifier: &str) -> Result<u32, String> {
    let conn = super::get_db_connection_guard_static()?;
    let bans = super::community::community_id_for_channel(chat_identifier)
        .ok()
        .flatten()
        .and_then(|cid| banned_npubs_json(&cid));
    let count: i64 = conn
        .prepare_cached(
            // `unread_counts`' anchor for one chat, computed once so the count range-seeks the index.
            &format!(
            "WITH a AS MATERIALIZED ( \
                SELECT c.id AS chat_id, MAX( \
                    COALESCE((SELECT MAX(created_at) FROM events WHERE chat_id = c.id AND mine = 1 AND kind = ?1 AND {mine}), 0), \
                    COALESCE((SELECT MAX(created_at) FROM events WHERE chat_id = c.id AND mine = 1 AND kind = ?2 AND {mine}), 0), \
                    COALESCE((SELECT MAX(created_at) FROM events WHERE chat_id = c.id AND mine = 1 AND kind = ?3 AND {mine}), 0), \
                    COALESCE((SELECT created_at FROM events WHERE c.last_read != '' AND id = pack(c.last_read) AND chat_id = c.id), 0) \
                ) AS anchor_ts, \
                (SELECT created_at FROM events WHERE c.unread_from != '' AND id = pack(c.unread_from) AND chat_id = c.id) AS from_ts \
                FROM chats c WHERE c.chat_identifier = hide(?4) \
             ) \
             SELECT COUNT(*) FROM (SELECT 1 FROM a JOIN events e ON e.chat_id = a.chat_id AND e.mine = 0 AND e.kind IN (?1, ?2, ?3) AND {theirs} \
               AND e.created_at >= COALESCE(a.from_ts, a.anchor_ts + 1) \
             WHERE instr(e.tags, '[\"unauthorized\"]') = 0 \
               AND NOT (e.created_at < ?7 AND instr(e.tags, '[\"xdc-invite\"') > 0) \
               AND (e.npub IS NULL OR e.npub NOT IN ( \
                     SELECT chat_identifier FROM chats WHERE muted = 1 \
                     UNION \
                     SELECT npub FROM profiles WHERE is_blocked = 1)) \
               AND (?5 IS NULL OR e.npub IS NULL OR e.npub NOT IN (SELECT hide(value) FROM json_each(?5))) \
             LIMIT ?6)",
            mine = in_channel("events"),
            theirs = in_channel("e"),
        ))
        .and_then(|mut stmt| {
            stmt.query_row(
                rusqlite::params![
                    event_kind::CHAT_MESSAGE as i32,
                    event_kind::PRIVATE_DIRECT_MESSAGE as i32,
                    event_kind::FILE_ATTACHMENT as i32,
                    chat_identifier,
                    bans,
                    UNREAD_COUNT_CAP,
                    stale_invite_secs()
                ],
                |row| row.get(0),
            )
        })
        .map_err(|e| format!("query unread_count_for_chat: {e}"))?;
    Ok(count as u32)
}

/// What [`compute_unread_anchor`] decided a chat's read marker should become to surface its newest
/// contact message as unread. Computed from the full DB history (RAM may hold only a preview
/// message for an unopened community).
#[derive(Debug, PartialEq)]
pub enum UnreadMark {
    /// Nothing to surface: no contact message, or a strictly-newer own message (we spoke last).
    NoOp,
    /// Reset to the never-read anchor: the target is the chat's earliest message.
    Clear,
    /// Retreat `last_read` to this event id (the newest message in a strictly earlier second).
    Anchor(String),
}

/// Decide how to mark `chat_identifier` unread. Anchors on the newest message strictly before the
/// newest contact message's second — the count query compares whole seconds with a strict `>`, so a
/// same-second anchor would leave the target on the boundary and it would read as caught-up.
pub async fn compute_unread_anchor(chat_identifier: &str) -> Result<UnreadMark, String> {
    let conn = super::get_db_connection_guard_static()?;
    let (k0, k1, k2) = (
        event_kind::CHAT_MESSAGE as i32,
        event_kind::PRIVATE_DIRECT_MESSAGE as i32,
        event_kind::FILE_ATTACHMENT as i32,
    );
    // Newest non-mine message second (the target) and newest overall (to detect we spoke last).
    let (target_ts, newest_ts): (Option<i64>, Option<i64>) = conn
        .query_row(
            &format!("SELECT MAX(CASE WHEN e.mine = 0 THEN e.created_at END), MAX(e.created_at) \
             FROM events e JOIN chats c ON e.chat_id = c.id \
             WHERE c.chat_identifier = hide(?1) AND e.kind IN (?2, ?3, ?4) AND {}", in_channel("e")),
            rusqlite::params![chat_identifier, k0, k1, k2],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| format!("unread anchor target: {e}"))?;

    let target_ts = match target_ts {
        Some(t) => t,
        None => return Ok(UnreadMark::NoOp), // no contact message to surface
    };
    if newest_ts.is_some_and(|n| n > target_ts) {
        return Ok(UnreadMark::NoOp); // a strictly-newer own message → we spoke last
    }

    let anchor_id: Option<String> = conn
        .query_row(
            &format!("SELECT unpack(e.id) FROM events e JOIN chats c ON e.chat_id = c.id \
             WHERE c.chat_identifier = hide(?1) AND e.kind IN (?2, ?3, ?4) AND e.created_at < ?5 AND {} \
             ORDER BY e.created_at DESC LIMIT 1", in_channel("e")),
            rusqlite::params![chat_identifier, k0, k1, k2, target_ts],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("unread anchor prev: {e}"))?;

    Ok(match anchor_id {
        Some(id) => UnreadMark::Anchor(id),
        None => UnreadMark::Clear,
    })
}

/// The read marker that leaves `chat_identifier` fully caught up: its newest contact message,
/// from the full DB history (RAM may hold no message at all for a channel never opened). `None`
/// when no contact message exists. The count query reads whole seconds, so same-second
/// neighbours of the marker read as caught up too.
pub async fn newest_contact_message_id(chat_identifier: &str) -> Result<Option<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row(
        "SELECT unpack(e.id) FROM events e JOIN chats c ON e.chat_id = c.id \
         WHERE c.chat_identifier = hide(?1) AND e.mine = 0 AND e.kind IN (?2, ?3, ?4) \
         ORDER BY e.created_at DESC LIMIT 1",
        rusqlite::params![
            chat_identifier,
            event_kind::CHAT_MESSAGE as i32,
            event_kind::PRIVATE_DIRECT_MESSAGE as i32,
            event_kind::FILE_ATTACHMENT as i32
        ],
        |row| row.get(0),
    )
    .optional()
    .map_err(|e| format!("newest contact message: {e}"))
}

/// A stored event's second, `None` when this device doesn't hold it.
pub async fn event_created_at(id: &str) -> Result<Option<u64>, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row("SELECT created_at FROM events WHERE id = pack(?1)", rusqlite::params![id], |row| row.get::<_, i64>(0))
        .optional()
        .map(|t| t.map(|t| t.max(0) as u64))
        .map_err(|e| format!("event second: {e}"))
}

/// The newest contact message sent at or before `secs`, with its second.
pub async fn contact_message_at_or_before(chat_identifier: &str, secs: u64) -> Result<Option<(String, u64)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row(
        "SELECT unpack(e.id), e.created_at FROM events e JOIN chats c ON e.chat_id = c.id \
         WHERE c.chat_identifier = hide(?1) AND e.mine = 0 AND e.kind IN (?2, ?3, ?4) AND e.created_at <= ?5 \
         ORDER BY e.created_at DESC LIMIT 1",
        rusqlite::params![
            chat_identifier,
            event_kind::CHAT_MESSAGE as i32,
            event_kind::PRIVATE_DIRECT_MESSAGE as i32,
            event_kind::FILE_ATTACHMENT as i32,
            secs as i64
        ],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?.max(0) as u64)),
    )
    .optional()
    .map_err(|e| format!("contact message before: {e}"))
}

/// The oldest contact message sent at or after `secs`.
pub async fn contact_message_at_or_after(chat_identifier: &str, secs: u64) -> Result<Option<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row(
        "SELECT unpack(e.id) FROM events e JOIN chats c ON e.chat_id = c.id \
         WHERE c.chat_identifier = hide(?1) AND e.mine = 0 AND e.kind IN (?2, ?3, ?4) AND e.created_at >= ?5 \
         ORDER BY e.created_at ASC LIMIT 1",
        rusqlite::params![
            chat_identifier,
            event_kind::CHAT_MESSAGE as i32,
            event_kind::PRIVATE_DIRECT_MESSAGE as i32,
            event_kind::FILE_ATTACHMENT as i32,
            secs as i64
        ],
        |row| row.get(0),
    )
    .optional()
    .map_err(|e| format!("contact message after: {e}"))
}

/// Drain a sync loop's pending message batch into one transaction. The shared flush for the
/// segment-flush pattern: bulk loops COLLECT message saves and call this at delete barriers +
/// loop end (a batched save committing AFTER a delete it originally preceded would resurrect
/// the deleted row — flushing first preserves wire order). Session-guarded HERE so every bulk
/// path gets the same swap-safety: on a stale session the batch is DROPPED, never written
/// into the next account's DB (the caller's loop is about to bail anyway).
pub async fn flush_message_batch(
    chat_id: &str,
    pending: &mut Vec<&Message>,
    session: &std::sync::Arc<crate::db::Session>,
) {
    crate::db::scoped(async move {
        if pending.is_empty() {
            return;
        }
        if !session.is_live() {
            pending.clear();
            return;
        }
        if let Err(e) = save_messages_batch(chat_id, pending).await {
            crate::log_warn!("[DB] batch flush failed for {}: {}", chat_id, e);
        }
        pending.clear();
    })
    .await
}

/// Batch save messages for a chat — one transaction for the whole slice.
pub async fn save_chat_messages(chat_id: &str, messages: &[Message]) -> Result<(), String> {
    if messages.is_empty() {
        return Ok(());
    }
    let refs: Vec<&Message> = messages.iter().collect();
    save_messages_batch(chat_id, &refs).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stored_event::SystemEventType;

    static TEST_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(71000);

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
        // Each test rebinds to a fresh per-account DB; the row-id caches are per-account, so a stale
        // entry (e.g. a shared author npub) would point into the prior test's DB and FK-fail the insert.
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

    fn now_secs() -> u64 {
        web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap().as_secs()
    }

    #[tokio::test]
    async fn a_message_saved_again_as_it_stands_writes_nothing() {
        let (_tmp, _guard) = init_test_db();
        let writes = || -> i64 { crate::db::get_write_connection_guard_static().unwrap().query_row("SELECT total_changes()", [], |r| r.get(0)).unwrap() };
        let mut m = Message {
            id: "ab".repeat(32),
            content: "hello".into(),
            at: 1_700_000_000_000,
            npub: Some(make_test_npub(90_050)),
            replied_to: "cd".repeat(32),
            wrapper_event_id: Some("ef".repeat(32)),
            pending: true,
            ..Default::default()
        };
        save_message("resave_chat", &m).await.unwrap();
        let before = writes();
        save_message("resave_chat", &m).await.unwrap();
        m.wrapper_event_id = None;
        save_message("resave_chat", &m).await.unwrap();
        assert_eq!(writes(), before);
        m.pending = false;
        save_message("resave_chat", &m).await.unwrap();
        assert_eq!(writes(), before + 1);
        let stored: (i64, Option<String>) = crate::db::get_db_connection_guard_static().unwrap()
            .query_row("SELECT pending, unpack(wrapper_event_id) FROM events WHERE id = pack(?1)", [&m.id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(stored, (0, Some("ef".repeat(32))));
    }

    /// A page of synced replies must come out of the batch resolver carrying their quotes.
    /// The sync/promote paths emit straight to the UI, and the renderer falls back to the
    /// in-memory parent only when the parent is inside the rendered window — so a reply to
    /// an OLDER message renders with no quote at all unless the backend resolved it here.
    /// Reopening the chat re-reads through `get_message_views` (which resolves), which is
    /// why the bug looked like "replies lose their context until you reopen".
    #[tokio::test]
    async fn batch_resolver_fills_quotes_for_a_synced_page() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_reply_batch";
        let author = make_test_npub(90_001);

        // An older, already-persisted parent (the case with no in-memory fallback).
        let mut parent = Message::default();
        parent.id = "parent_evt".to_string();
        parent.content = "the original message".to_string();
        parent.npub = Some(author.clone());
        parent.at = now_secs() - 5_000;
        save_message(chat, &parent).await.unwrap();

        // The freshly-synced page: a reply to it, plus an unrelated message.
        let mut reply = Message::default();
        reply.id = "reply_evt".to_string();
        reply.content = "replying now".to_string();
        reply.replied_to = "parent_evt".to_string();
        reply.at = now_secs();
        let mut plain = Message::default();
        plain.id = "plain_evt".to_string();
        plain.content = "unrelated".to_string();
        plain.at = now_secs();
        // A reply whose parent this device has never seen must stay empty, not fabricate a quote.
        let mut orphan = Message::default();
        orphan.id = "orphan_evt".to_string();
        orphan.replied_to = "never_seen_evt".to_string();
        orphan.at = now_secs();

        populate_reply_contexts(vec![&mut reply, &mut plain, &mut orphan]).await.unwrap();

        assert_eq!(
            reply.replied_to_content.as_deref(),
            Some("the original message"),
            "the synced reply carries its parent's content"
        );
        assert_eq!(reply.replied_to_npub.as_deref(), Some(author.as_str()), "and its parent's author");
        assert!(plain.replied_to_content.is_none(), "a non-reply is untouched");
        assert!(orphan.replied_to_content.is_none(), "an unresolvable parent leaves the quote empty");
    }

    /// A moderation citation names a message id and nothing else, so the room
    /// has to come back with it.
    #[tokio::test]
    async fn a_message_resolves_by_id_with_the_chat_it_was_said_in() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_resolve_by_id";
        let author = make_test_npub(91_001);

        let mut msg = Message::default();
        msg.id = "cited_evt".to_string();
        msg.content = "the line a rule matched".to_string();
        msg.npub = Some(author.clone());
        msg.at = now_secs();
        save_message(chat, &msg).await.unwrap();

        let (found_chat, found) = get_message_by_id("cited_evt").await.unwrap().expect("stored message resolves");
        assert_eq!(found_chat, chat, "the citation gets the room back, not just the message");
        assert_eq!(found.content, "the line a rule matched", "and the text, so a mod log can quote it");
        assert_eq!(found.npub.as_deref(), Some(author.as_str()));
    }

    /// A citation outlives its message: deletes, moderation hides, expiry, or
    /// history this device never synced. Absence is an answer, not a fault — a
    /// resolver that errored would turn every one of those into a failure.
    #[tokio::test]
    async fn a_message_locates_its_chat_and_nothing_else_does() {
        let (_tmp, _guard) = init_test_db();
        save_message("npub1locate", &Message { id: "locate_me".into(), content: "hi".into(), at: 1_000_000, ..Default::default() })
            .await.unwrap();
        let here = |chat: &str| MessageLocation { chat: Some(chat.into()), deleted: false };
        assert_eq!(locate_message("locate_me").unwrap(), here("npub1locate"));
        assert_eq!(locate_message("never_stored").unwrap(), MessageLocation::default());
        let cid = crate::db::id_cache::get_chat_id_by_identifier("npub1locate").unwrap();
        save_edit_event("an_edit", "locate_me", "hello", &[], &[], cid, None, "npub1x").await.unwrap();
        assert_eq!(locate_message("an_edit").unwrap(), MessageLocation::default(), "an edit is not a message to jump to");
        delete_event("locate_me").await.unwrap();
        add_message_tombstone("locate_me").unwrap();
        assert_eq!(locate_message("locate_me").unwrap(), MessageLocation { chat: None, deleted: true });
    }

    /// A row a page served from the store, never loaded into memory, still finds its chat,
    /// so it can be deleted like any other.
    #[tokio::test]
    async fn a_message_outside_memory_still_finds_its_chat() {
        let (_tmp, _guard) = init_test_db();
        save_message("channel_paged", &Message { id: "paged_in".into(), content: "hi".into(), at: 1_000_000, ..Default::default() })
            .await.unwrap();
        assert!(crate::state::STATE.lock().await.find_message("paged_in").is_none());
        assert_eq!(crate::VectorCore.message_chat("paged_in").await.unwrap(), "channel_paged");
        assert!(crate::VectorCore.message_chat("never_stored").await.is_err());
    }

    #[tokio::test]
    async fn a_missing_message_resolves_to_none_rather_than_erroring() {
        let (_tmp, _guard) = init_test_db();
        assert!(get_message_by_id("never_stored_evt").await.unwrap().is_none());
    }

    /// One blob rides many messages — a forward, a re-post, or forty accounts
    /// posting the same image, which is the case most worth seeing whole.
    #[tokio::test]
    async fn an_attachment_hash_finds_every_message_that_carried_it() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_same_blob";
        let hash = "cc".repeat(32);

        // `Message.at` is MILLISECONDS: seconds-apart values collapse to one
        // created_at and leave the order to chance.
        let now_ms = now_secs() * 1000;
        for (id, at) in [("blob_older", now_ms - 500_000), ("blob_newer", now_ms)] {
            let mut msg = Message::default();
            msg.id = id.to_string();
            msg.npub = Some(make_test_npub(92_001));
            msg.at = at;
            msg.attachments = vec![crate::types::Attachment {
                id: hash.clone(),
                extension: "png".into(),
                name: "poster.png".into(),
                ..Default::default()
            }];
            save_message(chat, &msg).await.unwrap();
        }

        let carriers = crate::db::attachments::events_with_attachment_hash(&hash).unwrap();
        assert_eq!(carriers, vec!["blob_newer", "blob_older"], "every carrier, newest first");

        // Same instant, which is what a raid looks like: the order must still be
        // total rather than whatever the join happens to yield.
        for id in ["tie_a", "tie_b"] {
            let mut msg = Message::default();
            msg.id = id.to_string();
            msg.npub = Some(make_test_npub(92_002));
            msg.at = now_ms;
            msg.attachments = vec![crate::types::Attachment { id: hash.clone(), ..Default::default() }];
            save_message(chat, &msg).await.unwrap();
        }
        let a = crate::db::attachments::events_with_attachment_hash(&hash).unwrap();
        let b = crate::db::attachments::events_with_attachment_hash(&hash).unwrap();
        assert_eq!(a, b, "a same-instant cluster orders the same way every read");
        assert_eq!(a.len(), 4, "and every carrier is still listed");
        assert!(
            crate::db::attachments::events_with_attachment_hash(&"ab".repeat(32)).unwrap().is_empty(),
            "a hash nobody posted finds nothing"
        );
    }

    /// An empty page (or one with no replies at all) must not query or error — the sync path
    /// calls this for every page, most of which carry no replies.
    #[tokio::test]
    async fn batch_resolver_is_a_noop_without_replies() {
        let (_tmp, _guard) = init_test_db();
        populate_reply_contexts(vec![]).await.unwrap();
        let mut plain = Message::default();
        plain.id = "solo".to_string();
        populate_reply_contexts(vec![&mut plain]).await.unwrap();
        assert!(plain.replied_to_content.is_none());
    }

    // C-H2: a presence (join/leave) persisted from HISTORY must keep its authenticated timestamp so it
    // sorts where it happened, not at ingest-time "now"; a future-dated one is clamped so it can't jump
    // ahead of real activity.
    #[tokio::test]
    async fn system_event_stamps_authenticated_time_clamped_to_now() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ch2_timestamp";
        let before = now_secs();
        let past = before - 100_000;

        save_system_event_at("ev_past", chat, SystemEventType::MemberJoined, "npubX", None, past, None, None).await.unwrap();
        save_system_event_at("ev_future", chat, SystemEventType::MemberJoined, "npubX", None, before + 100_000, None, None).await.unwrap();
        let after = now_secs();

        let evs = get_system_events_for_chat(chat).unwrap();
        let past_ev = evs.iter().find(|e| e.id == "ev_past").expect("past event saved");
        assert_eq!(past_ev.created_at, past, "historical join keeps its real (authenticated) timestamp");

        let fut_ev = evs.iter().find(|e| e.id == "ev_future").expect("future event saved");
        assert!(fut_ev.created_at >= before && fut_ev.created_at <= after,
            "future-dated event clamped to local now ({} not in {}..={})", fut_ev.created_at, before, after);
    }

    // Delete-affordance resolution must work on paged-out rows: the events table is the
    // fallback source for (chat, mine, author) when a message isn't STATE-resident.
    #[tokio::test]
    async fn event_delete_context_resolves_from_db() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1contactdc";

        let mine_msg = Message { id: "dc_mine".into(), content: "x".into(), at: 1_000, mine: true, ..Default::default() };
        let theirs = Message {
            id: "dc_theirs".into(), content: "y".into(), at: 2_000, mine: false,
            npub: Some("npub1sender".to_string()),
            ..Default::default()
        };
        save_message(chat, &mine_msg).await.unwrap();
        save_message(chat, &theirs).await.unwrap();

        let (chat_id, mine, _author) = event_delete_context("dc_mine").unwrap().expect("own row resolves");
        assert_eq!(chat_id, chat);
        assert!(mine);

        let (chat_id, mine, author) = event_delete_context("dc_theirs").unwrap().expect("contact row resolves");
        assert_eq!(chat_id, chat);
        assert!(!mine);
        assert_eq!(author.as_deref(), Some("npub1sender"));

        assert!(event_delete_context("dc_absent").unwrap().is_none(), "unknown id is None, not an error");
    }

    // The reported bug: unread must accumulate across a restart (when only the last message per
    // chat is in RAM). The DB cutoff count must mirror the in-memory walk-back exactly.
    #[tokio::test]
    async fn unread_counts_match_walk_back_semantics() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1contactdm";
        // `at` is ms (created_at = at/1000); use distinct seconds.
        let mk = |id: &str, secs: u64, mine: bool| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine,
            npub: (!mine).then(|| "npub1sender".to_string()),
            ..Default::default()
        };
        let unread = || async { unread_counts().await.unwrap().get(chat).copied().unwrap_or(0) };

        // 6 contact messages, never opened/read, no own reply → all 6 unread.
        for i in 0..6u64 {
            save_message(chat, &mk(&format!("m{i}"), 1000 + i, false)).await.unwrap();
        }
        assert_eq!(unread().await, 6, "never-read backlog counts all 6");

        // 2 more arrive → 8, NOT replaced by 2 (the exact reported symptom).
        save_message(chat, &mk("m6", 2000, false)).await.unwrap();
        save_message(chat, &mk("m7", 2001, false)).await.unwrap();
        assert_eq!(unread().await, 8, "6 backlog + 2 new = 8");

        // Our own reply clears it (walk-back stops at the newest mine).
        save_message(chat, &mk("mine", 2002, true)).await.unwrap();
        assert_eq!(unread().await, 0, "own message = read up to here");

        // A contact message after our send is unread again.
        save_message(chat, &mk("m8", 2003, false)).await.unwrap();
        assert_eq!(unread().await, 1, "one new after our send");

        // last_read marker advances the cutoff just like an own message.
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute(
                "UPDATE chats SET last_read = ?1 WHERE chat_identifier = hide(?2)",
                rusqlite::params!["m8", chat],
            ).unwrap();
        }
        assert_eq!(unread().await, 0, "last_read=m8 clears all");
        save_message(chat, &mk("m9", 2004, false)).await.unwrap();
        assert_eq!(unread().await, 1, "one arrival after last_read");
    }

    // "Mark as Unread" from a chosen message counts from it on, past our own replies, in both the
    // map and the single-chat query, and the ordinary floor returns once it is cleared.
    #[tokio::test]
    async fn unread_from_counts_past_own_replies() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1unreadfrom";
        let mk = |id: &str, secs: u64, mine: bool| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine,
            npub: (!mine).then(|| "npub1sender".to_string()),
            ..Default::default()
        };
        let agree = || async {
            let map = unread_counts().await.unwrap().get(chat).copied().unwrap_or(0);
            let one = unread_count_for_chat(chat).await.unwrap();
            assert_eq!(map, one, "single-chat query diverged from the map");
            one
        };
        let set_from = |id: &str| {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("UPDATE chats SET unread_from = ?1 WHERE chat_identifier = hide(?2)", rusqlite::params![id, chat]).unwrap();
        };

        save_message(chat, &mk("a", 1000, false)).await.unwrap();
        save_message(chat, &mk("b", 1001, false)).await.unwrap();
        save_message(chat, &mk("mine1", 1002, true)).await.unwrap();
        save_message(chat, &mk("c", 1003, false)).await.unwrap();
        save_message(chat, &mk("mine2", 1004, true)).await.unwrap();
        assert_eq!(agree().await, 0, "our newest reply reads everything before it");

        set_from("b");
        assert_eq!(agree().await, 2, "b and c count; our replies don't, nor stop the count");
        set_from("a");
        assert_eq!(agree().await, 3, "from the first message: a, b, c");
        set_from("mine1");
        assert_eq!(agree().await, 1, "from our own message: only c after it");
        set_from("gone");
        assert_eq!(agree().await, 0, "a marker whose message is gone falls back to the floor");
        set_from("");
        assert_eq!(agree().await, 0, "cleared: the own-message floor is back");
    }

    // A stray event row with an empty id must not stand in for an unset marker ('' in both).
    #[tokio::test]
    async fn empty_markers_ignore_an_empty_id_event() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1emptyidrow";
        let mk = |id: &str, secs: u64, mine: bool| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine,
            npub: (!mine).then(|| "npub1sender".to_string()),
            ..Default::default()
        };
        save_message(chat, &mk("old", 1000, false)).await.unwrap();
        save_message(chat, &mk("new", 3000, false)).await.unwrap();
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            let chat_row: i64 = conn.query_row("SELECT id FROM chats WHERE chat_identifier = hide(?1)", rusqlite::params![chat], |r| r.get(0)).unwrap();
            conn.execute("INSERT INTO events (id, kind, chat_id, content, tags, created_at, received_at, mine) VALUES ('', 30078, ?1, '', '[]', 2000, 2000, 0)",
                rusqlite::params![chat_row]).unwrap();
            conn.execute("UPDATE chats SET last_read = 'new', unread_from = '' WHERE id = ?1", rusqlite::params![chat_row]).unwrap();
        }
        let map = unread_counts().await.unwrap().get(chat).copied().unwrap_or(0);
        assert_eq!(map, 0, "read to 'new'; the empty-id row is not an unread_from marker");
        assert_eq!(unread_count_for_chat(chat).await.unwrap(), 0);
    }

    // A chat never read counts to the cap and no further, in both counts.
    #[tokio::test]
    async fn an_unread_count_stops_at_the_cap() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1unreadcap";
        save_message(chat, &Message { id: "first".into(), content: "x".into(), at: 1000, npub: Some("npub1sender".into()), ..Default::default() }).await.unwrap();
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?1) \
                 INSERT INTO events (id, kind, chat_id, user_id, content, tags, created_at, received_at, mine, pending, failed, npub) \
                 SELECT 'n' || i, kind, chat_id, user_id, content, tags, created_at + i, received_at, 0, 0, 0, npub \
                 FROM events, n WHERE id = 'first'",
                [UNREAD_COUNT_CAP + 10],
            )
            .unwrap();
        }
        assert_eq!(unread_count_for_chat(chat).await.unwrap() as i64, UNREAD_COUNT_CAP);
        assert_eq!(unread_counts().await.unwrap().get(chat).copied().unwrap_or(0) as i64, UNREAD_COUNT_CAP);
    }

    // The mark persists, moves on when its message is deleted, and a read save clears it.
    #[tokio::test]
    async fn unread_from_persists_moves_on_delete_and_clears() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1unreadfromlife";
        let mk = |id: &str, secs: u64, mine: bool| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine,
            npub: (!mine).then(|| "npub1sender".to_string()),
            ..Default::default()
        };
        for (id, secs, mine) in [("a", 1000, false), ("b", 1001, false), ("mine1", 1002, true), ("c", 1003, false)] {
            save_message(chat, &mk(id, secs, mine)).await.unwrap();
        }
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("UPDATE chats SET unread_from = 'b' WHERE chat_identifier = hide(?1)", rusqlite::params![chat]).unwrap();
        }
        let stored = || crate::db::chats::get_all_chats().unwrap().into_iter().find(|c| c.id == chat).unwrap();
        assert_eq!(stored().unread_from, "b", "the mark round-trips through the chats row");
        assert_eq!(unread_count_for_chat(chat).await.unwrap(), 2, "b and c");

        delete_event("b").await.unwrap();
        assert_eq!(stored().unread_from, "mine1", "deleting the chosen message hands the mark to the next one");
        assert_eq!(unread_count_for_chat(chat).await.unwrap(), 1, "only c after it");

        let mut slim = stored();
        slim.unread_from = String::new();
        crate::db::chats::save_slim_chat(&slim).unwrap();
        assert_eq!(stored().unread_from, "", "a read's save clears it");
        assert_eq!(unread_count_for_chat(chat).await.unwrap(), 1, "back to the own-message floor: c");
    }

    // Muting a person (their DM row) or blocking them silences their messages in EVERY chat's
    // count — community messages from a muted sender must not badge.
    #[tokio::test]
    async fn unread_counts_exclude_muted_and_blocked_senders() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_mute_exclusion";
        let mk = |id: &str, secs: u64, npub: &str| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine: false,
            npub: Some(npub.to_string()),
            ..Default::default()
        };
        save_message(chat, &mk("n1", 1000, "npub1noisy")).await.unwrap();
        save_message(chat, &mk("q1", 1001, "npub1quiet")).await.unwrap();

        let map = || async { unread_counts().await.unwrap().get(chat).copied().unwrap_or(0) };
        let one = || async { unread_count_for_chat(chat).await.unwrap() };
        assert_eq!(map().await, 2, "both senders count while neither is muted");
        assert_eq!(one().await, 2);

        // Mute npub1noisy: their (message-less) DM row exists purely to carry the flag.
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute(
                "INSERT INTO chats (chat_identifier, chat_type, participants, created_at, muted) \
                 VALUES (hide('npub1noisy'), 0, '', 1000, 1)",
                [],
            ).unwrap();
        }
        assert_eq!(map().await, 1, "muted sender's message stops counting");
        assert_eq!(one().await, 1);

        // Block npub1quiet: same exclusion via the profiles flag.
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute(
                "INSERT INTO profiles (npub, is_blocked) VALUES (hide('npub1quiet'), 1) \
                 ON CONFLICT(npub) DO UPDATE SET is_blocked = 1",
                [],
            ).unwrap();
        }
        assert_eq!(map().await, 0, "blocked sender's message stops counting too");
        assert_eq!(one().await, 0);

        // Unmute → the count comes straight back (nothing was consumed).
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("UPDATE chats SET muted = 0 WHERE chat_identifier = hide(hide('npub1noisy'))", []).unwrap();
        }
        assert_eq!(map().await, 1, "unmuting restores the sender's count");
        assert_eq!(one().await, 1);
    }

    // The single-chat reconcile query must agree with the full map for every state the cache
    // reconciles from (never-read, own-reply cutoff, last_read marker).
    #[tokio::test]
    async fn unread_count_for_chat_matches_the_map() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1reconcile";
        let mk = |id: &str, secs: u64, mine: bool| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine,
            npub: (!mine).then(|| "npub1sender".to_string()),
            ..Default::default()
        };
        let agree = || async {
            let map = unread_counts().await.unwrap().get(chat).copied().unwrap_or(0);
            let one = unread_count_for_chat(chat).await.unwrap();
            assert_eq!(map, one, "single-chat query diverged from the map");
            one
        };

        for i in 0..4u64 { save_message(chat, &mk(&format!("m{i}"), 1000 + i, false)).await.unwrap(); }
        assert_eq!(agree().await, 4);
        save_message(chat, &mk("mine", 1010, true)).await.unwrap();
        assert_eq!(agree().await, 0);
        save_message(chat, &mk("after", 1011, false)).await.unwrap();
        assert_eq!(agree().await, 1);
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("UPDATE chats SET last_read = ?1 WHERE chat_identifier = hide(?2)",
                rusqlite::params!["after", chat]).unwrap();
        }
        assert_eq!(agree().await, 0);
        // A chat with nothing at all reconciles to 0 (no row in the map).
        assert_eq!(unread_count_for_chat("npub1nonexistent").await.unwrap(), 0);
    }

    #[tokio::test]
    async fn attachments_table_round_trip_dedup_and_cascade() {
        let (_tmp, _guard) = init_test_db();
        // downloaded:false mirrors a freshly-received attachment (Attachment::default is downloaded:true).
        let att = |id: &str, name: &str| Attachment {
            id: id.into(), url: format!("https://blossom/{id}"), name: name.into(),
            extension: "png".into(), size: 42, downloaded: false, ..Default::default()
        };
        let msg = |mid: &str, secs: u64, atts: Vec<Attachment>| Message {
            id: mid.into(), content: String::new(), at: secs * 1000, mine: false,
            npub: Some("npub1sender".into()), attachments: atts, ..Default::default()
        };

        // Save a message with two attachments → both rows, order preserved by att_index.
        save_message("npub1att", &msg("m1", 1000, vec![att("hashA", "a.png"), att("hashB", "b.png")])).await.unwrap();
        let got = crate::db::attachments::get_attachments_for_event("m1").unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].id.as_str(), got[1].id.as_str()), ("hashA", "hashB"), "att_index order");
        assert_eq!(got[0].name, "a.png");
        assert_eq!(got[0].size, 42);
        assert!(!got[0].downloaded);

        // Single-row download flip (no read-modify-write of a blob).
        crate::db::attachments::set_attachment_downloaded("m1", "hashA", true, "/tmp/a.png").unwrap();
        let got = crate::db::attachments::get_attachments_for_event("m1").unwrap();
        assert!(got[0].downloaded && got[0].path == "/tmp/a.png");
        assert!(!got[1].downloaded, "sibling attachment untouched");

        // Dedup: a second message shares hashA → backfill-by-hash marks it (indexed, no LIKE scan).
        save_message("npub1att", &msg("m2", 1001, vec![att("hashA", "a-again.png")])).await.unwrap();
        let affected = crate::db::attachments::backfill_downloaded_by_hash("hashA", "/tmp/a.png", "m1").unwrap();
        assert_eq!(affected, vec!["m2".to_string()]);
        assert!(crate::db::attachments::get_attachments_for_event("m2").unwrap()[0].downloaded);

        // The write funnel dual-populates the legacy tag, so get_message_views (still tag-backed
        // during shadow-populate) composes the attachments onto the Message.
        let chat_int = crate::db::id_cache::get_or_create_chat_id("npub1att").unwrap();
        let views = get_message_views(chat_int, 10, 0).await.unwrap();
        let m1 = views.iter().find(|m| m.id == "m1").unwrap();
        assert_eq!(m1.attachments.len(), 2);

        // Cascade: deleting the event removes its attachment rows.
        delete_event("m1").await.unwrap();
        assert!(crate::db::attachments::get_attachments_for_event("m1").unwrap().is_empty(), "ON DELETE CASCADE");
    }

    #[tokio::test]
    async fn deleting_a_message_takes_its_edits_and_reactions_with_it() {
        let (_tmp, _guard) = init_test_db();
        let react = |id: &str, target: &str| Reaction {
            id: id.into(), reference_id: target.into(), author_id: "npub1reactor".into(),
            emoji: "🔥".into(), emoji_url: None,
        };
        let msg = |mid: &str| Message {
            id: mid.into(), content: "original".into(), at: 1_000_000, npub: Some("npub1sender".into()),
            reactions: vec![react(&format!("r-{mid}"), mid)], ..Default::default()
        };
        let chat_id = crate::db::id_cache::get_or_create_chat_id("npub1cascade").unwrap();
        for mid in ["gone", "kept"] {
            save_message("npub1cascade", &msg(mid)).await.unwrap();
            let edit = crate::stored_event::StoredEventBuilder::new()
                .id(format!("e-{mid}"))
                .kind(event_kind::MESSAGE_EDIT)
                .chat_id(chat_id)
                .content("edited text")
                .reference_id(Some(mid.into()))
                .created_at(1_001)
                .build();
            save_event(&edit).await.unwrap();
        }

        delete_event("gone").await.unwrap();
        for id in ["gone", "r-gone", "e-gone"] {
            assert!(!event_exists(id).unwrap(), "{id} goes with its message");
        }
        for id in ["kept", "r-kept", "e-kept"] {
            assert!(event_exists(id).unwrap(), "{id} belongs to another message");
        }
    }

    // The download persist path: a re-save must never DOWNGRADE download state (relay re-delivery),
    // but a re-save carrying a completed download (+ the nonce→content-hash id rewrite) must persist.
    #[tokio::test]
    async fn attachment_download_state_is_monotonic_across_resaves() {
        let (_tmp, _guard) = init_test_db();
        let att = |id: &str, downloaded: bool, path: &str| Attachment {
            id: id.into(), url: "u".into(), name: "f.png".into(), extension: "png".into(),
            size: 1, downloaded, path: path.into(), ..Default::default()
        };
        let msg = |atts: Vec<Attachment>| Message {
            id: "dl1".into(), content: String::new(), at: 1_000_000, mine: false,
            npub: Some("npub1s".into()), attachments: atts, ..Default::default()
        };

        // Receive (not downloaded), then the user downloads → single-row flip.
        save_message("npub1dl", &msg(vec![att("nonceid", false, "")])).await.unwrap();
        crate::db::attachments::set_attachment_downloaded("dl1", "nonceid", true, "/tmp/f.png").unwrap();

        // Relay re-delivery (downloaded=false) must NOT reset the download.
        save_message("npub1dl", &msg(vec![att("nonceid", false, "")])).await.unwrap();
        let got = crate::db::attachments::get_attachments_for_event("dl1").unwrap();
        assert!(got[0].downloaded && got[0].path == "/tmp/f.png", "re-delivery preserves the download");

        // Post-download re-save: id rewritten nonce→content-hash, downloaded=true persists in one pass.
        save_message("npub1dl", &msg(vec![att("contenthash", true, "/tmp/f.png")])).await.unwrap();
        let got = crate::db::attachments::get_attachments_for_event("dl1").unwrap();
        assert_eq!(got[0].id, "contenthash", "hash rewritten nonce→content");
        assert!(got[0].downloaded && got[0].path == "/tmp/f.png");

        // A re-delivery AFTER the rewrite must keep the content-hash key (not revert to the nonce),
        // so the hash-keyed download/backfill/clear helpers still resolve the row.
        save_message("npub1dl", &msg(vec![att("nonceid", false, "")])).await.unwrap();
        let got = crate::db::attachments::get_attachments_for_event("dl1").unwrap();
        assert_eq!(got[0].id, "contenthash", "content-hash key survives a later re-delivery");
        assert!(got[0].downloaded && got[0].path == "/tmp/f.png");
    }

    // An un-backfilled pre-migration event (attachments only in the legacy tag, no table row) still
    // renders via the read fallback.
    #[tokio::test]
    async fn attachments_fall_back_to_legacy_tag_when_table_empty() {
        let (_tmp, _guard) = init_test_db();
        let a = Attachment {
            id: "tagonly".into(), url: "u".into(), name: "old.png".into(), extension: "png".into(),
            size: 7, downloaded: false, ..Default::default()
        };
        save_message("npub1old", &Message {
            id: "old1".into(), content: String::new(), at: 2_000_000, mine: false,
            npub: Some("npub1s".into()), attachments: vec![a.clone()], ..Default::default()
        }).await.unwrap();

        // Simulate the pre-migration shape: drop the table rows, write the legacy tag onto the event.
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("DELETE FROM attachments WHERE event_id='old1'", []).unwrap();
            let inner = serde_json::to_string(&vec![a]).unwrap();
            let tags = serde_json::to_string(&vec![vec!["attachments".to_string(), inner]]).unwrap();
            conn.execute("UPDATE events SET tags=?1 WHERE id='old1'", rusqlite::params![tags]).unwrap();
        }
        assert!(crate::db::attachments::get_attachments_for_event("old1").unwrap().is_empty(), "table empty");

        let chat_int = crate::db::id_cache::get_or_create_chat_id("npub1old").unwrap();
        let views = get_message_views(chat_int, 10, 0).await.unwrap();
        let old = views.iter().find(|m| m.id == "old1").unwrap();
        assert_eq!(old.attachments.len(), 1, "attachment served from the legacy-tag fallback");
        assert_eq!(old.attachments[0].name, "old.png");
    }

    // Migration 75's strip logic: remove the legacy attachments tag ONLY from events that are
    // provably backfilled (have a table row); un-backfilled events keep their tag as the fallback.
    #[tokio::test]
    async fn attachment_tag_strip_is_gated_on_backfill() {
        let (_tmp, _guard) = init_test_db();
        let a = Attachment { id: "h1".into(), extension: "png".into(), name: "f.png".into(), downloaded: false, ..Default::default() };
        let mk = |id: &str, secs: u64| Message {
            id: id.into(), content: String::new(), at: secs * 1000, mine: false,
            npub: Some("npub1s".into()), attachments: vec![a.clone()], ..Default::default()
        };
        save_message("npub1s", &mk("bf", 1000)).await.unwrap();
        save_message("npub1s", &mk("unbf", 2000)).await.unwrap();

        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            let inner = serde_json::to_string(&vec![a.clone()]).unwrap();
            let with_tag = |ms: &str| serde_json::to_string(&vec![
                vec!["ms".to_string(), ms.to_string()],
                vec!["attachments".to_string(), inner.clone()],
            ]).unwrap();
            // Both events carry a legacy tag; only `unbf` loses its table rows (un-backfilled).
            conn.execute("UPDATE events SET tags=?1 WHERE id='bf'", rusqlite::params![with_tag("5")]).unwrap();
            conn.execute("UPDATE events SET tags=?1 WHERE id='unbf'", rusqlite::params![with_tag("6")]).unwrap();
            conn.execute("DELETE FROM attachments WHERE event_id='unbf'", []).unwrap();

            // Replicate migration 75's gated strip.
            let events: Vec<(String, String)> = {
                let mut stmt = conn.prepare("SELECT id, tags FROM events WHERE tags LIKE '%attachments%' AND id IN (SELECT DISTINCT event_id FROM attachments)").unwrap();
                let m = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).unwrap();
                m.flatten().collect()
            };
            for (id, tj) in events {
                let mut tags: Vec<Vec<String>> = serde_json::from_str(&tj).unwrap();
                tags.retain(|t| t.first().map(|s| s.as_str()) != Some("attachments"));
                conn.execute("UPDATE events SET tags=?1 WHERE id=pack(?2)",
                    rusqlite::params![serde_json::to_string(&tags).unwrap(), id]).unwrap();
            }

            let bf: String = conn.query_row("SELECT tags FROM events WHERE id='bf'", [], |r| r.get(0)).unwrap();
            assert!(!bf.contains("attachments"), "backfilled event's attachments tag stripped");
            assert!(bf.contains("\"ms\""), "sibling ms tag survives the strip");
            let unbf: String = conn.query_row("SELECT tags FROM events WHERE id='unbf'", [], |r| r.get(0)).unwrap();
            assert!(unbf.contains("attachments"), "un-backfilled event keeps its tag (no table row)");
        }

        // The un-backfilled event still renders via the read fallback after the strip.
        let chat_int = crate::db::id_cache::get_or_create_chat_id("npub1s").unwrap();
        let views = get_message_views(chat_int, 10, 0).await.unwrap();
        assert_eq!(views.iter().find(|m| m.id == "unbf").unwrap().attachments.len(), 1, "fallback still renders unbf");
    }

    // Mark-as-unread anchors from the FULL DB history (a community row often holds only a preview
    // message in RAM). The anchor lands strictly before the target's second so the count query's
    // strict `>` still counts the newest contact message. Covers the community repro + edge cases.
    #[tokio::test]
    async fn compute_unread_anchor_covers_the_cases() {
        let (_tmp, _guard) = init_test_db();
        let mk = |id: &str, secs: u64, mine: bool| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine,
            npub: (!mine).then(|| "npub1sender".to_string()),
            ..Default::default()
        };
        let unread = |chat: &'static str| async move {
            unread_counts().await.unwrap().get(chat).copied().unwrap_or(0)
        };
        let set_lr = |chat: &str, lr: &str| {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("UPDATE chats SET last_read = ?1 WHERE chat_identifier = hide(?2)",
                rusqlite::params![lr, chat]).unwrap();
        };

        // (A) The community repro: we spoke long ago, they kept talking. Anchor = second-newest
        // contact message → exactly one unread, whatever the RAM cache held.
        let a = "npub1anchorA";
        save_message(a, &mk("a_mine", 1000, true)).await.unwrap();
        for i in 0..8u64 { save_message(a, &mk(&format!("a{i}"), 2000 + i, false)).await.unwrap(); }
        assert_eq!(compute_unread_anchor(a).await.unwrap(), UnreadMark::Anchor("a6".into()));
        set_lr(a, "a6");
        assert_eq!(unread(a).await, 1, "A: newest contact message is the sole unread");

        // (B) We spoke last → NoOp (no phantom badge, no snap-back jiggle).
        let b = "npub1anchorB";
        save_message(b, &mk("b0", 2000, false)).await.unwrap();
        save_message(b, &mk("b_mine", 2001, true)).await.unwrap();
        assert_eq!(compute_unread_anchor(b).await.unwrap(), UnreadMark::NoOp);

        // (C) Same-second tail: the two newest share a second. The anchor must skip to a strictly
        // earlier second, so both same-second messages surface instead of snapping back to read.
        let c = "npub1anchorC";
        save_message(c, &mk("c0", 3000, false)).await.unwrap();
        save_message(c, &mk("c1", 3005, false)).await.unwrap();
        save_message(c, &mk("c2", 3005, false)).await.unwrap();
        assert_eq!(compute_unread_anchor(c).await.unwrap(), UnreadMark::Anchor("c0".into()));
        set_lr(c, "c0");
        assert_eq!(unread(c).await, 2, "C: same-second tail both count");

        // (D) The newest contact message is the chat's first → Clear (never-read) → it still counts.
        let d = "npub1anchorD";
        save_message(d, &mk("d0", 4000, false)).await.unwrap();
        assert_eq!(compute_unread_anchor(d).await.unwrap(), UnreadMark::Clear);
        set_lr(d, "");
        assert_eq!(unread(d).await, 1, "D: lone contact message surfaces");

        // (E) No contact message at all (only our own) → NoOp.
        let e = "npub1anchorE";
        save_message(e, &mk("e_mine", 5000, true)).await.unwrap();
        assert_eq!(compute_unread_anchor(e).await.unwrap(), UnreadMark::NoOp);
    }

    // Catching up a chat whose history lives only in the DB must clear it, own sends and
    // same-second neighbours included.
    #[tokio::test]
    async fn newest_contact_message_id_catches_a_chat_up() {
        let (_tmp, _guard) = init_test_db();
        let mk = |id: &str, secs: u64, mine: bool| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine,
            npub: (!mine).then(|| "npub1sender".to_string()),
            ..Default::default()
        };
        let unread = |chat: &'static str| async move {
            unread_counts().await.unwrap().get(chat).copied().unwrap_or(0)
        };
        let set_lr = |chat: &str, lr: &str| {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("UPDATE chats SET last_read = ?1 WHERE chat_identifier = hide(?2)",
                rusqlite::params![lr, chat]).unwrap();
        };

        let a = "npub1caughtupA";
        save_message(a, &mk("a_mine", 1000, true)).await.unwrap();
        for i in 0..5u64 { save_message(a, &mk(&format!("a{i}"), 2000 + i, false)).await.unwrap(); }
        save_message(a, &mk("a_tie", 2004, false)).await.unwrap();
        assert_eq!(unread(a).await, 6);
        let marker = newest_contact_message_id(a).await.unwrap().unwrap();
        assert!(marker == "a4" || marker == "a_tie", "newest second's message, got {marker}");
        set_lr(a, &marker);
        assert_eq!(unread(a).await, 0, "caught up, same-second neighbour included");

        let b = "npub1caughtupB";
        save_message(b, &mk("b_mine", 1000, true)).await.unwrap();
        assert_eq!(newest_contact_message_id(b).await.unwrap(), None, "only our own messages");
        assert_eq!(newest_contact_message_id("npub1nochat").await.unwrap(), None, "unknown chat");
    }

    // Regression: a "read to here" marker that lands on a system event (kind 30078, not a counted
    // kind, e.g. the windowed jump-reveal path marking off the raw tail) must still clear unread.
    // The anchor keys off the marker row's time whatever its kind, so it can't wedge at 99+.
    /// A blank conversation id is refused, never minted into a chat row. Left to
    /// `get_or_create_chat_id` it created a chat keyed by "" — and because the
    /// identifier is UNIQUE, presence from EVERY channel-less community collapsed
    /// into that one unopenable row (82 events across weeks, on a live account).
    #[tokio::test]
    async fn a_system_event_with_a_blank_conversation_id_is_refused() {
        let (_tmp, _guard) = init_test_db();
        let before = chat_row_count();
        for blank in ["", "   "] {
            assert!(
                save_system_event_at("ev", blank, SystemEventType::MemberJoined, "npubX", None, 100, None, None)
                    .await
                    .is_err(),
                "a blank conversation id must be refused, not minted"
            );
        }
        assert_eq!(chat_row_count(), before, "and no chat row is created");
        // A real id still works.
        assert!(
            save_system_event_at("ev2", "real-chat", SystemEventType::MemberJoined, "npubX", None, 100, None, None)
                .await
                .unwrap()
        );
    }

    fn chat_row_count() -> i64 {
        let conn = crate::db::get_db_connection_guard_static().unwrap();
        conn.query_row("SELECT count(*) FROM chats", [], |r| r.get(0)).unwrap()
    }

    #[tokio::test]
    async fn unread_clears_when_last_read_is_a_system_event() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1sysevtdm";
        let mk = |id: &str, secs: u64| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine: false,
            npub: Some("npub1sender".to_string()), ..Default::default()
        };
        let unread = || async { unread_counts().await.unwrap().get(chat).copied().unwrap_or(0) };

        // 5 contact messages, never read → all unread. No own message, so the ONLY viable anchor
        // is last_read (this is the case that used to stick at a permanent count).
        for i in 0..5u64 {
            save_message(chat, &mk(&format!("m{i}"), 1000 + i)).await.unwrap();
        }
        assert_eq!(unread().await, 5, "never-read backlog");

        // A system event is the newest row (a join notification, after every contact message).
        save_system_event_at("sysev", chat, SystemEventType::MemberJoined, "npubX", None, 2000, None, None).await.unwrap();

        // last_read pinned to that system event (kind 30078) — the reported bad state.
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute(
                "UPDATE chats SET last_read = ?1 WHERE chat_identifier = hide(?2)",
                rusqlite::params!["sysev", chat],
            ).unwrap();
        }
        assert_eq!(unread().await, 0, "read marker on a system event still clears the badge");
    }

    // Deleting a message adjusts unread correctly: removing an UNREAD message drops the count by
    // one, removing the read MARKER retreats it to the prior message (never collapses to 99+), and
    // removing the last read message clears the marker without over-counting.
    #[tokio::test]
    async fn deleting_a_message_adjusts_unread_without_wedging() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1delunread";
        let mk = |id: &str, secs: u64| Message {
            id: id.into(), content: "x".into(), at: secs * 1000, mine: false,
            npub: Some("npub1sender".to_string()), ..Default::default()
        };
        let unread = || async { unread_counts().await.unwrap().get(chat).copied().unwrap_or(0) };
        let set_marker = |id: &str| {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute("UPDATE chats SET last_read = ?1 WHERE chat_identifier = hide(?2)",
                rusqlite::params![id, chat]).unwrap();
        };
        let marker = || -> String {
            let conn = crate::db::get_db_connection_guard_static().unwrap();
            conn.query_row("SELECT last_read FROM chats WHERE chat_identifier = hide(?1)",
                rusqlite::params![chat], |r| r.get::<_, String>(0)).unwrap()
        };

        // m0..m5, read up to m1 → m2,m3,m4,m5 unread.
        for i in 0..6u64 { save_message(chat, &mk(&format!("m{i}"), 1000 + i)).await.unwrap(); }
        set_marker("m1");
        assert_eq!(unread().await, 4, "m2..m5 unread");

        // Delete an UNREAD mid-block message → badge drops by one, marker untouched.
        delete_event("m3").await.unwrap();
        assert_eq!(unread().await, 3, "one unread deleted → badge minus one");
        assert_eq!(marker(), "m1", "deleting an unread message leaves the marker alone");

        // Delete the read MARKER → retreats to the prior surviving message (m0), unread unchanged.
        delete_event("m1").await.unwrap();
        assert_eq!(marker(), "m0", "marker retreats to the newest survivor before it");
        assert_eq!(unread().await, 3, "retreat keeps the count, no collapse to 99+");

        // Delete the last surviving read message → marker clears, still exactly the unread block.
        delete_event("m0").await.unwrap();
        assert_eq!(marker(), "", "no earlier survivor → marker clears");
        assert_eq!(unread().await, 3, "cleared marker counts only the true unread survivors");
    }

    // Edits are event-sourced for BOTH transports: a MESSAGE_EDIT event folds into the target's
    // history on reload (latest content + revisions + the edit's own emoji). Community used to
    // overwrite the row and lose all of this — this locks in the unified fold.
    #[tokio::test]
    async fn edit_event_folds_into_history_on_reload() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_edit_fold";
        save_message(chat, &Message {
            id: "orig1".into(), content: "original".into(), at: 5_000_000,
            npub: Some("npub1author".into()), ..Default::default()
        }).await.unwrap();

        let cid = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        let emoji = vec![crate::types::EmojiTag { shortcode: "wave".into(), url: "u/wave".into() }];
        save_edit_event("edit1", "orig1", "edited :wave:", &emoji, &[], cid, None, "npub1author").await.unwrap();

        let m = get_message_views(cid, 50, 0).await.unwrap()
            .into_iter().find(|m| m.id == "orig1").expect("message reloaded");
        assert!(m.edited, "folded edit sets the edited flag");
        let h = m.edit_history.as_ref().expect("history reconstructed from the edit event");
        assert_eq!(h.len(), 2, "original + one edit");
        assert_eq!(h[0].content, "original");
        assert_eq!(h[1].content, "edited :wave:");
        assert_eq!(m.content, "edited :wave:", "latest revision is the displayed content");
        assert_eq!(m.emoji_tags.len(), 1, "the edit's own emoji folds onto the message");
        assert_eq!(m.emoji_tags[0].shortcode, "wave");
    }

    // A caption is edited, added or cleared without touching the file it captions.
    #[tokio::test]
    async fn a_file_messages_caption_edits_and_keeps_its_file() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1captionchat";
        let file = |id: &str| crate::types::Attachment { id: id.into(), url: format!("https://x.example/{id}"), extension: "png".into(), ..Default::default() };
        let cases = [("cap_edit", "old words", "new words"), ("cap_add", "", "added words"), ("cap_clear", "old words", "")];
        for (i, (id, before, _)) in cases.iter().enumerate() {
            save_message(chat, &Message {
                id: (*id).into(), content: (*before).into(), at: 1_000_000 + i as u64 * 1000,
                attachments: vec![file(id)], npub: Some("npub1author".into()), ..Default::default()
            }).await.unwrap();
        }
        let cid = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        for (id, _, after) in cases {
            save_edit_event(&format!("{id}_e"), id, after, &[], &[], cid, None, "npub1author").await.unwrap();
        }

        let views = get_message_views(cid, 50, 0).await.unwrap();
        for (id, before, after) in cases {
            let m = views.iter().find(|m| m.id == id).expect("reloaded");
            assert_eq!(m.content, after, "{id}");
            assert!(m.edited, "{id}");
            assert_eq!(m.edit_history.as_ref().unwrap()[0].content, before, "{id}");
            assert_eq!(m.attachments.len(), 1, "{id}");
            assert_eq!(m.attachments[0].id, id);
        }
    }

    // Colour spans persist in the tags column and fold like emoji: the newest edit's
    // spans win, on both the chat page and the boot last-message loaders.
    #[tokio::test]
    async fn text_spans_persist_and_follow_the_latest_edit() {
        use crate::text_color::{ColorSpan, Effect};
        use crate::text_spans::{TextSpan, TimeSpan};
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1colourchat";
        let rainbow = TextSpan::Color(ColorSpan { from: 0, to: 5, effect: Effect::Rainbow, colors: vec![] });
        save_message(chat, &Message {
            id: "c1".into(), content: "hello world".into(), at: 6_000_000,
            npub: Some("npub1author".into()), text_spans: vec![rainbow.clone()], ..Default::default()
        }).await.unwrap();
        let cid = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();

        let page = |m: Vec<Message>| m.into_iter().find(|m| m.id == "c1").expect("message reloaded");
        assert_eq!(page(get_message_views(cid, 50, 0).await.unwrap()).text_spans, vec![rainbow]);

        let pink = TextSpan::Color(ColorSpan { from: 4, to: 8, effect: Effect::Solid, colors: vec!["#f472b6".into()] });
        let time = TextSpan::Time(TimeSpan { from: 13, to: 33, unix: 0, style: 'R' });
        let edited = "bye world at 1970-01-01 00:00 UTC";
        save_edit_event("c1e", "c1", edited, &[], &[pink.clone(), time.clone()], cid, None, "npub1author").await.unwrap();
        assert_eq!(page(get_message_views(cid, 50, 0).await.unwrap()).text_spans, vec![pink.clone(), time.clone()]);
        let boot = get_all_chats_last_messages().await.unwrap();
        assert_eq!(page(boot.get(chat).cloned().unwrap_or_default()).text_spans, vec![pink, time]);

        // A span the content can't hold is dropped, never painted past the end.
        save_edit_event("c1f", "c1", "bye", &[], &[TextSpan::Color(ColorSpan { from: 0, to: 9, effect: Effect::Rainbow, colors: vec![] })], cid, None, "npub1author").await.unwrap();
        assert!(page(get_message_views(cid, 50, 0).await.unwrap()).text_spans.is_empty());
    }

    // A day-old game invite is gone from the chat list: it neither previews nor badges.
    #[tokio::test]
    async fn a_day_old_game_invite_neither_previews_nor_badges() {
        use crate::xdc_state::invite::{Invite, GUEST_IDLE_MS};
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1invitechat";
        let invite = Invite {
            v: 1,
            id: "i".into(),
            name: "Snek".into(),
            store: None,
            topic: crate::webxdc::base32_nopad_encode(&[7u8; 32]),
            planes: vec!["11".repeat(32)],
            relays: vec!["wss://relay.example".into()],
            host: nostr_sdk::prelude::Keys::generate().public_key().to_hex(),
            public: false,
            expires: None,
            file: None,
            epoch: None,
        };
        let now = crate::clock::now_ms();
        let from = |id: &str, at: u64, xdc_invite: Option<Box<Invite>>| Message {
            id: id.into(), content: id.into(), at, npub: Some("npub1friend".into()), xdc_invite, ..Default::default()
        };
        save_message(chat, &from("hello", now - 3 * GUEST_IDLE_MS, None)).await.unwrap();
        save_message(chat, &from("old", now - 2 * GUEST_IDLE_MS, Some(Box::new(invite.clone())))).await.unwrap();
        let newest = || async { get_all_chats_last_messages().await.unwrap()[chat][0].id.clone() };
        let unread = || async {
            let all = unread_counts().await.unwrap().get(chat).copied().unwrap_or(0);
            assert_eq!(unread_count_for_chat(chat).await.unwrap(), all);
            all
        };
        assert_eq!(newest().await, "hello");
        assert_eq!(unread().await, 1);
        save_message(chat, &from("fresh", now - 1000, Some(Box::new(invite)))).await.unwrap();
        assert_eq!(newest().await, "fresh");
        assert_eq!(unread().await, 2);
    }

    /// Local Encryption on for one test, off again however it ends.
    struct SealedVault;
    impl SealedVault {
        fn on(key: [u8; 32]) -> Self {
            crate::state::ENCRYPTION_KEY.set(key, &[]);
            crate::state::set_encryption_enabled(true);
            SealedVault
        }
    }
    impl Drop for SealedVault {
        fn drop(&mut self) {
            crate::state::ENCRYPTION_KEY.clear(&[]);
            crate::state::set_encryption_enabled(false);
        }
    }

    fn raw_row(id: &str) -> (String, String) {
        let conn = crate::db::get_db_connection_guard_static().unwrap();
        conn.query_row("SELECT unpack(content), tags FROM events WHERE id = pack(?1)", [id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    }

    /// Every later touch of a stored message re-saves the copy held in memory, which carries
    /// the latest edit (or whatever a failed open left): a reaction, a link preview, the send
    /// confirming, a re-delivery. None may replace the original as it was written.
    #[tokio::test]
    async fn touching_a_stored_message_never_rewrites_its_original_under_local_encryption() {
        let (_tmp, _guard) = init_test_db();
        let _vault = SealedVault::on([0x3c; 32]);
        let chat = "channel_touch";
        let emoji = |s: &str| vec![crate::types::EmojiTag { shortcode: s.into(), url: format!("u/{s}") }];
        save_message(chat, &Message {
            id: "touch1".into(), content: "original :wave:".into(), at: 5_000_000, pending: true,
            npub: Some("npub1author".into()), emoji_tags: emoji("wave"), ..Default::default()
        }).await.unwrap();
        let cid = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        save_edit_event("touch_edit", "touch1", "edited :cat:", &emoji("cat"), &[], cid, None, "npub1author").await.unwrap();
        let written = raw_row("touch1");
        assert_eq!(crate::crypto::maybe_decrypt_text(&written.0), "original :wave:");

        let (_, mut live) = get_message_by_id("touch1").await.unwrap().unwrap();
        assert_eq!(live.content, "edited :cat:", "memory holds the latest edit");
        live.reactions.push(Reaction {
            id: "touch_react".into(), reference_id: "touch1".into(), author_id: "npub1reactor".into(),
            emoji: "🔥".into(), emoji_url: None,
        });
        save_message(chat, &live).await.unwrap();
        live.preview_metadata = Some(Box::new(crate::types::SiteMetadata {
            domain: "example.com".into(), og_title: Some("Example".into()), og_description: None, og_image: None,
            og_url: None, og_type: None, title: None, description: None, favicon: None,
        }));
        save_message(chat, &live).await.unwrap();
        live.pending = false;
        save_message(chat, &live).await.unwrap();
        live.content = "[Decryption failed]".into();
        save_message(chat, &live).await.unwrap();
        save_messages_batch(chat, &[&live]).await.unwrap();

        assert_eq!(raw_row("touch1"), written, "the original's sealed text and tags are untouched");
        let (_, back) = get_message_by_id("touch1").await.unwrap().unwrap();
        assert_eq!(back.content, "edited :cat:");
        assert_eq!(back.edit_history.as_ref().unwrap()[0].content, "original :wave:", "history still starts at the original");
        assert_eq!(back.reactions.len(), 1, "the reaction landed");
        assert_eq!(back.preview_metadata.as_ref().map(|p| p.domain.as_str()), Some("example.com"), "the preview landed");
        assert!(!back.pending, "the status moved");
    }

    /// A file message re-saved when its download completes: the download lands, the row stays.
    #[tokio::test]
    async fn a_download_resave_keeps_the_row_under_local_encryption() {
        let (_tmp, _guard) = init_test_db();
        let _vault = SealedVault::on([0x3d; 32]);
        let att = |downloaded: bool, path: &str| Attachment {
            id: "filehash".into(), url: "https://x/f".into(), name: "f.png".into(), extension: "png".into(),
            size: 1, downloaded, path: path.into(), ..Default::default()
        };
        let msg = |caption: &str, a: Attachment| Message {
            id: "file1".into(), content: caption.into(), at: 1_000_000, npub: Some("npub1s".into()),
            attachments: vec![a], ..Default::default()
        };
        save_message("npub1file", &msg("look at this", att(false, ""))).await.unwrap();
        let written = raw_row("file1");
        save_message("npub1file", &msg("[Decryption failed]", att(true, "/tmp/f.png"))).await.unwrap();
        assert_eq!(raw_row("file1"), written);
        let (_, back) = get_message_by_id("file1").await.unwrap().unwrap();
        assert!(back.attachments[0].downloaded && back.attachments[0].path == "/tmp/f.png");
    }

    // The bulk-sync persist path: one transaction must land events + attachments + reactions
    // with the same shape save_message produces, and slice order must set rowid order (the
    // same-timestamp pagination tiebreak).
    #[tokio::test]
    async fn batched_save_matches_single_save_shape() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_batch1";
        let att = crate::types::Attachment {
            id: "atthash1".into(), extension: "png".into(), name: "a.png".into(),
            url: "https://x/att".into(), downloaded: false, ..Default::default()
        };
        let reaction = Reaction {
            id: "react_b1".into(), reference_id: "b1".into(),
            author_id: "npub1reactor".into(), emoji: "👍".into(), emoji_url: None,
        };
        // Same `at` second across the batch — rowid is the only orderer.
        let msgs: Vec<Message> = (0..5u64).map(|i| Message {
            id: format!("b{i}"), content: format!("c{i}"), at: 7_000_000,
            npub: Some("npub1sender".into()),
            attachments: if i == 2 { vec![att.clone()] } else { Vec::new() },
            reactions: if i == 1 { vec![reaction.clone()] } else { Vec::new() },
            ..Default::default()
        }).collect();
        let refs: Vec<&Message> = msgs.iter().collect();

        let saved = save_messages_batch(chat, &refs).await.unwrap();
        assert_eq!(saved, 5, "every message written");

        for i in 0..5u64 {
            assert!(event_exists(&format!("b{i}")).unwrap(), "b{i} row exists");
        }
        assert!(event_exists("react_b1").unwrap(), "reaction landed as its own kind-7 row");
        let atts = crate::db::attachments::get_attachments_for_event("b2").unwrap();
        assert_eq!(atts.len(), 1, "attachment row committed with its event");
        assert_eq!(atts[0].id, "atthash1");

        // rowid order == slice order despite identical timestamps.
        let conn = crate::db::get_db_connection_guard_static().unwrap();
        let ids: Vec<String> = conn
            .prepare("SELECT id FROM events WHERE id IN ('b0','b1','b2','b3','b4') ORDER BY rowid")
            .unwrap()
            .query_map([], |r| r.get(0)).unwrap()
            .flatten().collect();
        assert_eq!(ids, vec!["b0", "b1", "b2", "b3", "b4"], "insert order preserves the rowid tiebreak");
    }

    /// Register `chat` as a channel of `community` so the ban filter can resolve it.
    fn link_channel_to_community(chat: &str, community: &str) {
        let conn = crate::db::get_write_connection_guard_static().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO community_channels \
             (channel_id, community_id, channel_key, epoch, name, created_at) \
             VALUES (?1, ?2, x'00', 0, 'general', 0)",
            rusqlite::params![chat, community],
        )
        .unwrap();
    }

    /// The banlist speaks HEX and `events.npub` speaks bech32 — the store has to
    /// bridge them or the filter silently matches nothing in production.
    fn ban_pair() -> (String, String) {
        let k = nostr_sdk::prelude::Keys::generate();
        use nostr_sdk::prelude::ToBech32;
        (k.public_key().to_hex(), k.public_key().to_bech32().unwrap())
    }

    /// A ban hides what the author already posted — not only their next message.
    #[tokio::test]
    async fn a_banned_authors_messages_are_not_returned() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ban_hide";
        link_channel_to_community(chat, "comm_hide");
        let (raider_hex, raider) = ban_pair();
        let (_, good) = ban_pair();
        for (id, npub, at) in [("keep1", &good, 1_000u64), ("spam1", &raider, 2_000), ("keep2", &good, 3_000)] {
            let msg = Message { id: id.into(), content: "hi".into(), at, npub: Some(npub.clone()), ..Default::default() };
            save_message(chat, &msg).await.unwrap();
        }
        crate::db::community::set_community_banlist("comm_hide", &[raider_hex], 1).unwrap();

        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        let got = get_events(chat_id, None, 50, 0).await.unwrap();
        let ids: Vec<&str> = got.iter().map(|e| e.id.as_str()).collect();
        assert!(!ids.contains(&"spam1"), "a banned author's existing message must not be returned: {ids:?}");
        assert!(ids.contains(&"keep1") && ids.contains(&"keep2"), "everyone else survives: {ids:?}");
    }

    /// THE pagination guard. Filtering after `LIMIT` returns a short page, which the
    /// caller reads as "end of history" — backscroll stops dead behind a wall of
    /// banned events. Excluding before `LIMIT` keeps a full page full.
    #[tokio::test]
    async fn a_wall_of_banned_events_does_not_shorten_the_page() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ban_page";
        link_channel_to_community(chat, "comm_page");
        // 40 banned interleaved with 20 real ones, banned strictly newer so a
        // naive newest-first page would be nothing but spam.
        let (raider_hex, raider) = ban_pair();
        let (_, good) = ban_pair();
        for i in 0..20u64 {
            let msg = Message { id: format!("real{i}"), content: "hi".into(), at: 1_000 + i, npub: Some(good.clone()), ..Default::default() };
            save_message(chat, &msg).await.unwrap();
        }
        for i in 0..40u64 {
            let msg = Message { id: format!("spam{i}"), content: "buy".into(), at: 5_000 + i, npub: Some(raider.clone()), ..Default::default() };
            save_message(chat, &msg).await.unwrap();
        }
        crate::db::community::set_community_banlist("comm_page", &[raider_hex], 1).unwrap();

        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        let page = get_events(chat_id, None, 20, 0).await.unwrap();
        assert_eq!(page.len(), 20, "a page of 20 must return 20 real messages, not what is left after filtering");
        assert!(page.iter().all(|e| e.npub.as_deref() == Some(good.as_str())), "no banned author leaks into the page");
    }

    /// The kind-filtered path is the one the app actually calls — a page of chat
    /// messages. Covering only the kindless branch left it unguarded.
    #[tokio::test]
    async fn the_kind_filtered_page_excludes_banned_authors_too() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ban_kinds";
        link_channel_to_community(chat, "comm_kinds");
        let (raider_hex, raider) = ban_pair();
        let (_, good) = ban_pair();
        for i in 0..12u64 {
            let msg = Message { id: format!("real{i}"), content: "hi".into(), at: 1_000 + i, npub: Some(good.clone()), ..Default::default() };
            save_message(chat, &msg).await.unwrap();
        }
        for i in 0..30u64 {
            let msg = Message { id: format!("spam{i}"), content: "buy".into(), at: 5_000 + i, npub: Some(raider.clone()), ..Default::default() };
            save_message(chat, &msg).await.unwrap();
        }
        crate::db::community::set_community_banlist("comm_kinds", &[raider_hex], 1).unwrap();

        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        let kinds = [event_kind::PRIVATE_DIRECT_MESSAGE];
        let page = get_events(chat_id, Some(&kinds), 12, 0).await.unwrap();
        assert_eq!(page.len(), 12, "the kind-filtered page must fill with real messages");
        assert!(page.iter().all(|e| e.npub.as_deref() == Some(good.as_str())), "no banned author in a kind-filtered page");
    }

    /// A ban erases their arrival too. The "has joined" row is a system event
    /// carrying the same author, so nothing about a banned account should remain
    /// on screen — not the spam, not the trace of them walking in.
    #[tokio::test]
    async fn a_banned_members_join_event_is_hidden_with_their_messages() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ban_join";
        link_channel_to_community(chat, "comm_join");
        let (raider_hex, raider) = ban_pair();

        save_system_event_at("joined_evt", chat, SystemEventType::MemberJoined, &raider, None, 4_000, None, None)
            .await
            .unwrap();
        let msg = Message { id: "spam_after_join".into(), content: "buy".into(), at: 5_000, npub: Some(raider.clone()), ..Default::default() };
        save_message(chat, &msg).await.unwrap();
        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        // Present BEFORE the ban, or the assertions below prove nothing.
        assert_eq!(get_events(chat_id, None, 50, 0).await.unwrap().len(), 2, "both rows are on record first");

        crate::db::community::set_community_banlist("comm_join", &[raider_hex], 1).unwrap();

        let got = get_events(chat_id, None, 50, 0).await.unwrap();
        let ids: Vec<&str> = got.iter().map(|e| e.id.as_str()).collect();
        assert!(!ids.contains(&"joined_evt"), "the join row goes with them: {ids:?}");
        assert!(!ids.contains(&"spam_after_join"), "and so does what they said: {ids:?}");
    }

    /// A badge that counts a banned author sends the reader hunting for a message
    /// the client will never render.
    #[tokio::test]
    async fn a_banned_authors_messages_do_not_badge_the_channel() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ban_unread";
        link_channel_to_community(chat, "comm_unread");
        let (raider_hex, raider) = ban_pair();
        let (_, good) = ban_pair();

        let real = Message { id: "real_unread".into(), content: "hi".into(), at: 1_000, npub: Some(good.clone()), ..Default::default() };
        save_message(chat, &real).await.unwrap();
        for i in 0..5u64 {
            let spam = Message { id: format!("spam_unread{i}"), content: "buy".into(), at: 2_000 + i, npub: Some(raider.clone()), ..Default::default() };
            save_message(chat, &spam).await.unwrap();
        }
        assert_eq!(unread_count_for_chat(chat).await.unwrap(), 6, "before the ban everything counts");

        crate::db::community::set_community_banlist("comm_unread", &[raider_hex], 1).unwrap();

        assert_eq!(
            unread_count_for_chat(chat).await.unwrap(), 1,
            "only the message that still renders is counted"
        );
        let all = unread_counts().await.unwrap();
        assert_eq!(all.get(chat).copied().unwrap_or(0), 1, "and the all-chats sweep agrees");
    }

    #[tokio::test]
    async fn a_held_post_is_stored_marked_and_never_badges_or_previews() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_held_unread";
        link_channel_to_community(chat, "comm_held");
        let (_, good) = ban_pair();
        let (_, stranger) = ban_pair();
        let real = Message { id: "real_held".into(), content: "hi".into(), at: 1_000, npub: Some(good.clone()), ..Default::default() };
        save_message(chat, &real).await.unwrap();
        let held = Message { id: "held_post".into(), content: "spam".into(), at: 2_000, npub: Some(stranger), unauthorized: true, ..Default::default() };
        save_message(chat, &held).await.unwrap();
        assert!(get_message_by_id("held_post").await.unwrap().unwrap().1.unauthorized, "the mark survives a reload");
        assert_eq!(unread_count_for_chat(chat).await.unwrap(), 1, "a held post rings nothing");
        assert_eq!(unread_counts().await.unwrap().get(chat).copied().unwrap_or(0), 1);
        let last = get_all_chats_last_messages().await.unwrap();
        assert_eq!(last.get(chat).and_then(|m| m.last()).map(|m| m.id.as_str()), Some("real_held"), "nor previews the chat");
        assert!(set_event_unauthorized("held_post", false).unwrap());
        assert!(!get_message_by_id("held_post").await.unwrap().unwrap().1.unauthorized);
        assert_eq!(unread_count_for_chat(chat).await.unwrap(), 2, "standing, it counts");
        assert!(set_event_unauthorized("held_post", true).unwrap());
        assert!(get_message_by_id("held_post").await.unwrap().unwrap().1.unauthorized);
        assert!(!set_event_unauthorized("missing", true).unwrap());
    }

    #[tokio::test]
    async fn the_held_store_keeps_what_is_dated_near_now_within_its_caps() {
        use crate::db::community::{hold_wrap, held_wraps_in, MAX_HELD_BYTES, MAX_HELD_WRAPS};
        let (_tmp, _guard) = init_test_db();
        let (cid, ch) = ("c".repeat(64), "chan_held_caps".to_string());
        link_channel_to_community(&ch, &cid);
        let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let id = |i: usize| format!("{i:064x}");
        assert!(!hold_wrap(&cid, &ch, &id(1), "w", "", now + 2 * 3_600_000).unwrap(), "dated past the horizon, it waits on the relay");
        assert!(held_wraps_in(&cid, &ch).unwrap().is_empty());
        assert!(community_wraps_settled(&[id(1)]).contains(&id(1)), "and a read leaves it there until its date nears");
        // A legitimate post half an hour old outlives a flood dated just inside the horizon.
        assert!(hold_wrap(&cid, &ch, &id(2), "legit", "", now - 30 * 60_000).unwrap());
        for i in 0..MAX_HELD_WRAPS {
            hold_wrap(&cid, &ch, &id(10 + i), "spam", "", now + 55 * 60_000).unwrap();
        }
        assert!(held_wraps_in(&cid, &ch).unwrap().iter().any(|(w, _)| *w == id(2)), "dated nearer now, it stays");
        // Bytes cap too: a few huge wraps can't crowd out the rest beyond the budget.
        let (cid2, ch2) = ("d".repeat(64), "chan_held_bytes".to_string());
        let big = "x".repeat(MAX_HELD_BYTES / 3);
        for i in 0..4 {
            hold_wrap(&cid2, &ch2, &id(900 + i), &big, "", now - (i as u64 + 1) * 1_000).unwrap();
        }
        let kept: Vec<String> = held_wraps_in(&cid2, &ch2).unwrap().into_iter().map(|(w, _)| w).collect();
        assert!(kept.len() < 4 && !kept.contains(&id(903)), "the furthest from now goes once the bytes run out: {kept:?}");
        // One author can't hold more than a share of a channel, nor a community more than its bytes.
        use crate::db::community::{MAX_HELD_COMMUNITY_BYTES, MAX_HELD_PER_AUTHOR};
        let (cid3, ch3) = ("e".repeat(64), "chan_held_share".to_string());
        assert!(hold_wrap(&cid3, &ch3, &id(1_000), "older, someone else", "bb", now - 20 * 60_000).unwrap());
        for i in 0..MAX_HELD_PER_AUTHOR + 5 {
            hold_wrap(&cid3, &ch3, &id(1_001 + i), "flood", "aa", now - i as u64).unwrap();
        }
        let kept = held_wraps_in(&cid3, &ch3).unwrap();
        assert_eq!(kept.len(), MAX_HELD_PER_AUTHOR + 1, "the flood keeps its share and no more");
        assert!(kept.iter().any(|(w, _)| *w == id(1_000)));
        let cid4 = "f".repeat(64);
        let fifth = "y".repeat(MAX_HELD_COMMUNITY_BYTES / 5);
        for i in 0..6 {
            hold_wrap(&cid4, &format!("chan_held_c{i}"), &id(2_000 + i), &fifth, "", now - (i as u64 + 1) * 60_000).unwrap();
        }
        assert!(held_wraps_in(&cid4, "chan_held_c5").unwrap().is_empty(), "the community's bytes run out on the furthest from now");
        assert!(!held_wraps_in(&cid4, "chan_held_c0").unwrap().is_empty());
        // A flood in one Channel gives up its own before another Channel loses anything.
        let cid5 = "9".repeat(64);
        let tenth = "z".repeat(MAX_HELD_COMMUNITY_BYTES / 10);
        hold_wrap(&cid5, "chan_held_quiet", &id(3_000), &tenth, "q", now - 50 * 60_000).unwrap();
        for i in 0..4 {
            for c in 0..5 {
                hold_wrap(&cid5, &format!("chan_held_flood{c}"), &id(3_100 + c * 10 + i), &tenth, &format!("f{i}"), now - i as u64).unwrap();
            }
        }
        assert_eq!(held_wraps_in(&cid5, "chan_held_quiet").unwrap().len(), 1, "the quiet channel keeps its one");
        let flood: usize = (0..5).map(|c| held_wraps_in(&cid5, &format!("chan_held_flood{c}")).unwrap().len()).sum();
        assert_eq!(flood, 9, "the floods give up one between them once the community's bytes run out");
        // What waits for its date is bounded, the furthest-dated dropped first.
        use crate::db::community::MAX_DEFERRED;
        for i in 0..=MAX_DEFERRED {
            hold_wrap(&cid, &ch, &id(10_000 + i), "w", "", now + 2 * 3_600_000 + i as u64).unwrap();
        }
        assert!(!community_wraps_settled(&[id(10_000 + MAX_DEFERRED)]).contains(&id(10_000 + MAX_DEFERRED)), "dropped, it is only read again");
        assert!(community_wraps_settled(&[id(10_000)]).contains(&id(10_000)));
        // A manager's flagged copy goes with its wrap.
        let msg = Message { id: "held_copy".into(), content: "spam".into(), at: now - 10 * 60_000, npub: Some(ban_pair().1), unauthorized: true, wrapper_event_id: Some(id(950)), ..Default::default() };
        save_message(&ch, &msg).await.unwrap();
        assert!(get_message_by_id("held_copy").await.unwrap().is_some());
        hold_wrap(&cid, &ch, &id(950), "spam", "", now + 58 * 60_000).unwrap();
        assert!(get_message_by_id("held_copy").await.unwrap().is_none(), "evicted at once, and its copy with it");
    }

    /// Join/leave lines have their OWN query — the chat page never sees them — so
    /// filtering the message page alone left a wall of "has joined" from accounts
    /// whose every message the client already refused to render.
    #[tokio::test]
    async fn a_banned_members_join_line_is_dropped_from_the_system_feed() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ban_sysfeed";
        link_channel_to_community(chat, "comm_sysfeed");
        let (raider_hex, raider) = ban_pair();
        let (_, good) = ban_pair();

        for (id, who) in [("join_good", &good), ("join_raider", &raider)] {
            save_system_event_at(id, chat, SystemEventType::MemberJoined, who, None, 1_000, None, None)
                .await
                .unwrap();
        }
        assert_eq!(get_system_events_for_chat(chat).unwrap().len(), 2, "both arrivals are on record");

        crate::db::community::set_community_banlist("comm_sysfeed", &[raider_hex], 1).unwrap();

        let feed = get_system_events_for_chat(chat).unwrap();
        let ids: Vec<&str> = feed.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, vec!["join_good"], "the banned member's arrival goes with their messages");
    }

    /// A moderator's delete has to outlive the row it removed.
    ///
    /// Dropping the events row alone only hides the message until the next full
    /// sync re-serves the original from a relay: nothing recorded that it was
    /// removed, so it re-ingests cleanly and the deletion silently undoes itself.
    /// Observed live — an image Sentinel deleted for NSFW reappeared after a
    /// cold resync.
    #[tokio::test]
    async fn a_moderated_delete_survives_the_message_being_re_ingested() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_delete_resync";
        let (_, author) = ban_pair();
        let msg = Message { id: "moderated_evt".into(), content: "nsfw".into(), at: 1_000, npub: Some(author.clone()), ..Default::default() };
        save_message(chat, &msg).await.unwrap();

        // What the moderation path does on receiving the delete.
        crate::state::note_message_deleted("moderated_evt");
        add_message_tombstone("moderated_evt").unwrap();
        delete_event("moderated_evt").await.unwrap();

        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        assert!(get_events(chat_id, None, 50, 0).await.unwrap().is_empty(), "removed on the spot");

        // The relay re-serves the original on the next sync.
        assert!(
            crate::state::was_message_deleted("moderated_evt"),
            "the refusal outlives the row, so the re-ingest is dropped rather than resurrecting it"
        );
    }

    /// Backscroll windows around an anchor, so a ban has to hold there too —
    /// otherwise jump-to-message walks straight back into the spam the chat page
    /// refuses to show.
    #[tokio::test]
    async fn the_backscroll_window_excludes_banned_authors() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_ban_window";
        link_channel_to_community(chat, "comm_window");
        let (raider_hex, raider) = ban_pair();
        let (_, good) = ban_pair();

        for i in 0..10u64 {
            let m = Message { id: format!("w_real{i}"), content: "hi".into(), at: 1_000 + i, npub: Some(good.clone()), ..Default::default() };
            save_message(chat, &m).await.unwrap();
            let s = Message { id: format!("w_spam{i}"), content: "buy".into(), at: 1_500 + i, npub: Some(raider.clone()), ..Default::default() };
            save_message(chat, &s).await.unwrap();
        }
        crate::db::community::set_community_banlist("comm_window", &[raider_hex], 1).unwrap();

        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        let win = get_messages_around(chat_id, "w_real5", 20, 20).await.unwrap();
        assert!(!win.is_empty(), "the window still returns the real messages");
        assert!(
            win.iter().all(|m| m.npub.as_deref() == Some(good.as_str())),
            "no banned author reachable by jumping to a message near them",
        );
    }

    #[tokio::test]
    async fn a_message_position_counts_what_sorts_after_it_without_banned_authors() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_position";
        link_channel_to_community(chat, "comm_position");
        let (raider_hex, raider) = ban_pair();
        let (_, good) = ban_pair();
        for i in 0..10u64 {
            let m = Message { id: format!("p_real{i}"), content: "hi".into(), at: 1_000_000 + i * 1_000, npub: Some(good.clone()), ..Default::default() };
            save_message(chat, &m).await.unwrap();
        }
        let spam = Message { id: "p_spam".into(), content: "buy".into(), at: 1_009_500, npub: Some(raider.clone()), ..Default::default() };
        save_message(chat, &spam).await.unwrap();
        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();

        assert_eq!(get_message_position(chat_id, "p_real3").unwrap(), Some(MessagePosition { newer: 7, total: 11 }));
        crate::db::community::set_community_banlist("comm_position", &[raider_hex], 1).unwrap();
        assert_eq!(get_message_position(chat_id, "p_real3").unwrap(), Some(MessagePosition { newer: 6, total: 10 }));
        assert_eq!(get_message_position(chat_id, "p_real9").unwrap(), Some(MessagePosition { newer: 0, total: 10 }));
        assert_eq!(get_message_position(chat_id, "missing").unwrap(), None);

        assert_eq!(get_message_time_at(chat_id, 0).unwrap(), Some(1_009_000));
        assert_eq!(get_message_time_at(chat_id, 6).unwrap(), Some(1_003_000), "the spam row no longer counts");
        assert_eq!(get_message_time_at(chat_id, 10).unwrap(), None);
    }

    /// A DM has no community, so the predicate must not exclude anything.
    #[tokio::test]
    async fn a_dm_is_unaffected_by_the_ban_filter() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1peer_dm";
        let msg = Message { id: "dm1".into(), content: "hi".into(), at: 1_000, npub: Some("npub1peer".into()), ..Default::default() };
        save_message(chat, &msg).await.unwrap();
        let chat_id = crate::db::id_cache::get_chat_id_by_identifier(chat).unwrap();
        assert_eq!(get_events(chat_id, None, 50, 0).await.unwrap().len(), 1, "a DM resolves no community and filters nothing");
    }

    // A batched re-save must keep save_message's upsert semantics: wrapper_event_id is
    // COALESCE-preserved, and a duplicate reaction in the batch never doubles its row.
    #[tokio::test]
    async fn batched_resave_preserves_wrapper_and_dedups_reactions() {
        let (_tmp, _guard) = init_test_db();
        let chat = "channel_batch2";
        let reaction = Reaction {
            id: "react_rs".into(), reference_id: "rs1".into(),
            author_id: "npub1reactor".into(), emoji: "🔥".into(), emoji_url: None,
        };
        let mut msg = Message {
            id: "rs1".into(), content: "hello".into(), at: 8_000_000,
            npub: Some("npub1sender".into()),
            wrapper_event_id: Some("wrap_original".into()),
            reactions: vec![reaction],
            ..Default::default()
        };
        save_message(chat, &msg).await.unwrap();

        // Re-delivery re-save without a wrapper id, reaction still attached.
        msg.wrapper_event_id = None;
        let saved = save_messages_batch(chat, &[&msg]).await.unwrap();
        assert_eq!(saved, 1);

        let conn = crate::db::get_db_connection_guard_static().unwrap();
        let wrapper: Option<String> = conn.query_row(
            "SELECT wrapper_event_id FROM events WHERE id = 'rs1'", [], |r| r.get(0),
        ).unwrap();
        assert_eq!(wrapper.as_deref(), Some("wrap_original"), "COALESCE keeps the known wrapper");
        let reaction_rows: i64 = conn.query_row(
            "SELECT COUNT(*) FROM events WHERE id = 'react_rs'", [], |r| r.get(0),
        ).unwrap();
        assert_eq!(reaction_rows, 1, "reaction row not duplicated by the re-save");
    }

    // The DM stream's multi-chat flush: one call, one transaction, rows land under their own
    // chats with their gift-wrap ledger entries; a flush against a stale session drops the
    // buffer AND leaves the wrappers unledgered (that's what makes the drop recoverable).
    #[tokio::test]
    async fn batching_persist_flushes_multi_chat_and_drains_into_the_account_that_filled_it() {
        let (_tmp, _guard) = init_test_db();
        let handler = crate::event_handler::NoOpEventHandler;
        let batcher = crate::event_handler::BatchingPersist::new(&handler);

        let mk = |id: &str, npub: &str| Message {
            id: id.into(), content: "x".into(), at: 9_000_000,
            npub: Some(npub.into()), ..Default::default()
        };
        // Mirror the commit path: buffering only ever happens AFTER the STATE add (the
        // flush drops anything not STATE-resident as deletion protection).
        let seed = |chat: &str, m: &Message| {
            let m = m.clone();
            let chat = chat.to_string();
            async move {
                let mut st = crate::state::STATE.lock().await;
                st.add_message_to_participant(&chat, &m);
            }
        };
        let wrap_a1 = ([0xA1u8; 32], 111u64);
        let wrap_b1 = ([0xB1u8; 32], 222u64);
        let a1 = mk("bp_a1", "npub1chata");
        let b1 = mk("bp_b1", "npub1chatb");
        let a2 = mk("bp_a2", "npub1chata");
        seed("npub1chata", &a1).await;
        seed("npub1chatb", &b1).await;
        seed("npub1chata", &a2).await;

        use crate::event_handler::InboundEventHandler;
        assert!(batcher.buffer_persist("npub1chata", &a1, Some(wrap_a1)), "batcher owns the persist");
        assert!(batcher.buffer_persist("npub1chatb", &b1, Some(wrap_b1)));
        assert!(batcher.buffer_persist("npub1chata", &a2, None));
        assert_eq!(batcher.buffered(), 3);

        let ledgered = |bytes: [u8; 32]| {
            let id = nostr_sdk::prelude::EventId::from_byte_array(bytes);
            crate::db::wrappers::load_negentropy_items().unwrap().iter().any(|(e, _)| *e == id)
        };
        assert!(!ledgered(wrap_a1.0), "wrapper unledgered while its message sits buffered");

        assert_eq!(batcher.flush().await, 3, "all buffered messages written");
        assert_eq!(batcher.buffered(), 0);
        assert!(event_exists("bp_a1").unwrap() && event_exists("bp_b1").unwrap() && event_exists("bp_a2").unwrap());
        assert!(ledgered(wrap_a1.0) && ledgered(wrap_b1.0), "wrappers ledgered with the flush");
        let a = crate::db::id_cache::get_chat_id_by_identifier("npub1chata").unwrap();
        let b = crate::db::id_cache::get_chat_id_by_identifier("npub1chatb").unwrap();
        assert_ne!(a, b, "rows grouped under their own chats");

        // A swap between buffering and flushing. The batcher holds the account
        // that filled it, so the drain lands there rather than in whoever is
        // live by the time it runs — the buffer is one account's inbox.
        let filled_under = crate::db::current_session();
        let late = mk("bp_late", "npub1chata");
        seed("npub1chata", &late).await;
        let wrap_late = ([0x5Eu8; 32], 333u64);
        batcher.buffer_persist("npub1chata", &late, Some(wrap_late));

        let next = make_test_npub(TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&next)).unwrap();
        crate::db::set_current_account(next.clone()).unwrap();
        crate::db::init_database(&next).unwrap();

        assert_eq!(batcher.flush().await, 1, "the buffer still drains");
        assert!(
            crate::db::with_session(filled_under, async {
                event_exists("bp_late").unwrap() && ledgered(wrap_late.0)
            })
            .await,
            "written to the account that received it, and its wrapper ledgered there"
        );
        assert!(!event_exists("bp_late").unwrap(), "the account swapped in never sees it");
        assert_eq!(batcher.buffered(), 0, "and the buffer is empty either way");
    }

    // A deletion landing while its target sits buffered must not resurrect the message:
    // the same-task path purges via on_message_deleted, and the cross-task path (live
    // subscription, different handler) is caught by the flush's deletion-tombstone filter.
    // The filter keys on the POSITIVE tombstone, never STATE absence — an LRU-evicted (but
    // not deleted) message MUST still persist and ledger, or archive sync could silently
    // drop the exact history it exists to persist.
    #[tokio::test]
    async fn role_mentions_survive_a_reload() {
        let (_tmp, _guard) = init_test_db();
        let ids = vec!["ab".repeat(32), "cd".repeat(32)];
        let msg = Message { id: "pings-a-role".into(), content: "@Raid Team go".into(), at: 1_000_000, role_mentions: ids.clone(), here: true, ..Default::default() };
        save_message("npub1roles", &msg).await.unwrap();
        let (_, back) = get_message_by_id("pings-a-role").await.unwrap().unwrap();
        assert_eq!(back.role_mentions, ids, "through the message view");
        let last = get_all_chats_last_messages().await.unwrap();
        let row = last.values().flatten().find(|m| m.id == "pings-a-role").unwrap();
        assert_eq!(row.role_mentions, ids, "and the chat list's last messages");
    }

    #[tokio::test]
    async fn the_chat_lists_last_message_is_the_newest_to_the_millisecond() {
        let (_tmp, _guard) = init_test_db();
        let chat = "npub1samesecond";
        let later = Message { id: "sent-later".into(), content: "b".into(), at: 1_793_470_953_878, ..Default::default() };
        let earlier = Message { id: "sent-earlier".into(), content: "a".into(), at: 1_793_470_953_000, ..Default::default() };
        save_message(chat, &later).await.unwrap();
        save_message(chat, &earlier).await.unwrap();
        // The earlier one arrived last, as a catch-up batch can deliver them.
        crate::db::get_write_connection_guard_static().unwrap()
            .execute("UPDATE events SET received_at = received_at + 1000 WHERE id = 'sent-earlier'", [])
            .unwrap();
        let last = get_all_chats_last_messages().await.unwrap();
        let row = last.get(chat).and_then(|m| m.last()).unwrap();
        assert_eq!(row.id, "sent-later", "the newest by its ms, not by arrival");
        assert_eq!(row.at, 1_793_470_953_878, "and dated to the ms the chat view shows");
    }

    #[tokio::test]
    async fn a_writer_posts_provenance_survives_a_reload() {
        let (_tmp, _guard) = init_test_db();
        let msg = Message { id: "from-a-writer".into(), content: "announced".into(), at: 1_000_000, writer: true, ..Default::default() };
        save_message("npub1writers", &msg).await.unwrap();
        let (_, back) = get_message_by_id("from-a-writer").await.unwrap().unwrap();
        assert!(back.writer, "through the message view");
        let last = get_all_chats_last_messages().await.unwrap();
        assert!(last.values().flatten().find(|m| m.id == "from-a-writer").unwrap().writer, "and the chat list's last messages");
        let plain = Message { id: "from-the-open".into(), content: "said".into(), at: 1_000_001, ..Default::default() };
        save_message("npub1writers", &plain).await.unwrap();
        assert!(!get_message_by_id("from-the-open").await.unwrap().unwrap().1.writer);
    }

    #[tokio::test]
    async fn a_delete_tombstone_survives_a_restart() {
        // NIP-09 is best-effort: a relay that ignored it re-serves the wrap days
        // later. The events row is gone by then and the in-session tombstone set
        // died with the process — only the durable row lets ingest keep refusing.
        let (_tmp, _guard) = init_test_db();
        let msg = Message {
            id: "resurrect-me".into(), content: "note".into(), at: 1_000_000,
            mine: true, ..Default::default()
        };
        save_message("npub1notes", &msg).await.unwrap();
        add_message_tombstone("resurrect-me").unwrap();
        delete_event("resurrect-me").await.unwrap();

        // Simulated restart/swap: the in-session set dies...
        crate::db::close_database();
        assert!(!crate::state::was_message_deleted("resurrect-me"), "session set cleared");
        // ...and account init re-seeds the refusal from the durable rows.
        crate::state::seed_message_tombstones(load_message_tombstones().unwrap());
        assert!(crate::state::was_message_deleted("resurrect-me"), "the durable tombstone re-seeds");
    }

    #[tokio::test]
    async fn buffered_message_deleted_before_flush_never_persists() {
        let (_tmp, _guard) = init_test_db();
        let handler = crate::event_handler::NoOpEventHandler;
        let batcher = crate::event_handler::BatchingPersist::new(&handler);
        use crate::event_handler::InboundEventHandler;

        let chat = "npub1delchat";
        let mk = |id: &str| Message {
            id: id.into(), content: "x".into(), at: 9_500_000,
            npub: Some(chat.into()), ..Default::default()
        };
        let ledgered = |bytes: [u8; 32]| {
            let id = nostr_sdk::prelude::EventId::from_byte_array(bytes);
            crate::db::wrappers::load_negentropy_items().unwrap().iter().any(|(e, _)| *e == id)
        };

        // Same-task deletion (sync stream): commit_deletion fires on_message_deleted on
        // the batching handler → the buffered entry purges immediately.
        let m1 = mk("del_sametask");
        {
            let mut st = crate::state::STATE.lock().await;
            st.add_message_to_participant(chat, &m1);
        }
        batcher.buffer_persist(chat, &m1, Some(([0xD1u8; 32], 444)));
        {
            let mut st = crate::state::STATE.lock().await;
            st.remove_message("del_sametask");
        }
        batcher.on_message_deleted(chat, "del_sametask");
        assert_eq!(batcher.buffered(), 0, "deletion purges the buffered target");

        // Cross-task deletion (live subscription, plain handler): no purge call — the
        // deletion tombstone (recorded by commit_deletion) drops it at flush time.
        let m2 = mk("del_crosstask");
        {
            let mut st = crate::state::STATE.lock().await;
            st.add_message_to_participant(chat, &m2);
        }
        batcher.buffer_persist(chat, &m2, Some(([0xD2u8; 32], 555)));
        crate::state::note_message_deleted("del_crosstask");

        // LRU eviction is NOT deletion: gone from STATE, no tombstone → must persist.
        let m3 = mk("evicted_ok");
        let wrap_evicted = ([0xE0u8; 32], 666u64);
        {
            let mut st = crate::state::STATE.lock().await;
            st.add_message_to_participant(chat, &m3);
            st.remove_message("evicted_ok");
        }
        batcher.buffer_persist(chat, &m3, Some(wrap_evicted));

        assert_eq!(batcher.flush().await, 1, "tombstoned target dropped, evicted message written");
        assert!(!event_exists("del_sametask").unwrap(), "purged message never persisted");
        assert!(!event_exists("del_crosstask").unwrap(), "tombstoned message never persisted");
        assert!(event_exists("evicted_ok").unwrap(), "evicted-but-not-deleted message persisted");
        assert!(ledgered(wrap_evicted.0), "evicted message's wrapper ledgered with it");
    }
}

/// The stored context a pin proof needs to recover a message's wrap: its
/// `wrapper_event_id` and the rumor's stored tags (for the epoch binding).
/// `(wrapper_event_id, rumor tags)`.
type WrapContext = (Option<String>, Vec<Vec<String>>);

pub fn get_event_wrap_context(event_id: &str) -> Result<Option<WrapContext>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let row: Option<(Option<String>, String)> = conn
        .query_row(
            "SELECT unpack(wrapper_event_id), tags FROM events WHERE id = pack(?1)",
            rusqlite::params![event_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|e| format!("get wrap context: {e}"))?;
    Ok(row.map(|(wrap, tags_json)| {
        let tags: Vec<Vec<String>> = serde_json::from_str(&tags_json).unwrap_or_default();
        (wrap, tags)
    }))
}

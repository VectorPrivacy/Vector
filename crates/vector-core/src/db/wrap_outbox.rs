//! Gift wraps some target relay has not yet taken. The wrap is ciphertext addressed by its
//! `p` tag, so it is stored as it travels.

use rusqlite::{params, OptionalExtension};

/// Past this many, the oldest are let go.
const MAX_ROWS: i64 = 500;

#[derive(Clone, Debug)]
pub struct Owed {
    pub wrap_id: String,
    pub wrap_json: String,
    pub relays: Vec<String>,
    pub attempts: u32,
    pub created_at: u64,
}

/// Record that `relays` still lack this wrap, to be tried from `next_at`.
pub fn put(wrap_id: &str, wrap_json: &str, relays: &[String], next_at: u64) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    let relays = serde_json::to_string(relays).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO wrap_outbox (wrap_id, wrap_json, relays, attempts, next_at, created_at)
         VALUES (?1, hide_all(?2), ?3, 0, ?4, ?5)",
        params![wrap_id, wrap_json, relays, next_at as i64, crate::clock::now_secs() as i64],
    )
    .map_err(|e| format!("Failed to queue wrap: {e}"))?;
    conn.execute(
        "DELETE FROM wrap_outbox WHERE wrap_id NOT IN
            (SELECT wrap_id FROM wrap_outbox ORDER BY created_at DESC, rowid DESC LIMIT ?1)",
        params![MAX_ROWS],
    )
    .map_err(|e| format!("Failed to trim the wrap queue: {e}"))?;
    Ok(())
}

/// Strike `done` off what a wrap is owed; the row goes with its last relay.
pub fn settle(wrap_id: &str, done: &[String]) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    let Some(current) = conn
        .query_row("SELECT relays FROM wrap_outbox WHERE wrap_id = ?1", [wrap_id], |r| r.get::<_, String>(0))
        .optional()
        .map_err(|e| e.to_string())?
    else {
        return Ok(());
    };
    let norm = crate::inbox_relays::normalize_relay_url;
    let mut relays: Vec<String> = serde_json::from_str(&current).unwrap_or_default();
    relays.retain(|u| !done.iter().any(|d| norm(d) == norm(u)));
    if relays.is_empty() {
        conn.execute("DELETE FROM wrap_outbox WHERE wrap_id = ?1", [wrap_id])
    } else {
        let json = serde_json::to_string(&relays).map_err(|e| e.to_string())?;
        conn.execute("UPDATE wrap_outbox SET relays = ?1 WHERE wrap_id = ?2", params![json, wrap_id])
    }
    .map_err(|e| format!("Failed to settle a queued wrap: {e}"))?;
    Ok(())
}

pub fn remove(wrap_ids: &[String]) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    for id in wrap_ids {
        conn.execute("DELETE FROM wrap_outbox WHERE wrap_id = ?1", [id]).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Wraps whose next try has come, oldest first.
pub fn due(now: u64, limit: usize) -> Result<Vec<Owed>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare(
            "SELECT wrap_id, show(wrap_json), relays, attempts, created_at FROM wrap_outbox
             WHERE next_at <= ?1 AND show(wrap_json) != '' ORDER BY created_at, rowid LIMIT ?2",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![now as i64, limit as i64], |r| {
            Ok(Owed {
                wrap_id: r.get(0)?,
                wrap_json: r.get(1)?,
                relays: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(),
                attempts: r.get::<_, i64>(3)? as u32,
                created_at: r.get::<_, i64>(4)? as u64,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

/// When the earliest queued wrap is next due.
pub fn next_at() -> Result<Option<u64>, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row("SELECT MIN(next_at) FROM wrap_outbox", [], |r| r.get::<_, Option<i64>>(0))
        .map(|t| t.map(|t| t as u64))
        .map_err(|e| e.to_string())
}

pub fn retry_at(wrap_id: &str, attempts: u32, next_at: u64) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "UPDATE wrap_outbox SET attempts = ?1, next_at = ?2 WHERE wrap_id = ?3",
        params![attempts, next_at as i64, wrap_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Make everything queued due now.
pub fn hurry() -> Result<usize, String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute("UPDATE wrap_outbox SET next_at = 0 WHERE next_at > 0", []).map_err(|e| e.to_string())
}

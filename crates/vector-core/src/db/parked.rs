//! Gift wraps the account's signer hasn't opened yet, kept until it does ([`crate::parked`]).

use nostr_sdk::prelude::{Event, EventId, Timestamp};

/// A kept wrap.
pub struct ParkedWrap {
    pub wrap: Event,
    /// Whether it arrived live, so it is announced as news when it opens.
    pub is_new: bool,
    /// Answers so far that couldn't open it.
    pub tries: u32,
}

/// Keep `wrap`, not to be asked about again before `due_at` (unix secs). One already kept
/// takes the new count and time.
pub fn save(wrap: &Event, is_new: bool, tries: u32, due_at: u64) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.prepare_cached(
        "INSERT INTO parked_wraps (wrapper_id, wrapper_created_at, wrap, is_new, tries, due_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(wrapper_id) DO UPDATE SET tries = excluded.tries, due_at = excluded.due_at",
    )
    .and_then(|mut stmt| {
        stmt.execute(rusqlite::params![
            &wrap.id.as_bytes()[..],
            wrap.created_at.as_secs() as i64,
            wrap.as_json(),
            is_new,
            tries,
            due_at as i64
        ])
    })
    .map_err(|e| format!("Failed to keep an unopened wrap: {e}"))?;
    Ok(())
}

pub fn remove(id: &[u8; 32]) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.prepare_cached("DELETE FROM parked_wraps WHERE wrapper_id = ?1")
        .and_then(|mut stmt| stmt.execute([&id[..]]))
        .map_err(|e| format!("Failed to drop a kept wrap: {e}"))?;
    Ok(())
}

pub fn load(id: &[u8; 32]) -> Option<ParkedWrap> {
    let conn = super::get_db_connection_guard_static().ok()?;
    let (json, is_new, tries) = conn
        .prepare_cached("SELECT wrap, is_new, tries FROM parked_wraps WHERE wrapper_id = ?1")
        .and_then(|mut stmt| {
            stmt.query_row([&id[..]], |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?, row.get::<_, u32>(2)?)))
        })
        .ok()?;
    let wrap = crate::event_json::event(&json).ok()?;
    Some(ParkedWrap { wrap, is_new, tries })
}

fn ids(raw: Vec<u8>) -> rusqlite::Result<[u8; 32]> {
    raw.try_into().map_err(|raw: Vec<u8>| rusqlite::Error::InvalidParameterCount(raw.len(), 32))
}

/// Every kept wrap with when it may next be asked about, oldest first.
pub fn waiting() -> Result<Vec<([u8; 32], u64)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare_cached("SELECT wrapper_id, due_at FROM parked_wraps ORDER BY wrapper_created_at, wrapper_id")
        .map_err(|e| format!("Failed to read kept wraps: {e}"))?;
    let rows = stmt
        .query_map([], |row| Ok((ids(row.get(0)?)?, row.get::<_, i64>(1)? as u64)))
        .map_err(|e| format!("Failed to read kept wraps: {e}"))?;
    Ok(rows.flatten().collect())
}

/// The kept wraps as negentropy items: this device holds them, so no relay need resend them.
pub fn negentropy_items(since_secs: u64) -> Result<Vec<(EventId, Timestamp)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut stmt = conn
        .prepare_cached("SELECT wrapper_id, wrapper_created_at FROM parked_wraps WHERE wrapper_created_at >= ?1")
        .map_err(|e| format!("Failed to read kept wraps: {e}"))?;
    let rows = stmt
        .query_map([since_secs as i64], |row| {
            Ok((EventId::from_byte_array(ids(row.get(0)?)?), Timestamp::from_secs(row.get::<_, i64>(1)? as u64)))
        })
        .map_err(|e| format!("Failed to read kept wraps: {e}"))?;
    Ok(rows.flatten().collect())
}

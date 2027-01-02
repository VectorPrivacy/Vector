//! Storage kept small: Control wraps held as bytes instead of JSON, and the file handed back to
//! the disk when much of it stands empty.

use nostr_sdk::prelude::*;

/// What a packed wrap starts with, long enough that a body that failed to decrypt never does. One
/// stored as JSON starts with `{`.
const PACKED: [u8; 4] = [1, b'c', b'w', 1];
/// [`PACKED`], created_at, kind, id, author, signature, how the content is kept, tags length.
const HEAD: usize = 4 + 8 + 2 + 32 + 32 + 64 + 1 + 4;
const CONTENT_TEXT: u8 = 0;
const CONTENT_BASE64: u8 = 1;

/// A wrap as stored: base64 content as its bytes, a quarter smaller than the JSON and quicker to
/// read. JSON when the packed form would not give back the very same event.
pub(crate) fn pack_wrap(wrap: &Event) -> Vec<u8> {
    let base64 = &crate::simd::base64::STANDARD;
    let tags = serde_json::to_vec(&wrap.tags).unwrap_or_default();
    let decoded = base64.decode_to_vec(wrap.content.as_bytes()).ok().filter(|raw| base64.encode_to_string(raw) == wrap.content);
    let (how, content) = match &decoded {
        Some(raw) => (CONTENT_BASE64, raw.as_slice()),
        None => (CONTENT_TEXT, wrap.content.as_bytes()),
    };
    let mut out = Vec::with_capacity(HEAD + tags.len() + content.len());
    out.extend_from_slice(&PACKED);
    out.extend_from_slice(&wrap.created_at.as_secs().to_le_bytes());
    out.extend_from_slice(&wrap.kind.as_u16().to_le_bytes());
    out.extend_from_slice(wrap.id.as_bytes());
    out.extend_from_slice(wrap.pubkey.as_bytes());
    out.extend_from_slice(wrap.sig.as_bytes());
    out.push(how);
    out.extend_from_slice(&(tags.len() as u32).to_le_bytes());
    out.extend_from_slice(&tags);
    out.extend_from_slice(content);
    match unpack(&out) {
        Some(same) if same == *wrap && same.as_json() == wrap.as_json() => out,
        _ => wrap.as_json().into_bytes(),
    }
}

/// The wrap a stored body holds, in either form. `Err` when the bytes are neither: a body that
/// did not decrypt.
pub(crate) fn unpack_wrap(body: &[u8]) -> Result<Option<Event>, String> {
    match body {
        _ if body.starts_with(&PACKED) => Ok(unpack(body)),
        [b'{', ..] => Ok(std::str::from_utf8(body).ok().and_then(|json| crate::event_json::event(json).ok())),
        _ => Err("a wrap held did not decrypt".into()),
    }
}

fn unpack(body: &[u8]) -> Option<Event> {
    let (head, rest) = body.split_at_checked(HEAD)?;
    let mut at = PACKED.len();
    let mut take = |n: usize| {
        at += n;
        &head[at - n..at]
    };
    let created_at = u64::from_le_bytes(take(8).try_into().ok()?);
    let kind = u16::from_le_bytes(take(2).try_into().ok()?);
    let id: [u8; 32] = take(32).try_into().ok()?;
    let pubkey: [u8; 32] = take(32).try_into().ok()?;
    let sig: [u8; 64] = take(64).try_into().ok()?;
    let how = take(1)[0];
    let (tags, content) = rest.split_at_checked(u32::from_le_bytes(take(4).try_into().ok()?) as usize)?;
    let tags: Vec<Vec<String>> = if tags == b"[]" { Vec::new() } else { serde_json::from_slice(tags).ok()? };
    let content = match how {
        CONTENT_BASE64 => crate::simd::base64::STANDARD.encode_to_string(content),
        CONTENT_TEXT => String::from_utf8(content.to_vec()).ok()?,
        _ => return None,
    };
    Some(Event::new(
        EventId::from_byte_array(id),
        PublicKey::from_byte_array(pubkey),
        Timestamp::from_secs(created_at),
        Kind::from_u16(kind),
        tags.into_iter().map(Tag::parse).collect::<Result<Vec<_>, _>>().ok()?,
        content,
        Signature::from_byte_array(sig),
    ))
}

/// Set once every wrap stored as JSON has been packed.
const PACKED_KEY: &str = "control_wraps_packed";
/// Wraps rewritten per transaction: a kill loses no more than this many rewrites.
const BATCH: i64 = 256;

/// Shrink this account's file, once it is unlocked: pack the wraps an older build stored, then
/// hand back the pages left empty. Costs two small reads when there is nothing to do.
pub fn compact_storage() -> Result<(), String> {
    let upgrading = super::upgrade::begin();
    pack_stored_wraps()?;
    reclaim(upgrading)
}

fn pack_stored_wraps() -> Result<(), String> {
    if super::get_sql_setting(PACKED_KEY.to_string())?.is_some() {
        return Ok(());
    }
    if crate::state::is_encryption_enabled_fast() && !crate::state::ENCRYPTION_KEY.has_key() {
        return Err("locked".into());
    }
    let (mut after, mut packed) = (0i64, 0usize);
    let last_row: i64 = super::get_db_connection_guard_static()?
        .query_row("SELECT IFNULL(MAX(rowid), 0) FROM community_control_wraps", [], |r| r.get(0))
        .map_err(|e| format!("pack wraps: {e}"))?;
    loop {
        // Held over the batch, so no key change lands between the read and the write.
        let _seal = crate::crypto::gate::sealing();
        let conn = super::get_write_connection_guard_static()?;
        let tx = conn.unchecked_transaction().map_err(|e| format!("pack wraps: {e}"))?;
        let rows: Vec<(i64, Vec<u8>)> = tx
            .prepare_cached("SELECT rowid, wrap FROM community_control_wraps WHERE rowid > ?1 AND wrap IS NOT NULL ORDER BY rowid LIMIT ?2")
            .and_then(|mut s| s.query_map([after, BATCH], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
            .map_err(|e| format!("pack wraps: {e}"))?;
        let Some((last, _)) = rows.last() else {
            tx.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, '1')", [PACKED_KEY]).map_err(|e| format!("pack wraps: {e}"))?;
            tx.commit().map_err(|e| format!("pack wraps: {e}"))?;
            break;
        };
        after = *last;
        super::upgrade::at(after as f32 / last_row.max(1) as f32);
        let bodies: Vec<(i64, Vec<u8>)> = crate::crypto::open_batch(|o| rows.into_iter().map(|(row, body)| (row, o.open_blob_owned(body))).collect());
        crate::crypto::seal_batch(|sealer| -> Result<(), String> {
            let mut write = tx.prepare_cached("UPDATE community_control_wraps SET wrap = ?2 WHERE rowid = ?1").map_err(|e| format!("pack wraps: {e}"))?;
            for (row, body) in bodies {
                // One that did not decrypt, or is no event, stays for its reader to judge.
                if body.first() != Some(&b'{') {
                    continue;
                }
                let Ok(Some(wrap)) = unpack_wrap(&body) else { continue };
                let small = pack_wrap(&wrap);
                if small.starts_with(&PACKED) && small.len() < body.len() {
                    write.execute(rusqlite::params![row, sealer.seal_blob(&small)?]).map_err(|e| format!("pack wraps: {e}"))?;
                    packed += 1;
                }
            }
            Ok(())
        })?;
        tx.commit().map_err(|e| format!("pack wraps: {e}"))?;
    }
    if packed > 0 {
        crate::log_info!("[db] packed {packed} control wraps");
    }
    Ok(())
}

/// Empty pages worth handing back: a quarter of the file, and at least this much.
const RECLAIM_BYTES: i64 = 8 << 20;
/// When a rebuild last failed (a full disk, most likely), and how long the next one waits.
const VACUUM_FAILED_KEY: &str = "vacuum_failed_at";
const RETRY_SECS: i64 = 3 * 24 * 60 * 60;
/// Set while pages are known to stand part empty, which no count of empty ones shows.
pub(super) const REBUILD_OWED_KEY: &str = "rebuild_owed";

/// Have the next unlock rebuild the file: the rows in it have shrunk where they stand.
pub(super) fn owe_rebuild(conn: &rusqlite::Connection) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) SELECT ?1, '1' FROM pragma_page_count, pragma_page_size WHERE page_count * page_size >= ?2",
        rusqlite::params![REBUILD_OWED_KEY, RECLAIM_BYTES],
    )
    .map(|_| ())
    .map_err(|e| format!("reclaim: {e}"))
}

/// Rebuild the file now, so no page still holds text a sealing pass replaced. The pass marks the
/// rebuild owed in its own transaction: one that can't run, or is cut short, runs at an unlock.
pub(super) fn scrub(conn: &rusqlite::Connection) {
    let number = |pragma: &str| conn.query_row(&format!("PRAGMA {pragma}"), [], |r| r.get::<_, i64>(0)).unwrap_or(0);
    let used = (number("page_count") - number("freelist_count")) * number("page_size");
    if can_vacuum(conn, used) && vacuum(conn).is_ok() {
        let _ = conn.execute("DELETE FROM settings WHERE key = ?1", [REBUILD_OWED_KEY]);
    }
}

/// Rebuild the file without its empty space, once owed or once empty pages are a quarter of it.
/// Never needed to go on: SQLite reuses them, so any failure waits for a later login.
fn reclaim(upgrading: super::upgrade::Working) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    let number = |pragma: &str| conn.query_row(&format!("PRAGMA {pragma}"), [], |r| r.get::<_, i64>(0)).map_err(|e| format!("reclaim: {e}"));
    let (pages, empty, size) = (number("page_count")?, number("freelist_count")?, number("page_size")?);
    let owed = conn.query_row("SELECT EXISTS(SELECT 1 FROM settings WHERE key = ?1)", [REBUILD_OWED_KEY], |r| r.get::<_, bool>(0)).unwrap_or(false);
    // Tidying up after deletions is no upgrade.
    let _upgrading = owed.then_some(upgrading);
    let settled = || conn.execute("DELETE FROM settings WHERE key = ?1", [REBUILD_OWED_KEY]).map(|_| ()).map_err(|e| format!("reclaim: {e}"));
    if !owed && (empty * 4 < pages || empty * size < RECLAIM_BYTES) {
        return Ok(());
    }
    let now = crate::clock::now_secs() as i64;
    let failed_at: i64 = conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [VACUUM_FAILED_KEY], |r| r.get::<_, String>(0))
        .ok()
        .and_then(|at| at.parse().ok())
        .unwrap_or(0);
    if now - failed_at < RETRY_SECS {
        return Ok(());
    }
    if !can_vacuum(&conn, (pages - empty) * size) {
        return Ok(());
    }
    if let Err(e) = vacuum(&conn) {
        let _ = conn.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)", rusqlite::params![VACUUM_FAILED_KEY, now.to_string()]);
        return Err(e);
    }
    crate::log_info!("[db] rebuilt: {} MB to {} MB", pages * size >> 20, number("page_count")? * size >> 20);
    settled()
}

/// The most of a database rebuilt on Android, where SQLite is built to keep temporary files,
/// `VACUUM`'s copy of the whole among them, in memory.
const ANDROID_REBUILD_BYTES: i64 = 96 << 20;

/// The web's file is mirrored elsewhere, whole or by page: it reuses its pages instead.
#[cfg(target_arch = "wasm32")]
fn can_vacuum(_: &rusqlite::Connection, _: i64) -> bool {
    false
}

/// Whether this device has the room to rebuild `bytes` of database.
#[cfg(not(target_arch = "wasm32"))]
fn can_vacuum(conn: &rusqlite::Connection, bytes: i64) -> bool {
    if cfg!(target_os = "android") && bytes > ANDROID_REBUILD_BYTES {
        return false;
    }
    // The rebuilt copy, then the same pages again through the write-ahead log.
    let need = bytes as u64 * 2 + (64 << 20);
    conn.path().is_none_or(|p| crate::diskspace::ensure_room(std::path::Path::new(p), need).is_ok())
}

/// `VACUUM`, its copy of the database built in a file beside it, not in RAM.
pub(crate) fn vacuum(conn: &rusqlite::Connection) -> Result<(), String> {
    super::upgrade::unmeasured();
    let beside = conn.path().and_then(|p| std::path::Path::new(p).parent()).map(|p| p.to_string_lossy().replace('\'', "''")).unwrap_or_default();
    // Process-wide, and only this connection keeps temporary files.
    let done = conn.execute_batch(&format!("PRAGMA temp_store_directory = '{beside}'; PRAGMA temp_store = FILE; VACUUM; PRAGMA wal_checkpoint(TRUNCATE);"));
    let _ = conn.execute_batch("PRAGMA temp_store = MEMORY; PRAGMA temp_store_directory = '';");
    done.map_err(|e| format!("vacuum: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrap(content: &str, tags: Vec<Tag>) -> Event {
        EventBuilder::new(Kind::GiftWrap, content).tags(tags).custom_created_at(Timestamp::from_secs(1_700_000_000)).finalize(&Keys::generate()).unwrap()
    }

    #[test]
    fn a_packed_wrap_reads_back_as_the_same_event() {
        let sealed = crate::simd::base64::STANDARD.encode_to_string(&[7u8; 600]);
        let tag = |v: &[&str]| Tag::parse(v.iter().map(|s| s.to_string())).unwrap();
        for (content, tags) in [
            (sealed.as_str(), vec![]),
            (sealed.as_str(), vec![tag(&["p", &"ab".repeat(32)]), tag(&["expiration", "1800000000"]), tag(&["x", "quote \" and \\ 🌍", ""])]),
            ("", vec![]),
            ("not base64: héllo", vec![]),
            ("QQ", vec![]),
            // Decodes, but not back to the same text.
            ("QR==", vec![]),
        ] {
            let wrap = wrap(content, tags);
            let body = pack_wrap(&wrap);
            assert!(body.starts_with(&PACKED));
            let back = unpack_wrap(&body).unwrap().unwrap();
            assert_eq!(back.as_json(), wrap.as_json());
            assert!(back.verify().is_ok());
            assert_eq!(unpack_wrap(wrap.as_json().as_bytes()).unwrap().unwrap(), back, "a body stored as JSON still reads");
        }
        let small = pack_wrap(&wrap(&sealed, vec![]));
        assert!(small.len() < 600 + HEAD + 8);
    }

    #[test]
    fn a_body_that_is_neither_form_is_an_error_and_a_cut_one_is_no_event() {
        assert!(unpack_wrap(&[]).is_err());
        assert!(unpack_wrap(&[0x9c; 40]).is_err());
        assert!(unpack_wrap(&[1; 400]).is_err(), "the first byte alone is chance");
        let body = pack_wrap(&wrap("QUJD", vec![]));
        for cut in [PACKED.len(), HEAD - 1, HEAD, HEAD + 1] {
            assert_eq!(unpack_wrap(&body[..cut]).unwrap(), None);
        }
    }

    #[test]
    fn stored_wraps_are_packed_once_and_stay_sealed() {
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
        let wraps: Vec<Event> = (0..600u32).map(|i| wrap(&crate::simd::base64::STANDARD.encode_to_string(&i.to_le_bytes().repeat(200)), vec![])).collect();
        let rows: Vec<([u8; 32], u64, Option<Vec<u8>>)> =
            wraps.iter().enumerate().map(|(i, w)| (*w.id.as_bytes(), i as u64, Some(w.as_json().into_bytes()))).collect();
        crate::db::community::store_control_wraps("c", &[1; 32], 1, 5, &rows).unwrap();
        let size = || -> i64 {
            crate::db::get_db_connection_guard_static().unwrap().query_row("SELECT SUM(length(wrap)) FROM community_control_wraps", [], |r| r.get(0)).unwrap()
        };
        let before = size();
        let held = || -> std::collections::HashMap<EventId, String> {
            crate::db::community::control_wrap_page("c", &[1; 32], None, 1000)
                .unwrap()
                .into_iter()
                .map(|(id, _, body)| (EventId::from_byte_array(id), unpack_wrap(&body).unwrap().unwrap().as_json()))
                .collect()
        };
        let json = held();
        assert_eq!(json.len(), 600);
        compact_storage().unwrap();
        assert!(size() * 5 < before * 4, "{before} -> {}", size());
        assert_eq!(held(), json);
        let packed = crate::db::community::control_wrap_page("c", &[1; 32], None, 1000).unwrap();
        assert!(packed.iter().all(|(_, _, body)| body.starts_with(&PACKED)));
        let on_disk: Vec<u8> = crate::db::get_db_connection_guard_static().unwrap().query_row("SELECT wrap FROM community_control_wraps LIMIT 1", [], |r| r.get(0)).unwrap();
        assert!(!packed.iter().any(|(_, _, body)| *body == on_disk), "sealed on disk");
        assert_eq!(crate::db::get_sql_setting(PACKED_KEY.into()).unwrap().as_deref(), Some("1"));
    }

    #[test]
    fn empty_pages_go_back_to_the_disk_once_they_are_many() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let pages = || -> i64 { crate::db::get_db_connection_guard_static().unwrap().query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap() };
        {
            let conn = crate::db::get_write_connection_guard_static().unwrap();
            conn.execute_batch(
                "CREATE TABLE filler (b BLOB); WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1200) \
                 INSERT INTO filler SELECT randomblob(10000) FROM n;",
            )
            .unwrap();
        }
        let full = pages();
        reclaim(crate::db::upgrade::begin()).unwrap();
        assert_eq!(pages(), full, "nothing empty, nothing rebuilt");
        crate::db::get_write_connection_guard_static().unwrap().execute_batch("DROP TABLE filler").unwrap();
        assert_eq!(pages(), full);
        reclaim(crate::db::upgrade::begin()).unwrap();
        assert!(pages() * 4 < full);
        let owed = || crate::db::get_sql_setting(REBUILD_OWED_KEY.into()).unwrap().is_some();
        owe_rebuild(&crate::db::get_write_connection_guard_static().unwrap()).unwrap();
        assert!(!owed(), "too small to be worth rebuilding");
        crate::db::get_write_connection_guard_static().unwrap().execute_batch(
            "CREATE TABLE filler (b BLOB); WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 30000) \
             INSERT INTO filler SELECT randomblob(900) FROM n; UPDATE filler SET b = substr(b, 1, 500);",
        ).unwrap();
        let loose = pages();
        reclaim(crate::db::upgrade::begin()).unwrap();
        assert_eq!(pages(), loose, "part-empty pages alone are not noticed");
        owe_rebuild(&crate::db::get_write_connection_guard_static().unwrap()).unwrap();
        reclaim(crate::db::upgrade::begin()).unwrap();
        assert!(pages() * 4 < loose * 3 && !owed());
        let conn = crate::db::get_write_connection_guard_static().unwrap();
        assert_eq!(conn.query_row("PRAGMA temp_store", [], |r| r.get::<_, i64>(0)).unwrap(), 2, "small sorts stay in memory");
    }
}

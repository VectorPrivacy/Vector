//! Hex text kept as its bytes: ids, and text sealed at rest, take half the room in rows and
//! indexes. SQL packs what it binds with `pack(?)` and reads back with `unpack(col)`, or a row
//! reader takes [`Packed`]; everything outside the statements sees the same hex text as ever.
//!
//! Packing is one to one: any text that is whole lowercase hex of [`MIN_HEX`] digits or more is
//! packed, whatever it means, and a BLOB in a `TEXT` column is always such text.

use crate::simd::hex::{bytes_to_hex_string, hex_string_to_bytes_checked, hex_to_bytes_32_checked};
use rusqlite::functions::FunctionFlags;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, Value, ValueRef};

/// The shortest text packed: sealed empty text. Ids are longer.
const MIN_HEX: usize = 56;

/// Every column holding packed text. All are declared `TEXT`.
pub(crate) const PACKED: &[(&str, &[&str])] = &[
    ("events", &["id", "content", "reference_id", "wrapper_event_id", "preview_metadata"]),
    ("attachments", &["event_id", "hash", "key", "nonce", "name", "url", "img_meta", "original_hash", "fallback_urls", "stream"]),
    ("threads", &["event_id", "root", "title"]),
    ("thread_states", &["id", "post", "title"]),
    ("deleted_messages", &["event_id"]),
    ("nip17_wrap_keys", &["wrap_event_id", "rumor_id", "recipient_pubkey"]),
    ("community_message_keys", &["outer_event_id", "message_id", "relays"]),
    ("community_wrap_owners", &["outer_event_id", "message_id", "relays"]),
];

/// Whether `table` stores `col` packed.
pub(crate) fn is_packed(table: &str, col: &str) -> bool {
    PACKED.iter().any(|(t, cols)| *t == table && cols.contains(&col))
}

/// The bytes `text` packs to, or `None` for text kept as it is.
pub(crate) fn pack_text(text: &[u8]) -> Option<Vec<u8>> {
    if text.len() < MIN_HEX || !text.len().is_multiple_of(2) || !no_capitals(text) {
        return None;
    }
    hex_string_to_bytes_checked(std::str::from_utf8(text).ok()?)
}

/// Whether hex digits are all lowercase: a capital letter alone lacks this bit.
fn no_capitals(text: &[u8]) -> bool {
    text.iter().fold(0xff, |all, b| all & b) & 0x20 != 0
}

/// What `pack` gives SQLite. An id, which is most of them, never touches the heap.
enum Out {
    Id([u8; 32]),
    Any(Value),
}

impl rusqlite::ToSql for Out {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(match self {
            Out::Id(id) => ToSqlOutput::Borrowed(ValueRef::Blob(id)),
            Out::Any(value) => ToSqlOutput::Borrowed(value.into()),
        })
    }
}

/// `value` as a packed column stores it.
pub(crate) fn pack_value(value: Value) -> Value {
    match value {
        Value::Text(s) => pack_text(s.as_bytes()).map_or(Value::Text(s), Value::Blob),
        other => other,
    }
}

/// A packed column's cell as the text it stands for.
pub(crate) fn unpack_value(value: Value) -> Value {
    match value {
        Value::Blob(b) => Value::Text(bytes_to_hex_string(&b)),
        other => other,
    }
}

/// Packed text, read back as text.
pub(crate) struct Packed(pub String);

impl FromSql for Packed {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value {
            ValueRef::Text(t) => String::from_utf8(t.to_vec()).map(Packed).map_err(|e| FromSqlError::Other(Box::new(e))),
            ValueRef::Blob(b) => Ok(Packed(bytes_to_hex_string(b))),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

fn owned(raw: ValueRef<'_>) -> rusqlite::Result<Value> {
    Value::try_from(raw).map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))
}

/// Teach `conn` the `pack` and `unpack` functions its statements use.
pub(crate) fn install(conn: &rusqlite::Connection) -> rusqlite::Result<()> {
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC | FunctionFlags::SQLITE_INNOCUOUS;
    conn.create_scalar_function("pack", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        if let ValueRef::Text(t) = raw {
            if t.len() == 64 && no_capitals(t) {
                if let Some(id) = std::str::from_utf8(t).ok().and_then(hex_to_bytes_32_checked) {
                    return Ok(Out::Id(id));
                }
            } else if let Some(bytes) = pack_text(t) {
                return Ok(Out::Any(Value::Blob(bytes)));
            }
        }
        Ok(Out::Any(owned(raw)?))
    })?;
    conn.create_scalar_function("unpack", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        if let ValueRef::Blob(b) = raw {
            return Ok(ToSqlOutput::Owned(Value::Text(bytes_to_hex_string(b))));
        }
        Ok(ToSqlOutput::Owned(owned(raw)?))
    })
}

/// Rows rewritten by one statement of [`pack_tables`].
const STEP_ROWS: usize = 4096;

/// Building an index over a row, against rewriting the row.
const INDEX_COST: f32 = 0.1;

/// How much of [`pack_tables`] is done, in rows rewritten.
struct Progress {
    held: std::collections::HashMap<&'static str, f32>,
    total: f32,
    done: f32,
}

impl Progress {
    fn over(tx: &rusqlite::Transaction) -> Result<Self, String> {
        let number = |sql: String| tx.query_row(&sql, [], |r| r.get::<_, i64>(0)).map(|n| n as f32).map_err(|e| format!("pack: {e}"));
        let mut held = std::collections::HashMap::new();
        let mut total = 0.;
        for (table, _) in PACKED {
            let rows = number(format!("SELECT COUNT(*) FROM {table}"))?;
            let indexes = number(format!("SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND tbl_name = '{table}' AND sql IS NOT NULL"))?;
            total += rows * (1. + INDEX_COST * indexes);
            held.insert(*table, rows);
        }
        Ok(Self { held, total: total.max(1.), done: 0. })
    }

    fn rows(&mut self, n: f32) {
        self.done += n;
        let share = super::schema::PACK_SHARE;
        super::upgrade::at(share.start + (share.end - share.start) * self.done / self.total);
    }
}

/// Pack every column of [`PACKED`] in place, leaving rows of nothing but plain text untouched.
pub(crate) fn pack_tables(tx: &rusqlite::Transaction) -> Result<(), String> {
    // Children name their parent's id, so both sides move before either is checked.
    tx.execute_batch("PRAGMA defer_foreign_keys = ON").map_err(|e| format!("pack: {e}"))?;
    let mut progress = Progress::over(tx)?;
    for (table, cols) in PACKED {
        // An index over a column being rewritten is quicker built once at the end.
        let indexes: Vec<(String, String)> = tx
            .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'index' AND tbl_name = ?1 AND sql IS NOT NULL")
            .and_then(|mut s| s.query_map([table], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
            .map_err(|e| format!("pack {table}: indexes: {e}"))?;
        for (name, _) in &indexes {
            tx.execute_batch(&format!("DROP INDEX {name}")).map_err(|e| format!("pack {table}: {name}: {e}"))?;
        }
        let set = cols.iter().map(|c| format!("{c} = pack({c})")).collect::<Vec<_>>().join(", ");
        // In steps: SQLite keeps what one statement changed in memory until it ends.
        let mut step = tx
            .prepare(&format!("SELECT MAX(rowid) FROM (SELECT rowid FROM {table} WHERE rowid > ?1 ORDER BY rowid LIMIT {STEP_ROWS})"))
            .map_err(|e| format!("pack {table}: {e}"))?;
        let mut update = tx.prepare(&format!("UPDATE {table} SET {set} WHERE rowid > ?1 AND rowid <= ?2")).map_err(|e| format!("pack {table}: {e}"))?;
        let mut done = i64::MIN;
        while let Some(end) = step.query_row([done], |r| r.get::<_, Option<i64>>(0)).map_err(|e| format!("pack {table}: {e}"))? {
            progress.rows(update.execute([done, end]).map_err(|e| format!("pack {table}: {e}"))? as f32);
            done = end;
        }
        let rows = progress.held[table];
        for (name, sql) in &indexes {
            tx.execute_batch(sql).map_err(|e| format!("pack {table}: {name}: {e}"))?;
            progress.rows(rows * INDEX_COST);
        }
    }
    Ok(())
}

/// Refuse, on this connection, a write that leaves a packed column holding text that packs:
/// lookups would never find it.
#[cfg(test)]
pub(crate) fn guard(conn: &rusqlite::Connection) -> rusqlite::Result<()> {
    for (table, cols) in PACKED {
        let loose = cols.iter().map(|c| format!("(typeof(NEW.{c}) = 'text' AND typeof(pack(NEW.{c})) = 'blob')")).collect::<Vec<_>>().join(" OR ");
        for op in ["INSERT", "UPDATE"] {
            conn.execute_batch(&format!(
                "CREATE TEMP TRIGGER packed_{table}_{op} BEFORE {op} ON main.{table} WHEN {loose} \
                 BEGIN SELECT RAISE(ABORT, 'unpacked hex in {table}'); END;"
            ))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn() -> rusqlite::Connection {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        install(&conn).unwrap();
        conn
    }

    #[test]
    fn packing_gives_back_the_same_text() {
        let conn = conn();
        let cases = [
            String::new(), "hello".into(), "pending-1700000000".into(), "a".repeat(64), "0".repeat(56),
            "a".repeat(55), "a".repeat(57), "A".repeat(64), format!("{}g", "a".repeat(63)), "é".repeat(40), "7".repeat(4000),
        ];
        for text in cases {
            let back: String = conn.query_row("SELECT unpack(pack(?1))", [&text], |r| r.get(0)).unwrap();
            assert_eq!(back, text);
            assert_eq!(unpack_value(pack_value(Value::Text(text.clone()))), Value::Text(text.clone()));
            let read: Packed = conn.query_row("SELECT pack(?1)", [&text], |r| r.get(0)).unwrap();
            assert_eq!(read.0, text);
            let blob: bool = conn.query_row("SELECT typeof(pack(?1)) = 'blob'", [&text], |r| r.get(0)).unwrap();
            assert_eq!(blob, text.len() >= 56 && text.len() % 2 == 0 && text.bytes().all(|b| b"0123456789abcdef".contains(&b)));
        }
        let null: Option<String> = conn.query_row("SELECT unpack(pack(NULL))", [], |r| r.get(0)).unwrap();
        assert_eq!(null, None);
    }

    #[test]
    fn a_packed_bind_finds_its_row_through_the_index() {
        let conn = conn();
        conn.execute_batch("CREATE TABLE t (id TEXT PRIMARY KEY)").unwrap();
        let id = "ab".repeat(32);
        conn.execute("INSERT INTO t VALUES (pack(?1))", [&id]).unwrap();
        for (sql, arg) in [
            ("SELECT unpack(id) FROM t WHERE id = pack(?1)", id.clone()),
            ("SELECT unpack(id) FROM t WHERE id IN (SELECT pack(value) FROM json_each(?1))", format!("[\"{id}\"]")),
        ] {
            assert_eq!(conn.query_row(sql, [&arg], |r| r.get::<_, String>(0)).unwrap(), id);
            let plan: Vec<String> = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap()
                .query_map([&arg], |r| r.get(3)).unwrap().map(Result::unwrap).collect();
            assert!(plan.iter().any(|p| p.starts_with("SEARCH t")), "{plan:?}");
        }
    }

    #[test]
    fn packing_a_store_keeps_every_row_its_order_and_its_indexes() {
        let mut conn = crate::db::schema::migrated_for_tests();
        let hex = |n: i64| format!("{n:064x}");
        conn.execute("INSERT INTO chats (id, chat_identifier, chat_type, participants, created_at) VALUES (1, 'c', 0, '[]', 1)", []).unwrap();
        for n in (0..300).rev() {
            let content = ["plain words".to_string(), "9c".repeat(28 + n as usize), "9C".repeat(40), String::new()][n as usize % 4].clone();
            let id = if n % 50 == 7 { format!("pending-{n}") } else { hex(n) };
            conn.execute(
                "INSERT INTO events (id, kind, chat_id, content, reference_id, wrapper_event_id, created_at, received_at) VALUES (?1, 14, 1, ?2, ?3, ?4, 1, 1)",
                rusqlite::params![id, content, (n % 3 == 0).then(|| hex(n + 1)), (n % 5 != 0).then(|| hex(n + 9_000))],
            )
            .unwrap();
            conn.execute("INSERT INTO attachments (event_id, att_index, hash, key, url) VALUES (?1, 0, ?2, ?3, 'https://x')", [&id, &hex(n % 9), &content]).unwrap();
        }
        let rows = |conn: &rusqlite::Connection| -> Vec<String> {
            let sql = "SELECT e.rowid || '|' || unpack(e.id) || '|' || unpack(e.content) || '|' || IFNULL(unpack(e.reference_id), '-') || '|' \
                       || IFNULL(unpack(e.wrapper_event_id), '-') || '|' || a.id || '|' || unpack(a.hash) || '|' || unpack(a.key) || a.url \
                       FROM events e JOIN attachments a ON a.event_id = e.id ORDER BY e.rowid";
            conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
        };
        let indexes = |conn: &rusqlite::Connection| -> Vec<String> {
            conn.prepare("SELECT sql FROM sqlite_master WHERE type = 'index' AND sql IS NOT NULL ORDER BY name").unwrap()
                .query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
        };
        let before = (rows(&conn), indexes(&conn));
        assert_eq!(before.0.len(), 300);
        for _ in 0..2 {
            conn.execute_batch("PRAGMA foreign_keys = ON").unwrap();
            let tx = conn.transaction().unwrap();
            pack_tables(&tx).unwrap();
            tx.commit().unwrap();
            assert_eq!((rows(&conn), indexes(&conn)), before, "and packing twice changes nothing more");
            let loose: i64 = conn.query_row("SELECT COUNT(*) FROM events WHERE typeof(id) = 'text' OR typeof(wrapper_event_id) = 'text'", [], |r| r.get(0)).unwrap();
            assert_eq!(loose, 6, "only ids that are no hash stay text");
        }
    }

    #[test]
    fn every_packed_column_is_declared_text() {
        let conn = crate::db::schema::migrated_for_tests();
        for (table, cols) in PACKED {
            for col in *cols {
                let ty: String = conn.query_row("SELECT type FROM pragma_table_info(?1) WHERE name = ?2", [table, col], |r| r.get(0)).unwrap();
                assert_eq!(ty, "TEXT", "{table}.{col}");
            }
        }
    }
}

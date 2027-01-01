//! Mini App shared state on this device (CORD-XDC §8): each instance's updates with their local
//! serials, what is still unsent, and the card fields the chat shows. Bodies and card text are
//! sealed at rest like every other content column.

use rusqlite::{params, OptionalExtension};

use crate::xdc_state::Update;

fn enc(s: &str) -> Result<String, String> {
    crate::crypto::maybe_encrypt_text(s)
}
fn dec(s: &str) -> String {
    crate::crypto::maybe_decrypt_text(s)
}

/// What this device knows of an instance.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Instance {
    pub topic: String,
    pub chat_id: String,
    pub message_id: String,
    /// App Store id, or the package's file hash.
    pub app: String,
    /// The app message's absolute expiry, seconds.
    pub expires: Option<u64>,
    pub summary: Option<String>,
    pub summary_ms: Option<u64>,
    pub document: Option<String>,
    pub document_ms: Option<u64>,
}

/// One stored update, as it reaches the app.
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    pub serial: u64,
    pub author: String,
    pub update: Update,
}

/// An update to store: who signed it and which wrap carried it (none while unsent).
pub struct Incoming<'a> {
    pub update: &'a Update,
    pub author: &'a str,
    pub wrap: Option<(&'a str, u64)>,
}

/// Record an instance; an existing one keeps its card and takes the newer facts.
pub fn upsert_instance(topic: &str, chat_id: &str, message_id: &str, app: &str, expires: Option<u64>) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "INSERT INTO xdc_instances (topic, chat_id, message_id, app, expires) VALUES (?1, hide(?2), ?3, ?4, ?5)
         ON CONFLICT(topic) DO UPDATE SET chat_id = excluded.chat_id, message_id = excluded.message_id,
             app = excluded.app, expires = excluded.expires",
        params![topic, chat_id, message_id, app, expires.map(|e| e as i64)],
    )
    .map_err(|e| format!("xdc instance: {e}"))?;
    Ok(())
}

pub fn instance(topic: &str) -> Result<Option<Instance>, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row(
        "SELECT topic, show(chat_id), message_id, app, expires, summary, summary_ms, document, document_ms FROM xdc_instances WHERE topic = ?1",
        params![topic],
        |r| {
            Ok(Instance {
                topic: r.get(0)?,
                chat_id: r.get(1)?,
                message_id: r.get(2)?,
                app: r.get(3)?,
                expires: r.get::<_, Option<i64>>(4)?.map(|v| v as u64),
                summary: r.get::<_, Option<String>>(5)?.map(|s| dec(&s)),
                summary_ms: r.get::<_, Option<i64>>(6)?.map(|v| v as u64),
                document: r.get::<_, Option<String>>(7)?.map(|s| dec(&s)),
                document_ms: r.get::<_, Option<i64>>(8)?.map(|v| v as u64),
            })
        },
    )
    .optional()
    .map_err(|e| format!("xdc instance read: {e}"))
}

/// Store updates in the order given; each new `uid` takes the next local serial, a known one is
/// skipped (a sent update's relay echo fills in its wrap). Returns the newly stored ones.
pub fn store(topic: &str, incoming: &[Incoming]) -> Result<Vec<Stored>, String> {
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    let tx = conn.unchecked_transaction().map_err(|e| format!("xdc store tx: {e}"))?;
    let mut out = Vec::new();
    for i in incoming {
        let body = enc(&serde_json::to_string(i.update).map_err(|e| e.to_string())?)?;
        let (wrap, at) = match i.wrap {
            Some((w, a)) => (Some(w), Some(a as i64)),
            None => (None, None),
        };
        let added = tx
            .execute(
                "INSERT OR IGNORE INTO xdc_updates (topic, uid, author, ms, body, wrap_id, wrap_at, unsent)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![topic, i.update.uid, i.author, i.update.ms as i64, body, wrap, at, i.wrap.is_none() as i64],
            )
            .map_err(|e| format!("xdc store: {e}"))?;
        if added == 1 {
            out.push(Stored { serial: tx.last_insert_rowid() as u64, author: i.author.to_string(), update: i.update.clone() });
        } else if let Some((w, a)) = i.wrap {
            tx.execute(
                "UPDATE xdc_updates SET wrap_id = ?3, wrap_at = ?4, unsent = 0 WHERE topic = ?1 AND uid = ?2 AND wrap_id IS NULL",
                params![topic, i.update.uid, w, a as i64],
            )
            .map_err(|e| format!("xdc store echo: {e}"))?;
        }
    }
    tx.commit().map_err(|e| format!("xdc store commit: {e}"))?;
    Ok(out)
}

fn read_rows(sql: &str, args: impl rusqlite::Params) -> Result<Vec<Stored>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut st = conn.prepare(sql).map_err(|e| format!("xdc read: {e}"))?;
    let rows = st
        .query_map(args, |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(|e| format!("xdc read: {e}"))?;
    let mut out = Vec::new();
    for row in rows {
        let (serial, author, body) = row.map_err(|e| format!("xdc read row: {e}"))?;
        if let Ok(update) = serde_json::from_str::<Update>(&dec(&body)) {
            out.push(Stored { serial: serial as u64, author, update });
        }
    }
    Ok(out)
}

/// Every update above `serial`, oldest first: what `setUpdateListener(cb, serial)` replays.
pub fn updates_after(topic: &str, serial: u64) -> Result<Vec<Stored>, String> {
    read_rows("SELECT serial, show(author), body FROM xdc_updates WHERE topic = ?1 AND serial > ?2 ORDER BY serial", params![topic, serial as i64])
}

/// The highest serial stored for an instance, 0 for none.
pub fn max_serial(topic: &str) -> Result<u64, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row("SELECT COALESCE(MAX(serial), 0) FROM xdc_updates WHERE topic = ?1", params![topic], |r| r.get::<_, i64>(0))
        .map(|v| v as u64)
        .map_err(|e| format!("xdc max serial: {e}"))
}

/// Whether this device has fetched or written anything for the instance.
pub fn has_any(topic: &str) -> Result<bool, String> {
    Ok(max_serial(topic)? > 0)
}

/// Updates written here and not yet accepted by a relay, oldest first.
pub fn has_unsent(topic: &str) -> Result<bool, String> {
    let conn = crate::db::get_db_connection_guard_static()?;
    conn.query_row("SELECT EXISTS(SELECT 1 FROM xdc_updates WHERE topic = ?1 AND unsent = 1)", params![topic], |r| r.get(0))
        .map_err(|e| e.to_string())
}

pub fn unsent(topic: &str) -> Result<Vec<Stored>, String> {
    read_rows("SELECT serial, show(author), body FROM xdc_updates WHERE topic = ?1 AND unsent = 1 ORDER BY serial", params![topic])
}

/// Instances with anything unsent.
pub fn topics_with_unsent() -> Result<Vec<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut st = conn.prepare("SELECT DISTINCT topic FROM xdc_updates WHERE unsent = 1").map_err(|e| e.to_string())?;
    let rows = st.query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// A relay took these updates in wrap `wrap_id`.
pub fn mark_sent(topic: &str, uids: &[String], wrap_id: &str, wrap_at: u64) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    let tx = conn.unchecked_transaction().map_err(|e| format!("xdc sent tx: {e}"))?;
    for uid in uids {
        tx.execute(
            "UPDATE xdc_updates SET unsent = 0, wrap_id = ?3, wrap_at = ?4 WHERE topic = ?1 AND uid = ?2",
            params![topic, uid, wrap_id, wrap_at as i64],
        )
        .map_err(|e| format!("xdc sent: {e}"))?;
    }
    tx.commit().map_err(|e| format!("xdc sent commit: {e}"))
}

/// Every wrap this device holds for an instance, with its `created_at`: the set a negentropy
/// reconcile compares against, and where an incremental fetch resumes.
pub fn held_wraps(topic: &str) -> Result<Vec<(String, u64)>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut st = conn
        .prepare(
            "SELECT wrap_id, wrap_at FROM xdc_updates WHERE topic = ?1 AND wrap_id IS NOT NULL
             UNION SELECT wrap_id, wrap_at FROM xdc_seen WHERE topic = ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = st.query_map(params![topic], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// Wraps read for an instance that carried nothing to store (a refused author, a chain, a
/// pack already unpacked): a reconcile shouldn't name them again.
pub fn note_seen(topic: &str, wraps: &[(String, u64)]) -> Result<(), String> {
    if wraps.is_empty() {
        return Ok(());
    }
    let conn = super::get_write_connection_guard_static()?;
    let tx = conn.unchecked_transaction().map_err(|e| format!("xdc seen tx: {e}"))?;
    for (id, at) in wraps {
        tx.execute("INSERT OR IGNORE INTO xdc_seen (topic, wrap_id, wrap_at) VALUES (?1, ?2, ?3)", params![topic, id, *at as i64])
            .map_err(|e| format!("xdc seen: {e}"))?;
    }
    tx.commit().map_err(|e| format!("xdc seen commit: {e}"))
}

/// Apply a summary or document set at `ms` on the app message `message_id` in `chat_id`, newest
/// winning as in Delta Chat. Returns whether the card changed.
pub fn set_card(topic: &str, chat_id: &str, message_id: &str, summary: Option<&str>, document: Option<&str>, ms: u64) -> Result<bool, String> {
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "INSERT OR IGNORE INTO xdc_instances (topic, chat_id, message_id, app) VALUES (?1, hide(?2), ?3, '')",
        params![topic, chat_id, message_id],
    )
    .map_err(|e| format!("xdc instance: {e}"))?;
    let mut changed = false;
    if let Some(s) = summary {
        changed |= conn
            .execute(
                "UPDATE xdc_instances SET summary = ?2, summary_ms = ?3 WHERE topic = ?1 AND COALESCE(summary_ms, 0) <= ?3",
                params![topic, enc(s)?, ms as i64],
            )
            .map_err(|e| format!("xdc summary: {e}"))?
            > 0;
    }
    if let Some(d) = document {
        changed |= conn
            .execute(
                "UPDATE xdc_instances SET document = ?2, document_ms = ?3 WHERE topic = ?1 AND COALESCE(document_ms, 0) <= ?3",
                params![topic, enc(d)?, ms as i64],
            )
            .map_err(|e| format!("xdc document: {e}"))?
            > 0;
    }
    Ok(changed)
}

/// Every instance this device knows in a chat.
pub fn topics_in_chat(chat_id: &str) -> Result<Vec<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut st = conn.prepare("SELECT topic FROM xdc_instances WHERE chat_id = hide(?1)").map_err(|e| e.to_string())?;
    let rows = st.query_map(params![chat_id], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// The instances an app message names (one, unless it was re-keyed).
pub fn topics_of_message(message_id: &str) -> Result<Vec<String>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut st = conn.prepare("SELECT topic FROM xdc_instances WHERE message_id = ?1").map_err(|e| e.to_string())?;
    let rows = st.query_map(params![message_id], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// Forget an instance and everything it held.
pub fn purge(topic: &str) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute("DELETE FROM xdc_updates WHERE topic = ?1", params![topic]).map_err(|e| format!("xdc purge: {e}"))?;
    conn.execute("DELETE FROM xdc_instances WHERE topic = ?1", params![topic]).map_err(|e| format!("xdc purge: {e}"))?;
    conn.execute("DELETE FROM xdc_seen WHERE topic = ?1", params![topic]).map_err(|e| format!("xdc purge: {e}"))?;
    conn.execute("DELETE FROM xdc_controls WHERE topic = ?1", params![topic]).map_err(|e| format!("xdc purge: {e}"))?;
    conn.execute("DELETE FROM xdc_guest WHERE topic = ?1", params![topic]).map_err(|e| format!("xdc purge: {e}"))?;
    Ok(())
}

/// Purge every instance whose app message has expired; returns their topics.
pub fn purge_expired(now_secs: u64) -> Result<Vec<String>, String> {
    let gone: Vec<String> = {
        let conn = super::get_db_connection_guard_static()?;
        let mut st = conn
            .prepare("SELECT topic FROM xdc_instances WHERE expires IS NOT NULL AND expires <= ?1")
            .map_err(|e| e.to_string())?;
        let rows = st.query_map(params![now_secs as i64], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
    };
    for t in &gone {
        purge(t)?;
    }
    Ok(gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(uid: &str, ms: u64) -> Update {
        Update { uid: uid.into(), ms, payload: serde_json::json!(ms), info: None, href: None, document: None, summary: None, notify: None }
    }

    fn init() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        crate::db::community::init_test_db()
    }

    #[test]
    fn serials_only_grow_and_a_known_uid_is_stored_once() {
        let (_t, _g) = init();
        upsert_instance("t", "chat", "msg", "app", None).unwrap();
        let first = store("t", &[Incoming { update: &u("a", 5), author: "x", wrap: Some(("w1", 1)) }, Incoming { update: &u("b", 1), author: "y", wrap: Some(("w2", 1)) }]).unwrap();
        assert_eq!(first.len(), 2);
        assert!(first[0].serial < first[1].serial, "arrival order, not time order");
        let again = store("t", &[Incoming { update: &u("a", 5), author: "x", wrap: Some(("w1", 1)) }]).unwrap();
        assert!(again.is_empty());
        let late = store("t", &[Incoming { update: &u("c", 0), author: "z", wrap: Some(("w3", 1)) }]).unwrap();
        assert!(late[0].serial > first[1].serial, "a late update for an earlier time still gets a higher serial");
        assert_eq!(max_serial("t").unwrap(), late[0].serial);
        let after = updates_after("t", first[0].serial).unwrap();
        assert_eq!(after.iter().map(|s| s.update.uid.as_str()).collect::<Vec<_>>(), ["b", "c"]);
    }

    #[test]
    fn serials_are_never_reused_after_a_purge() {
        let (_t, _g) = init();
        upsert_instance("t", "chat", "msg", "app", Some(10)).unwrap();
        let a = store("t", &[Incoming { update: &u("a", 1), author: "x", wrap: None }]).unwrap();
        assert_eq!(purge_expired(10).unwrap(), vec!["t".to_string()]);
        assert!(instance("t").unwrap().is_none());
        assert_eq!(max_serial("t").unwrap(), 0);
        upsert_instance("t2", "chat", "msg2", "app", None).unwrap();
        let b = store("t2", &[Incoming { update: &u("b", 1), author: "x", wrap: None }]).unwrap();
        assert!(b[0].serial > a[0].serial);
    }

    #[test]
    fn unsent_updates_wait_until_a_relay_takes_them() {
        let (_t, _g) = init();
        upsert_instance("t", "chat", "msg", "app", None).unwrap();
        store("t", &[Incoming { update: &u("a", 1), author: "me", wrap: None }]).unwrap();
        assert_eq!(unsent("t").unwrap().len(), 1);
        assert_eq!(topics_with_unsent().unwrap(), vec!["t".to_string()]);
        mark_sent("t", &["a".into()], "w", 7).unwrap();
        assert!(unsent("t").unwrap().is_empty());
        assert_eq!(held_wraps("t").unwrap(), vec![("w".to_string(), 7)]);
    }

    #[test]
    fn a_relay_echo_of_an_own_update_fills_in_its_wrap() {
        let (_t, _g) = init();
        upsert_instance("t", "chat", "msg", "app", None).unwrap();
        store("t", &[Incoming { update: &u("a", 1), author: "me", wrap: None }]).unwrap();
        assert!(store("t", &[Incoming { update: &u("a", 1), author: "me", wrap: Some(("w", 3)) }]).unwrap().is_empty());
        assert!(unsent("t").unwrap().is_empty());
        assert_eq!(held_wraps("t").unwrap(), vec![("w".to_string(), 3)]);
    }

    #[test]
    fn the_card_keeps_the_newest_summary_and_document() {
        let (_t, _g) = init();
        upsert_instance("t", "chat", "msg", "app", None).unwrap();
        assert!(set_card("t", "chat", "msg", Some("10 votes"), None, 5).unwrap());
        assert!(!set_card("t", "chat", "msg", Some("2 votes"), None, 4).unwrap(), "older loses");
        assert!(set_card("t", "chat", "msg", None, Some("Lunch poll"), 4).unwrap());
        let i = instance("t").unwrap().unwrap();
        assert_eq!(i.summary.as_deref(), Some("10 votes"));
        assert_eq!(i.document.as_deref(), Some("Lunch poll"));
    }

    #[test]
    fn bodies_and_card_text_are_sealed_on_disk() {
        struct Vault;
        impl Drop for Vault {
            fn drop(&mut self) {
                crate::state::ENCRYPTION_KEY.clear(&[]);
                crate::state::set_encryption_enabled(false);
            }
        }
        let (_t, _g) = init();
        let _vault = Vault;
        crate::state::ENCRYPTION_KEY.set([0x31; 32], &[]);
        crate::state::set_encryption_enabled(true);
        upsert_instance("t", "chat", "msg", "app", None).unwrap();
        let mut up = u("a", 1);
        up.payload = serde_json::json!("secret move");
        store("t", &[Incoming { update: &up, author: "x", wrap: None }]).unwrap();
        set_card("t", "chat", "msg", Some("Highscore 9"), Some("Campaign"), 1).unwrap();
        let raw: (String, String, String) = crate::db::get_db_connection_guard_static()
            .unwrap()
            .query_row("SELECT u.body, i.summary, i.document FROM xdc_updates u, xdc_instances i", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap();
        for plain in ["secret move", "Highscore", "Campaign"] {
            assert!(!raw.0.contains(plain) && !raw.1.contains(plain) && !raw.2.contains(plain), "{plain} is sealed on disk");
        }
        assert_eq!(updates_after("t", 0).unwrap()[0].update.payload, serde_json::json!("secret move"));
        assert_eq!(instance("t").unwrap().unwrap().summary.as_deref(), Some("Highscore 9"));
    }
}

/// A control entry as stored: who wrote it, on which plane, when.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredControl {
    pub author: String,
    pub plane: String,
    pub at_ms: u64,
    pub control: crate::xdc_state::invite::Control,
}

/// Keep control entries read from an instance's log; a known wrap is skipped.
pub fn store_controls(topic: &str, controls: &[(String, StoredControl)]) -> Result<(), String> {
    if controls.is_empty() {
        return Ok(());
    }
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    let tx = conn.unchecked_transaction().map_err(|e| format!("xdc controls tx: {e}"))?;
    for (wrap, c) in controls {
        let body = enc(&serde_json::to_string(&c.control).map_err(|e| e.to_string())?)?;
        tx.execute(
            "INSERT OR IGNORE INTO xdc_controls (topic, wrap_id, t, author, plane, at_ms, body) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![topic, wrap, c.control.name(), c.author, c.plane, c.at_ms as i64, body],
        )
        .map_err(|e| format!("xdc control: {e}"))?;
    }
    tx.commit().map_err(|e| format!("xdc controls commit: {e}"))
}

/// An instance's stored control entries of type `t`, oldest first.
pub fn controls(topic: &str, t: &str) -> Result<Vec<StoredControl>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let mut st = conn
        .prepare("SELECT show(author), plane, at_ms, body FROM xdc_controls WHERE topic = ?1 AND t = ?2 ORDER BY at_ms")
        .map_err(|e| format!("xdc controls: {e}"))?;
    let rows = st
        .query_map(params![topic, t], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?)))
        .map_err(|e| format!("xdc controls: {e}"))?;
    let mut out = Vec::new();
    for row in rows {
        let (author, plane, at, body) = row.map_err(|e| e.to_string())?;
        if let Ok(control) = serde_json::from_str(&dec(&body)) {
            out.push(StoredControl { author, plane, at_ms: at as u64, control });
        }
    }
    Ok(out)
}

/// The newest moment, at or before `before_ms`, anyone played the instance or invited to it.
pub fn latest_activity_ms(topic: &str, before_ms: u64) -> Result<Option<u64>, String> {
    let conn = super::get_db_connection_guard_static()?;
    conn.query_row(
        "SELECT MAX(m) FROM (
             SELECT MAX(ms) AS m FROM xdc_updates WHERE topic = ?1 AND ms <= ?2
             UNION ALL SELECT MAX(at_ms) FROM xdc_controls WHERE topic = ?1 AND t = 'open' AND at_ms <= ?2)",
        params![topic, before_ms as i64],
        |r| r.get::<_, Option<i64>>(0),
    )
    .map(|v| v.map(|v| v as u64))
    .map_err(|e| format!("xdc activity: {e}"))
}

/// A game this account joined from an invite.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest {
    pub invite: crate::xdc_state::invite::Invite,
    /// The chat and message the invite arrived as.
    pub chat_id: String,
    pub message_id: String,
    pub joined_at: u64,
}

/// Record (or refresh) a joined invite. Its plane secrets are sealed at rest.
pub fn save_guest(g: &Guest) -> Result<(), String> {
    let _seal = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;
    let invite = enc(&serde_json::to_string(&g.invite).map_err(|e| e.to_string())?)?;
    conn.execute(
        "INSERT INTO xdc_guest (topic, invite, chat_id, message_id, joined_at) VALUES (?1, ?2, hide(?3), ?4, ?5)
         ON CONFLICT(topic) DO UPDATE SET invite = excluded.invite, chat_id = excluded.chat_id, message_id = excluded.message_id",
        params![g.invite.topic, invite, g.chat_id, g.message_id, g.joined_at as i64],
    )
    .map_err(|e| format!("xdc guest: {e}"))?;
    Ok(())
}

pub fn guest(topic: &str) -> Result<Option<Guest>, String> {
    let conn = super::get_db_connection_guard_static()?;
    let row = conn
        .query_row("SELECT invite, show(chat_id), message_id, joined_at FROM xdc_guest WHERE topic = ?1", params![topic], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?))
        })
        .optional()
        .map_err(|e| format!("xdc guest read: {e}"))?;
    Ok(row.and_then(|(invite, chat_id, message_id, at)| {
        let invite = serde_json::from_str(&dec(&invite)).ok()?;
        Some(Guest { invite, chat_id, message_id, joined_at: at as u64 })
    }))
}

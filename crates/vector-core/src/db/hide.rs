//! Identities sealed at rest. With a PIN set, an npub or public key is stored as a token that is
//! the same every time for the same account key, so lookups, joins, UNIQUE and indexes still work.
//! SQL binds with `hide(?)` and reads back with `show(col)`; without a PIN both pass text through.

use hmac::{Hmac, Mac};
use rusqlite::functions::FunctionFlags;
use rusqlite::types::{Value, ValueRef};
use sha2::Sha256;
use std::sync::atomic::{AtomicBool, Ordering};
use zeroize::Zeroizing;

use crate::simd::base64::URL_SAFE_NO_PAD;

/// Opens no bech32, hex or JSON, so a token is never mistaken for what it stands for.
const MARK: char = '~';
const TAG: usize = 16;

fn derive(key: &[u8; 32], label: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("any key length");
    mac.update(label);
    Zeroizing::new(mac.finalize().into_bytes().into())
}

fn tag_of(key: &[u8; 32], plain: &[u8]) -> [u8; TAG] {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(&*derive(key, b"vector/identity/tag")).expect("any key length");
    mac.update(plain);
    let mut tag = [0u8; TAG];
    tag.copy_from_slice(&mac.finalize().into_bytes()[..TAG]);
    tag
}

/// The tag doubles as the nonce, so a nonce repeats only for the same text.
fn stream(key: &[u8; 32], tag: &[u8; TAG], buf: &mut [u8]) {
    use chacha20::cipher::{KeyIvInit, StreamCipher};
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&tag[..12]);
    let sub = derive(key, b"vector/identity/stream");
    chacha20::ChaCha20::new((&*sub).into(), (&nonce).into()).apply_keystream(buf);
}

pub fn is_hidden(text: &str) -> bool {
    text.starts_with(MARK)
}

/// `plain` as it is stored under `key`. Text already hidden, and empty text, stay as they are.
pub fn hide_with(key: &[u8; 32], plain: &str) -> String {
    if plain.is_empty() || is_hidden(plain) {
        return plain.to_string();
    }
    let tag = tag_of(key, plain.as_bytes());
    let mut out = Vec::with_capacity(TAG + plain.len());
    out.extend_from_slice(&tag);
    out.extend_from_slice(plain.as_bytes());
    stream(key, &tag, &mut out[TAG..]);
    let mut token = String::from(MARK);
    URL_SAFE_NO_PAD.encode_append(out, &mut token);
    token
}

/// What a token stands for, `None` when `key` did not make it.
pub fn show_with(key: &[u8; 32], token: &str) -> Option<String> {
    let mut raw = URL_SAFE_NO_PAD.decode_to_vec(token.strip_prefix(MARK)?).ok()?;
    if raw.len() < TAG {
        return None;
    }
    let mut tag = [0u8; TAG];
    tag.copy_from_slice(&raw[..TAG]);
    stream(key, &tag, &mut raw[TAG..]);
    let plain = raw.split_off(TAG);
    (tag_of(key, &plain) == tag).then(|| String::from_utf8(plain).ok()).flatten()
}

/// Whether `text` names anyone: only such text is hidden, so channel ids and the rest stay as
/// they are and still join.
fn names_someone(text: &str) -> bool {
    text.contains("npub1")
}

/// The settings row that says a store's identities are hidden, written and removed in the same
/// transaction that moves them: until then lookups keep naming them in the clear, and find them.
pub(crate) const SEALED_MARK: &str = "identities_sealed";

#[derive(Default)]
struct Sealed(AtomicBool);

/// Read `session`'s mark again: after opening its store, and after any commit that moved it.
pub(crate) fn reload(session: &std::sync::Arc<crate::db::Session>, conn: &rusqlite::Connection) {
    let on = conn.query_row("SELECT 1 FROM settings WHERE key = ?1", [SEALED_MARK], |_| Ok(())).is_ok();
    session.scoped::<Sealed, Sealed>().0.store(on, Ordering::Release);
}

fn sealed() -> bool {
    crate::db::current_session().scoped::<Sealed, Sealed>().0.load(Ordering::Acquire)
}

/// Sealed and not yet unlocked: what is read now names nobody, so no cache may keep it.
pub(crate) fn locked() -> bool {
    forced().is_none() && sealed() && !crate::state::ENCRYPTION_KEY.has_key()
}

/// The key a sealed store names people with. A locked store, and work left over from another
/// account, have none: refused, so nothing is written or looked up in the clear.
fn live_key<R>(f: impl FnOnce(&[u8; 32]) -> R) -> rusqlite::Result<R> {
    crate::db::writes_to_live_account()
        .then(|| crate::state::ENCRYPTION_KEY.with_key(f))
        .flatten()
        .ok_or_else(|| rusqlite::Error::UserFunctionError("locked: identities are sealed".into()))
}

/// [`hide`](install) for an identity kept inside a value Rust builds itself.
pub(crate) fn hide_text(text: &str) -> Result<String, String> {
    if !names_someone(text) || is_own(text) {
        return Ok(text.to_string());
    }
    match forced() {
        Some(key) => Ok(hide_with(&key, text)),
        None if sealed() => live_key(|k| hide_with(k, text)).map_err(|e| e.to_string()),
        None => Ok(text.to_string()),
    }
}

/// First byte of a hidden blob. The tag, checked on opening, is what really tells one apart.
const BLOB_MARK: u8 = b'~';

fn hide_bytes(key: &[u8; 32], plain: &[u8]) -> Vec<u8> {
    let tag = tag_of(key, plain);
    let mut out = Vec::with_capacity(1 + TAG + plain.len());
    out.push(BLOB_MARK);
    out.extend_from_slice(&tag);
    out.extend_from_slice(plain);
    stream(key, &tag, &mut out[1 + TAG..]);
    out
}

fn show_bytes(key: &[u8; 32], hidden: &[u8]) -> Option<Vec<u8>> {
    let (tag, sealed) = hidden.strip_prefix(&[BLOB_MARK])?.split_at_checked(TAG)?;
    let tag: [u8; TAG] = tag.try_into().ok()?;
    let mut plain = sealed.to_vec();
    stream(key, &tag, &mut plain);
    (tag_of(key, &plain) == tag).then_some(plain)
}

/// `text` hidden whole whatever it says: for lines that name people by nickname.
fn hide_any(text: &str) -> rusqlite::Result<Option<String>> {
    if text.is_empty() || is_own(text) {
        return Ok(None);
    }
    match forced() {
        Some(key) => Ok(Some(hide_with(&key, text))),
        None if sealed() => live_key(|k| Some(hide_with(k, text))),
        None => Ok(None),
    }
}

/// What a stored identity stands for; the token itself where this process can't open it.
pub(crate) fn show_text(stored: &str) -> String {
    if !is_hidden(stored) {
        return stored.to_string();
    }
    let opened = match forced() {
        Some(key) => show_with(&key, stored),
        None => crate::state::ENCRYPTION_KEY.with_key(|k| show_with(k, stored)).flatten(),
    };
    opened.unwrap_or_else(|| stored.to_string())
}

/// `npub1` and the rest of a bech32 public key.
const NPUB_LEN: usize = 63;

/// `text` with `f` over each run `find` picks out, the rest untouched.
fn each_run<E>(text: &str, find: impl Fn(&str) -> Option<(usize, usize)>, mut f: impl FnMut(&str) -> Result<String, E>) -> Result<String, E> {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some((at, len)) = find(rest) {
        out.push_str(&rest[..at]);
        out.push_str(&f(&rest[at..at + len])?);
        rest = &rest[at + len..];
    }
    out.push_str(rest);
    Ok(out)
}

fn npub_in(text: &str) -> Option<(usize, usize)> {
    let at = text.find("npub1")?;
    let run = text[at..].bytes().take(NPUB_LEN).take_while(u8::is_ascii_alphanumeric).count();
    Some((at, run))
}

fn token_in(text: &str) -> Option<(usize, usize)> {
    let at = text.find(MARK)?;
    let run = text[at + MARK.len_utf8()..].bytes().take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')).count();
    Some((at, MARK.len_utf8() + run))
}

/// A settings key as it is stored: each npub in it hidden on its own, so what comes before it
/// still prefixes the row.
pub(crate) fn hide_key(key: &str) -> Result<std::borrow::Cow<'_, str>, String> {
    if !names_someone(key) {
        return Ok(key.into());
    }
    each_run(key, npub_in, hide_text).map(Into::into)
}

/// A stored settings key, or part of one, with its npubs back.
pub(crate) fn show_key(key: &str) -> String {
    if !key.contains(MARK) {
        return key.to_string();
    }
    each_run::<std::convert::Infallible>(key, token_in, |t| Ok(show_text(t))).unwrap_or_else(|never| match never {})
}

/// Tags whose value is a person's key in hex.
const HEX_PERSON_TAGS: [&str; 2] = ["p", "P"];

/// A tags JSON with everyone it names put through `f`: npubs where they stand, and the hex keys
/// of the tags that carry one. `None` when it names nobody.
fn tags_naming<E>(json: &str, mut f: impl FnMut(&str) -> Result<String, E>) -> Result<Option<String>, E> {
    if !names_someone(json) && !HEX_PERSON_TAGS.iter().any(|t| json.contains(&format!("[\"{t}\","))) {
        return Ok(None);
    }
    let Ok(mut tags) = serde_json::from_str::<Vec<Vec<String>>>(json) else { return Ok(None) };
    let mut moved = false;
    for tag in &mut tags {
        let person = tag.first().is_some_and(|n| HEX_PERSON_TAGS.contains(&n.as_str()));
        for (at, value) in tag.iter_mut().enumerate().skip(1) {
            let next = if person && at == 1 && value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()) {
                f(value)?
            } else if names_someone(value) {
                each_run(value, npub_in, &mut f)?
            } else {
                continue;
            };
            moved |= next != *value;
            *value = next;
        }
    }
    Ok(moved.then(|| serde_json::to_string(&tags).unwrap_or_else(|_| json.to_string())))
}

/// Settings holding a JSON object keyed by identity.
const KEYED_SETTINGS: &[&str] = &["push_issued"];

/// Move every identity a store holds from `dec`'s tokens to `enc`'s (`None`: clear text), and
/// leave the mark saying which it now is. Runs inside the caller's key-change transaction.
pub(crate) fn sweep(tx: &rusqlite::Transaction, enc: Option<&[u8; 32]>, dec: Option<&[u8; 32]>) -> Result<(), String> {
    let fail = |e: rusqlite::Error| format!("identity sweep: {e}");
    let has = |name: &str| tx.query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1", [name], |_| Ok(())).is_ok();
    let (enc, dec) = (enc.map(|k| Zeroizing::new(*k)), dec.map(|k| Zeroizing::new(*k)));
    let sealing = enc.is_some();
    let (enc_tags, dec_tags, enc_line, dec_line) = (enc.clone(), dec.clone(), enc.clone(), dec.clone());
    let enc_line_blob = (enc.clone(), dec.clone());
    let own = crate::db::current_account_dir().ok().and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()));
    tx.create_scalar_function("move_identity", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let raw = ctx.get_raw(0);
        let Some(text) = text_of(raw) else { return owned(raw) };
        let plain = if is_hidden(text) {
            let opened = dec.as_deref().and_then(|k| show_with(k, text));
            // Already under the new key, or no key of ours made it: left as it is.
            let Some(opened) = opened else { return owned(raw) };
            opened
        } else {
            text.to_string()
        };
        Ok(Value::Text(match enc.as_deref() {
            Some(k) if names_someone(&plain) && own.as_deref() != Some(plain.as_str()) => hide_with(k, &plain),
            _ => plain,
        }))
    })
    .map_err(fail)?;

    tx.create_scalar_function("move_tags", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let raw = ctx.get_raw(0);
        let Some(text) = text_of(raw) else { return owned(raw) };
        let open = |t: &str| Ok::<_, std::convert::Infallible>(dec_tags.as_deref().and_then(|k| show_with(k, t)).unwrap_or_else(|| t.to_string()));
        // Under the new key already, a token stays a token: opening with the old key fails.
        let clear = each_run(text, token_in, open).unwrap_or_else(|never| match never {});
        let next = enc_tags.as_deref().and_then(|k| tags_naming::<std::convert::Infallible>(&clear, |v| Ok(hide_with(k, v))).unwrap_or_else(|never| match never {}));
        Ok(Value::Text(next.unwrap_or(clear)))
    })
    .map_err(fail)?;
    tx.create_scalar_function("move_line", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let raw = ctx.get_raw(0);
        let Some(text) = text_of(raw) else { return owned(raw) };
        let clear = match dec_line.as_deref().and_then(|k| show_with(k, text)) {
            Some(opened) => opened,
            None if is_hidden(text) => return owned(raw),
            None => text.to_string(),
        };
        Ok(Value::Text(enc_line.as_deref().map_or_else(|| clear.clone(), |k| hide_with(k, &clear))))
    })
    .map_err(fail)?;

    let (enc_blob, dec_blob) = enc_line_blob;
    tx.create_scalar_function("move_blob", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let ValueRef::Blob(held) = ctx.get_raw(0) else { return owned(ctx.get_raw(0)) };
        let clear = dec_blob.as_deref().and_then(|k| show_bytes(k, held)).unwrap_or_else(|| held.to_vec());
        Ok(Value::Blob(match enc_blob.as_deref() {
            Some(k) if show_bytes(k, &clear).is_none() => hide_bytes(k, &clear),
            _ => clear,
        }))
    })
    .map_err(fail)?;

    // The member activity table is a copy the message triggers keep: emptied, it refills when
    // next read, and the triggers stand aside while every row's author is rewritten.
    let triggers: Vec<(String, String)> = tx
        .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'events' AND sql IS NOT NULL")
        .and_then(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
        .map_err(fail)?;
    for (name, _) in &triggers {
        tx.execute_batch(&format!("DROP TRIGGER {name}")).map_err(fail)?;
    }
    if has("community_member_activity") {
        tx.execute("DELETE FROM community_member_activity", []).map_err(fail)?;
    }
    for (table, cols) in IDENTITIES {
        for col in *cols {
            // A database that never gained the column holds nothing to move.
            if tx.query_row("SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2", [table, col], |_| Ok(())).is_err() {
                continue;
            }
            tx.execute(&format!("UPDATE {table} SET {col} = move_identity({col}) WHERE {col} IS NOT move_identity({col})"), [])
                .map_err(|e| format!("identity sweep of {table}.{col}: {e}"))?;
        }
    }
    if has("events") && tx.query_row("SELECT 1 FROM pragma_table_info('events') WHERE name = 'tags'", [], |_| Ok(())).is_ok() {
        tx.execute("UPDATE events SET tags = move_tags(tags) WHERE tags IS NOT move_tags(tags)", [])
            .map_err(|e| format!("identity sweep of events.tags: {e}"))?;
        // A system line's text carries the name it was written with.
        tx.execute(
            "UPDATE events SET content = pack(move_line(unpack(content))) WHERE instr(tags, '\"system-event\"') > 0 AND unpack(content) IS NOT move_line(unpack(content))",
            [],
        )
        .map_err(|e| format!("identity sweep of system lines: {e}"))?;
    }
    for (table, col, f, packed) in WHOLE {
        if tx.query_row("SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2", [table, col], |_| Ok(())).is_err() {
            continue;
        }
        let (held, next) = if *packed { (format!("unpack({col})"), format!("pack({f}(unpack({col})))")) } else { (col.to_string(), format!("{f}({col})")) };
        tx.execute(&format!("UPDATE {table} SET {col} = {next} WHERE {held} IS NOT {f}({held})"), [])
            .map_err(|e| format!("identity sweep of {table}.{col}: {e}"))?;
    }
    if has("settings") {
        for name in KEYED_SETTINGS {
            let Ok(held) = tx.query_row("SELECT value FROM settings WHERE key = ?1", [name], |r| r.get::<_, String>(0)) else { continue };
            let Ok(map) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&held) else { continue };
            let mut moved = serde_json::Map::new();
            for (id, value) in map {
                let id: String = tx.query_row("SELECT move_identity(?1)", [&id], |r| r.get(0)).map_err(fail)?;
                moved.insert(id, value);
            }
            let moved = serde_json::Value::Object(moved).to_string();
            tx.execute("UPDATE settings SET value = ?1 WHERE key = ?2", [moved.as_str(), name]).map_err(fail)?;
        }
    }
    if has("settings") {
        let keys: Vec<String> = tx
            .prepare("SELECT key FROM settings WHERE instr(key, 'npub1') OR instr(key, '~')")
            .and_then(|mut s| s.query_map([], |r| r.get(0))?.collect())
            .map_err(fail)?;
        for key in keys {
            let mut moved = |run: &str| tx.query_row("SELECT move_identity(?1)", [run], |r| r.get::<_, String>(0));
            let clear_or_hidden = if sealing && key.contains("npub1") && !key.contains(MARK) {
                each_run(&key, npub_in, &mut moved)
            } else {
                each_run(&key, token_in, &mut moved)
            }
            .map_err(fail)?;
            if clear_or_hidden != key {
                tx.execute("UPDATE OR REPLACE settings SET key = ?1 WHERE key = ?2", [&clear_or_hidden, &key]).map_err(fail)?;
            }
        }
    }
    for (_, sql) in &triggers {
        tx.execute_batch(sql).map_err(fail)?;
    }
    if has("settings") {
        if sealing {
            tx.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, '1')", [SEALED_MARK]).map_err(fail)?;
        } else {
            tx.execute("DELETE FROM settings WHERE key = ?1", [SEALED_MARK]).map_err(fail)?;
        }
    }
    for name in ["move_identity", "move_tags", "move_line", "move_blob"] {
        tx.remove_function(name, 1).map_err(fail)?;
    }
    Ok(())
}

/// Columns hidden whole: keys in hex or bytes, which no `npub1` marks, and blobs of them.
/// `(table, column, sweep function, stored packed)`.
const WHOLE: &[(&str, &str, &str, bool)] = &[
    ("nip17_wrap_keys", "recipient_pubkey", "move_line", true),
    ("nip17_wrap_keys", "wrap_json", "move_line", false),
    ("wrap_outbox", "wrap_json", "move_line", false),
    ("inbox_relays", "pubkey", "move_line", false),
    ("bot_manifests", "pubkey", "move_line", false),
    ("pending_deletions", "requester", "move_line", false),
    ("community_held_wraps", "author", "move_line", false),
    ("xdc_updates", "author", "move_line", false),
    ("xdc_controls", "author", "move_line", false),
    ("community_edition_heads", "author", "move_blob", false),
    ("community_observed", "data", "move_blob", false),
];

/// Every column holding an identity as its whole value, or JSON naming some.
const IDENTITIES: &[(&str, &[&str])] = &[
    ("profiles", &["npub"]),
    ("chats", &["chat_identifier", "participants", "metadata", "wallpaper_uploader"]),
    ("events", &["npub"]),
    ("thread_states", &["npub"]),
    ("dm_held_wallpapers", &["chat_id"]),
    ("notify_prefs", &["scope_id"]),
    ("xdc_instances", &["chat_id"]),
    ("xdc_guest", &["chat_id"]),
];

/// `VECTOR_SEAL_IDENTITIES=1` seals every identity in the test suite, so a statement that
/// forgot `hide` or `show` fails a test rather than losing a chat.
#[cfg(test)]
fn forced() -> Option<[u8; 32]> {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("VECTOR_SEAL_IDENTITIES").is_some());
    ON.then_some([0x5e; 32])
}

#[cfg(not(test))]
fn forced() -> Option<[u8; 32]> {
    None
}

/// The active account's own npub stays clear: it names the account folder, and the switcher
/// reads its row while locked.
fn is_own(text: &str) -> bool {
    crate::db::current_account_dir().is_ok_and(|d| d.file_name().is_some_and(|n| n == text))
}

/// Teach `conn` `hide` and `show`. Both follow the store's key as `crypto::gate` gives it, so a
/// locked store refuses to name anyone in a write or a lookup, and reads an identity as empty.
pub(crate) fn install(conn: &rusqlite::Connection) -> rusqlite::Result<()> {
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC | FunctionFlags::SQLITE_INNOCUOUS;
    conn.create_scalar_function("hide", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        match text_of(raw) {
            Some(text) if names_someone(text) && !is_own(text) => match forced() {
                Some(key) => Ok(Value::Text(hide_with(&key, text))),
                None if sealed() => Ok(Value::Text(live_key(|k| hide_with(k, text))?)),
                None => owned(raw),
            },
            _ => owned(raw),
        }
    })?;
    conn.create_scalar_function("hide_tags", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        let Some(text) = text_of(raw) else { return owned(raw) };
        let moved = match forced() {
            Some(key) => tags_naming(text, |v| Ok::<_, rusqlite::Error>(hide_with(&key, v)))?,
            None if sealed() => tags_naming(text, |v| if is_own(v) { Ok(v.to_string()) } else { live_key(|k| hide_with(k, v)) })?,
            None => None,
        };
        moved.map_or_else(|| owned(raw), |t| Ok(Value::Text(t)))
    })?;
    conn.create_scalar_function("show_tags", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        match text_of(raw) {
            Some(text) if text.contains(MARK) => Ok(Value::Text(show_key(text))),
            _ => owned(raw),
        }
    })?;
    conn.create_scalar_function("hide_all", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        let moved = match text_of(raw) {
            Some(text) => hide_any(text)?,
            None => None,
        };
        moved.map_or_else(|| owned(raw), |t| Ok(Value::Text(t)))
    })?;
    conn.create_scalar_function("hide_blob", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        let ValueRef::Blob(plain) = raw else { return owned(raw) };
        Ok(match forced() {
            Some(key) => Value::Blob(hide_bytes(&key, plain)),
            None if sealed() => Value::Blob(live_key(|k| hide_bytes(k, plain))?),
            None => return owned(raw),
        })
    })?;
    conn.create_scalar_function("show_blob", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        let ValueRef::Blob(held) = raw else { return owned(raw) };
        let opened = match forced() {
            Some(key) => show_bytes(&key, held),
            None => crate::state::ENCRYPTION_KEY.with_key(|k| show_bytes(k, held)).flatten(),
        };
        opened.map_or_else(|| owned(raw), |p| Ok(Value::Blob(p)))
    })?;
    conn.create_scalar_function("show", 1, flags, |ctx| {
        let raw = ctx.get_raw(0);
        match text_of(raw) {
            Some(text) if is_hidden(text) => {
                let plain = match forced() {
                    Some(key) => show_with(&key, text),
                    None => crate::state::ENCRYPTION_KEY.with_key(|k| show_with(k, text)).flatten(),
                };
                Ok(Value::Text(plain.unwrap_or_default()))
            }
            _ => owned(raw),
        }
    })
}

fn text_of(raw: ValueRef<'_>) -> Option<&str> {
    match raw {
        ValueRef::Text(t) => std::str::from_utf8(t).ok(),
        _ => None,
    }
}

fn owned(raw: ValueRef<'_>) -> rusqlite::Result<Value> {
    Value::try_from(raw).map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const K: [u8; 32] = [3; 32];

    #[test]
    fn a_token_is_stable_opens_only_under_its_key_and_shows_nothing_of_the_text() {
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";
        let token = hide_with(&K, npub);
        assert_eq!(hide_with(&K, npub), token);
        assert_eq!(hide_with(&K, &token), token, "hiding twice changes nothing");
        assert!(!token.contains("npub") && !token.contains(&npub[5..15]));
        assert_eq!(show_with(&K, &token).as_deref(), Some(npub));
        assert_eq!(show_with(&[4; 32], &token), None);
        assert_ne!(hide_with(&[4; 32], npub), token);
        assert_ne!(hide_with(&K, "npub1other"), token);
        assert_eq!(hide_with(&K, ""), "");
        assert_eq!(show_with(&K, npub), None, "clear text is no token");
    }
}

#[cfg(test)]
mod disk_scan {
    use nostr_sdk::prelude::{Keys, ToBech32};

    /// Every cell of the store that spells `friend` as an npub, as hex or as raw bytes.
    fn naming(friend: &nostr_sdk::prelude::PublicKey) -> Vec<String> {
        let (npub, hex) = (friend.to_bech32().unwrap(), friend.to_hex());
        let conn = crate::db::get_db_connection_guard_static().unwrap();
        let cols: Vec<(String, String)> = conn
            .prepare("SELECT m.name, p.name FROM sqlite_master m, pragma_table_info(m.name) p WHERE m.type = 'table'")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        cols.into_iter()
            .filter(|(t, c)| {
                let sql = format!("SELECT EXISTS(SELECT 1 FROM {t} WHERE instr({c}, ?1) OR instr({c}, ?2) OR instr(unpack({c}), ?1) OR instr(unpack({c}), ?2) OR instr({c}, x'{hex}'))");
                conn.query_row(&sql, [&npub, &hex], |r| r.get(0)).unwrap()
            })
            .map(|(t, c)| format!("{t}.{c}"))
            .collect()
    }

    /// A contact used the ways an account uses one names nobody on disk once a PIN is set, and
    /// everything reads back, sealed and after the PIN is removed.
    #[tokio::test]
    async fn a_pin_leaves_no_cell_naming_a_contact() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let account = Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        let friend = Keys::generate().public_key();
        let (npub, hex) = (friend.to_bech32().unwrap(), friend.to_hex());

        crate::db::profiles::set_profile(&crate::SlimProfile { id: npub.as_str().into(), name: "Bee".into(), ..Default::default() }).unwrap();
        let msg = crate::Message { id: "ab".repeat(32), content: format!("hi @{npub}"), npub: Some(npub.clone()), at: 1_700_000_000_000, ..Default::default() };
        crate::db::events::save_message(&npub, &msg).await.unwrap();
        crate::db::events::save_system_event_by_id(&"cd".repeat(32), &npub, crate::stored_event::SystemEventType::MemberJoined, &npub, None).await.unwrap();
        let chat = crate::db::id_cache::get_chat_id_by_identifier(&npub).unwrap();
        let raw = crate::StoredEventBuilder::new()
            .id("ef".repeat(32))
            .kind(7)
            .chat_id(chat)
            .tags(vec![vec!["p".into(), hex.clone()], vec!["bot".into(), npub.clone()]])
            .build();
        crate::db::events::save_event(&raw).await.unwrap();
        crate::notify::set_mute(&npub, -1).unwrap();
        crate::push::prepare(std::slice::from_ref(&npub)).await.unwrap();
        crate::db::bots::upsert_bot_manifest(&hex, "{}", 1).unwrap();
        crate::db::wrap_outbox::put(&"12".repeat(32), &format!(r#"{{"tags":[["p","{hex}"]]}}"#), &["wss://a".into()], 0).unwrap();
        crate::db::events::park_pending_deletion(&"34".repeat(32), &hex, u32::MAX as u64).unwrap();
        crate::db::community::set_edition_head("c", "e", 1, &[1; 32]).unwrap();
        for key in ["self_destruct:", "dm_pins:", "dm_pin_stamp:", "history_read:", "unsent:"] {
            crate::db::settings::set_sql_setting(format!("{key}{npub}"), "1".into()).unwrap();
        }

        let reads_back = || async {
            assert_eq!(crate::db::get_sql_setting(format!("dm_pins:{npub}")).unwrap().as_deref(), Some("1"));
            assert_eq!(crate::db::settings::settings_under("self_destruct:"), vec![(npub.clone(), "1".to_string())]);
            assert!(crate::db::bots::get_bot_manifest(&hex).unwrap().is_some());
            assert_eq!(crate::db::events::take_pending_deletion(&"34".repeat(32)).as_deref(), Some(hex.as_str()));
            crate::db::events::park_pending_deletion(&"34".repeat(32), &hex, u32::MAX as u64).unwrap();
            assert!(crate::db::wrap_outbox::due(u32::MAX as u64, 8).unwrap()[0].wrap_json.contains(&hex));
            assert_eq!(crate::db::events::get_system_events_for_chat(&npub).unwrap()[0].content, format!("{npub} has joined"));
        };

        let key = [0x51; 32];
        crate::db::at_rest::enable(&key, &crate::crypto::Kdf::fresh(), "pin", None, None, &|_| {}).unwrap();
        assert_eq!(naming(&friend), Vec::<String>::new());
        reads_back().await;

        crate::db::at_rest::disable(&key, &|_| {}).unwrap();
        assert!(!naming(&friend).is_empty(), "nothing moved back");
        reads_back().await;

        crate::state::ENCRYPTION_KEY.clear(&[]);
        crate::state::set_encryption_enabled(false);
    }
}
#[cfg(test)]
mod wallpaper_names {
    use nostr_sdk::prelude::{Keys, ToBech32};

    /// A wallpaper saved before the PIN is renamed with its row, so no file name is the contact.
    #[tokio::test]
    async fn sealing_renames_wallpaper_files_and_their_paths() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let account = Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        let friend = Keys::generate().public_key().to_bech32().unwrap();
        let dir = crate::db::account_dir(&account).unwrap().join("wallpapers");
        std::fs::create_dir_all(&dir).unwrap();
        let old = dir.join(format!("{friend}.jpg"));
        std::fs::write(&old, b"picture").unwrap();
        crate::db::id_cache::get_or_create_chat_id(&friend).unwrap();
        crate::db::get_write_connection_guard_static()
            .unwrap()
            .execute("UPDATE chats SET wallpaper_path = ?1", [old.to_str().unwrap()])
            .unwrap();

        crate::db::at_rest::enable(&[0x51; 32], &crate::crypto::Kdf::fresh(), "pin", None, None, &|_| {}).unwrap();
        crate::wallpaper::seal_file_names().await.unwrap();
        crate::wallpaper::seal_file_names().await.unwrap();

        let path: String = crate::db::get_db_connection_guard_static().unwrap().query_row("SELECT wallpaper_path FROM chats", [], |r| r.get(0)).unwrap();
        assert!(!path.contains(&friend), "{path}");
        assert_eq!(std::fs::read(&path).unwrap(), b"picture");
        assert!(!old.exists());

        crate::state::ENCRYPTION_KEY.clear(&[]);
        crate::state::set_encryption_enabled(false);
    }
}

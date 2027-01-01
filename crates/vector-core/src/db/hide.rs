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

/// The key a sealed store names people with. A locked store, and work left over from another
/// account, have none: refused, so nothing is written or looked up in the clear.
fn live_key<R>(f: impl FnOnce(&[u8; 32]) -> R) -> rusqlite::Result<R> {
    crate::db::writes_to_live_account()
        .then(|| crate::state::ENCRYPTION_KEY.with_key(f))
        .flatten()
        .ok_or_else(|| rusqlite::Error::UserFunctionError("locked: identities are sealed".into()))
}

/// Move every identity a store holds from `dec`'s tokens to `enc`'s (`None`: clear text), and
/// leave the mark saying which it now is. Runs inside the caller's key-change transaction.
pub(crate) fn sweep(tx: &rusqlite::Transaction, enc: Option<&[u8; 32]>, dec: Option<&[u8; 32]>) -> Result<(), String> {
    let fail = |e: rusqlite::Error| format!("identity sweep: {e}");
    let has = |name: &str| tx.query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1", [name], |_| Ok(())).is_ok();
    let (enc, dec) = (enc.map(|k| Zeroizing::new(*k)), dec.map(|k| Zeroizing::new(*k)));
    let sealing = enc.is_some();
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
    tx.remove_function("move_identity", 1).map_err(fail)
}

/// Every column holding an identity as its whole value, or JSON naming some.
const IDENTITIES: &[(&str, &[&str])] = &[
    ("profiles", &["npub"]),
    ("chats", &["chat_identifier", "participants", "metadata", "wallpaper_uploader"]),
    ("events", &["npub"]),
    ("thread_states", &["npub"]),
    ("dm_held_wallpapers", &["chat_id"]),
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

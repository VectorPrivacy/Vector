//! Device protection: the at-rest key of an account with no PIN or password, held by the OS
//! keystore (Keychain, DPAPI, Secret Service, Android Keystore) instead of derived from a
//! credential. The store is sealed exactly as under a PIN; only where the key comes from differs,
//! so a copy of the data folder opens nowhere but on this device, signed in as this user.
//!
//! Each client registers its platform's [`Keystore`]. Without one (the web, a Linux session with
//! no Secret Service, the CLI) accounts stay as they were.

use std::sync::OnceLock;

use zeroize::Zeroizing;

/// The `security_type` of an account sealed under a keystore-held key.
pub const SECURITY_TYPE: &str = "device";

/// The keystore no longer opens this account's key: it was reset, or the folder came from
/// another device or user. The detail follows after a colon.
pub const KEY_LOST: &str = "DEVICE_KEY_LOST";

/// The keystore didn't answer (not running, locked, prompt refused): the key may well still be
/// there, so nothing destructive may be offered. The detail follows after a colon.
pub const UNREACHABLE: &str = "DEVICE_KEYSTORE_UNREACHABLE";

/// How an automatic move onto device protection went, short of finishing. A failure is never
/// retried; a move cut short gets one more try.
// Android gets a fresh row: builds whose shrinker dropped the Keystore class recorded failures that must be retried.
pub const FAILED_ROW: &str = if cfg!(target_os = "android") { "device_protect_failed_2" } else { "device_protect_failed" };

/// The cache key's keystore id; accounts use their npub.
pub const CACHE_ID: &str = "vcache";

const FORMAT: &str = "v1";

/// One platform's keystore. `seal` returns text that `open` turns back into the key, for the
/// same `id`, on this device and user only.
pub trait Keystore: Send + Sync {
    /// Names the backend in a stored wrap, so a wrap from another backend is refused, not misread.
    fn name(&self) -> &'static str;
    fn seal(&self, id: &str, key: &[u8; 32]) -> Result<String, String>;
    fn open(&self, id: &str, sealed: &str) -> Result<Zeroizing<[u8; 32]>, String>;
    /// Drop whatever the keystore holds for `id`. Best effort: a leftover opens nothing we keep.
    fn forget(&self, id: &str);
}

static FIND: OnceLock<fn() -> Option<Box<dyn Keystore>>> = OnceLock::new();
static KEYSTORE: OnceLock<Option<Box<dyn Keystore>>> = OnceLock::new();

/// How this client finds its platform's keystore, before any account opens. The search runs
/// once, at the first [`keystore`] call, since probing one can take a round trip.
pub fn register(find: fn() -> Option<Box<dyn Keystore>>) {
    let _ = FIND.set(find);
}

pub fn keystore() -> Option<&'static dyn Keystore> {
    #[cfg(test)]
    if let Some(k) = tests::override_keystore() {
        return Some(k);
    }
    #[cfg(test)]
    return None;
    #[allow(unreachable_code)]
    let find = FIND.get()?;
    KEYSTORE.get_or_init(|| {
        let found = find();
        crate::log_info!("[Device protection] keystore: {}", found.as_ref().map_or("none", |k| k.name()));
        found
    }).as_deref()
}

/// `key` wrapped for `id`, proven to open again before anything is sealed under it.
pub fn wrap(id: &str, key: &[u8; 32]) -> Result<String, String> {
    let ks = keystore().ok_or("This device has no keystore")?; // i18n-exempt: logged, never shown alone
    let stored = format!("{FORMAT}:{}:{}", ks.name(), ks.seal(id, key)?);
    match unwrap(id, &stored) {
        Ok(back) if *back == *key => Ok(stored),
        Ok(_) => {
            ks.forget(id);
            Err(format!("{} returned a different key than it was given", ks.name())) // i18n-exempt: logged
        }
        Err(e) => {
            ks.forget(id);
            Err(e)
        }
    }
}

/// The key a [`wrap`] holds. Fails as [`UNREACHABLE`] where the keystore couldn't be asked, and
/// as [`KEY_LOST`] otherwise, each with its cause.
pub fn unwrap(id: &str, stored: &str) -> Result<Zeroizing<[u8; 32]>, String> {
    let lost = |why: &str| format!("{KEY_LOST}: {why}");
    let (format, rest) = stored.split_once(':').ok_or_else(|| lost("damaged wrap"))?; // i18n-exempt: logged
    let (name, sealed) = rest.split_once(':').ok_or_else(|| lost("damaged wrap"))?; // i18n-exempt: logged
    if format != FORMAT {
        return Err(lost("wrap from a newer Vector")); // i18n-exempt: logged
    }
    let ks = keystore().ok_or_else(|| format!("{UNREACHABLE}: no keystore on this device"))?; // i18n-exempt: logged
    if ks.name() != name {
        return Err(lost(&format!("wrapped by {name}, this device has {}", ks.name()))); // i18n-exempt: logged
    }
    ks.open(id, sealed).map_err(|e| if is_unreachable(&e) { e } else { lost(&e) })
}

pub fn is_key_lost(error: &str) -> bool {
    error.starts_with(KEY_LOST)
}

pub fn is_unreachable(error: &str) -> bool {
    error.starts_with(UNREACHABLE)
}

/// Whether the open account is sealed under a keystore-held key.
pub fn is_protected() -> bool {
    crate::db::get_sql_setting("security_type".to_string()).ok().flatten().as_deref() == Some(SECURITY_TYPE)
        && crate::state::resolve_encryption_enabled_from_db()
}

/// The open account's vault key, from the keystore.
pub fn account_key() -> Result<Zeroizing<[u8; 32]>, String> {
    let npub = crate::db::get_current_account()?;
    let row = crate::db::get_sql_setting(crate::db::settings::DEVICE_WRAP_ROW.to_string())?
        .ok_or_else(|| format!("{KEY_LOST}: no wrap stored"))?; // i18n-exempt: logged
    unwrap(&npub, &row)
}

/// A fresh vault key and its wrap for the open account.
pub fn fresh_wrapped() -> Result<(Zeroizing<[u8; 32]>, String), String> {
    fresh_wrapped_for(&crate::db::get_current_account()?)
}

/// A fresh vault key and its wrap for `npub`, which may not be open yet.
pub fn fresh_wrapped_for(npub: &str) -> Result<(Zeroizing<[u8; 32]>, String), String> {
    use rand::RngCore;
    let mut key = Zeroizing::new([0u8; 32]);
    rand::rngs::OsRng.fill_bytes(key.as_mut());
    let wrapped = wrap(npub, &key)?;
    Ok((key, wrapped))
}

/// Drop the keystore's hold on `npub`'s key, once nothing is sealed under it any more.
pub fn forget(npub: &str) {
    if let Some(ks) = keystore() {
        ks.forget(npub);
        ks.forget(&crate::lock_names::keystore_id(npub));
    }
}

/// The canary a keyless account proves its key against; a local or bunker account proves
/// against its sealed pkey instead.
pub fn canary_for(key: &[u8; 32]) -> Result<Option<String>, String> {
    if crate::db::get_pkey()?.is_some() {
        return Ok(None);
    }
    crate::crypto::encrypt_with_key(crate::db::at_rest::NIP55_PIN_CANARY, key).map(Some)
}

/// Whether the open account should move onto device protection: unsealed, on a device with a
/// keystore, and no earlier attempt failed.
pub fn due() -> bool {
    keystore().is_some()
        && crate::db::get_current_account().is_ok()
        && !crate::state::resolve_encryption_enabled_from_db()
        && crate::db::get_sql_setting(FAILED_ROW.to_string()).ok().flatten().is_none_or(|row| row.ends_with(INTERRUPTED))
}

/// What [`FAILED_ROW`] holds while a move runs: still there at the next boot, it was cut short.
const STARTED: &str = ": started"; // i18n-exempt: a stored marker
/// A move cut short once, and the one more try it gets.
const INTERRUPTED: &str = ": interrupted"; // i18n-exempt: a stored marker
const STARTED_AGAIN: &str = ": started again"; // i18n-exempt: a stored marker

/// Seal the open, unsealed account under a fresh keystore-held key: every message, the keys
/// and every sealed column, in the one transaction Local Encryption uses. On failure nothing has
/// changed, the attempt is recorded so it never runs again, and the error says why.
pub fn migrate(progress: &dyn Fn(crate::db::at_rest::MigrationProgress)) -> Result<(), String> {
    let mark = |v: String| {
        if let Err(w) = crate::db::set_sql_setting(FAILED_ROW.to_string(), v) {
            crate::log_warn!("[Device protection] Could not record the attempt: {w}");
        }
    };
    let now = || crate::clock::now_ms() / 1000;
    // Marked first: a move that takes the process down with it is not tried at every launch.
    let again = crate::db::get_sql_setting(FAILED_ROW.to_string()).ok().flatten().is_some_and(|row| row.ends_with(INTERRUPTED));
    mark(format!("{}{}", now(), if again { STARTED_AGAIN } else { STARTED }));
    let out = protect(progress);
    match &out {
        Ok(()) => {
            let _ = crate::db::settings::remove_setting(FAILED_ROW);
        }
        Err(e) => {
            crate::log_warn!("[Device protection] Move onto the keystore failed; the account stays as it was: {e}");
            mark(format!("{}: {e}", now()));
        }
    }
    out
}

/// Settle a move the last run began and never finished. The first time it is left [`due`] again;
/// the second is recorded as failed and says why.
pub fn take_interrupted() -> Option<String> {
    let row = crate::db::get_sql_setting(FAILED_ROW.to_string()).ok().flatten()?;
    let again = row.ends_with(STARTED_AGAIN);
    if !again && !row.ends_with(STARTED) {
        return None;
    }
    if crate::state::resolve_encryption_enabled_from_db() {
        let _ = crate::db::settings::remove_setting(FAILED_ROW);
        return None;
    }
    let now = crate::clock::now_ms() / 1000;
    if !again {
        crate::log_warn!("[Device protection] The move onto the keystore was interrupted; trying once more");
        let _ = crate::db::set_sql_setting(FAILED_ROW.to_string(), format!("{now}{INTERRUPTED}"));
        return None;
    }
    let why = "the move onto the keystore was interrupted before it finished; the account stays as it was".to_string(); // i18n-exempt: logged
    crate::log_warn!("[Device protection] {why}");
    let _ = crate::db::set_sql_setting(FAILED_ROW.to_string(), format!("{now}: {why}"));
    Some(why)
}

fn protect(progress: &dyn Fn(crate::db::at_rest::MigrationProgress)) -> Result<(), String> {
    if crate::state::resolve_encryption_enabled_from_db() {
        return Err("The account is sealed already".to_string()); // i18n-exempt: logged
    }
    let npub = crate::db::get_current_account()?;
    let (key, wrapped) = fresh_wrapped()?;
    let out = (|| {
        let canary = canary_for(&key)?;
        crate::db::at_rest::enable(
            &key,
            &crate::crypto::Kdf::fresh(),
            SECURITY_TYPE,
            Some(&wrapped),
            canary.as_deref(),
            progress,
        )
    })();
    if out.is_err() {
        forget(&npub);
    } else {
        crate::log_info!("[Device protection] Account sealed under the {} keystore", keystore().map_or("?", |k| k.name()));
    }
    out
}

#[cfg(test)]
pub(crate) use tests::use_memory;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// An in-memory keystore: `seal` keeps the key and returns a handle; `fail` breaks it.
    #[derive(Default)]
    pub(crate) struct Memory {
        pub keys: Mutex<HashMap<String, [u8; 32]>>,
        pub fail_seal: std::sync::atomic::AtomicBool,
        pub wrong_open: std::sync::atomic::AtomicBool,
        pub locked: std::sync::atomic::AtomicBool,
    }

    impl Keystore for Memory {
        fn name(&self) -> &'static str {
            "memory"
        }
        fn seal(&self, id: &str, key: &[u8; 32]) -> Result<String, String> {
            if self.fail_seal.load(std::sync::atomic::Ordering::Relaxed) {
                return Err("refused".into());
            }
            self.keys.lock().unwrap().insert(id.to_string(), *key);
            Ok(format!("held-{id}"))
        }
        fn open(&self, id: &str, sealed: &str) -> Result<Zeroizing<[u8; 32]>, String> {
            if self.locked.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(format!("{UNREACHABLE}: locked"));
            }
            if sealed != format!("held-{id}") {
                return Err("not ours".into());
            }
            let mut key = *self.keys.lock().unwrap().get(id).ok_or("missing")?;
            if self.wrong_open.load(std::sync::atomic::Ordering::Relaxed) {
                key[0] ^= 1;
            }
            Ok(Zeroizing::new(key))
        }
        fn forget(&self, id: &str) {
            self.keys.lock().unwrap().remove(id);
        }
    }

    thread_local! {
        static OVERRIDE: std::cell::Cell<Option<&'static Memory>> = const { std::cell::Cell::new(None) };
    }

    pub(crate) fn override_keystore() -> Option<&'static dyn Keystore> {
        OVERRIDE.with(|o| o.get()).map(|m| m as &dyn Keystore)
    }

    /// This thread's keystore until the guard drops.
    pub(crate) fn use_memory() -> (&'static Memory, impl Drop) {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                OVERRIDE.with(|o| o.set(None));
            }
        }
        let m: &'static Memory = Box::leak(Box::default());
        OVERRIDE.with(|o| o.set(Some(m)));
        (m, Reset)
    }

    /// Leaves the process vault as a fresh test expects it.
    struct Vault;
    impl Drop for Vault {
        fn drop(&mut self) {
            crate::state::ENCRYPTION_KEY.clear(&[]);
            crate::state::set_encryption_enabled(false);
        }
    }

    fn with_dm(rt: &tokio::runtime::Runtime) -> impl Fn() -> Vec<String> + '_ {
        let chat = "npub1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqsdevice".to_string();
        let dm = crate::types::Message { id: "d1".repeat(32), content: "kept on this device".into(), at: 1_700_000_000_000, mine: true, ..Default::default() };
        rt.block_on(crate::db::events::save_message(&chat, &dm)).unwrap();
        let int = crate::db::id_cache::get_or_create_chat_id(&chat).unwrap();
        move || rt.block_on(crate::db::events::get_message_views(int, 10, 0)).unwrap().into_iter().map(|m| m.content).collect()
    }

    fn raw_events() -> Vec<String> {
        let conn = crate::db::get_db_connection_guard_static().unwrap();
        let mut stmt = conn.prepare("SELECT unpack(content) FROM events").unwrap();
        stmt.query_map([], |r| r.get::<_, String>(0)).unwrap().map(Result::unwrap).collect()
    }

    #[test]
    fn a_passwordless_account_moves_onto_the_keystore_and_opens_without_a_credential() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let _vault = Vault;
        let (m, _ks) = use_memory();
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        crate::db::set_pkey("nsec1plainaccount").unwrap();
        let read = with_dm(&rt);
        assert_eq!(read(), vec!["kept on this device".to_string()]);
        assert!(due());

        let seen = std::sync::Mutex::new(Vec::new());
        migrate(&|p| seen.lock().unwrap().push(p.phase)).unwrap();
        assert!(seen.lock().unwrap().iter().any(|p| p == "finalizing"), "progress reaches the screen");

        assert!(is_protected() && crate::state::is_encryption_enabled_fast() && !due());
        let pkey = crate::db::get_pkey().unwrap().unwrap();
        assert!(!pkey.starts_with("nsec1"), "the nsec is sealed");
        assert!(raw_events().iter().all(|c| !c.contains("kept on this device")), "no message is left bare");
        let key = account_key().unwrap();
        assert_eq!(crate::state::ENCRYPTION_KEY.get(), Some(*key));
        assert!(crate::db::at_rest::key_matches_account(&key));
        assert_eq!(read(), vec!["kept on this device".to_string()]);

        // The keystore resets: the account's key is lost, not misread.
        m.keys.lock().unwrap().clear();
        assert!(is_key_lost(&account_key().unwrap_err()));
    }

    #[test]
    fn a_failed_move_changes_nothing_and_never_runs_again() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let _vault = Vault;
        let (m, _ks) = use_memory();
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        crate::db::set_pkey("nsec1plainaccount").unwrap();
        let read = with_dm(&rt);
        crate::db::get_write_connection_guard_static().unwrap()
            .execute_batch("CREATE TRIGGER boom BEFORE UPDATE ON events BEGIN SELECT RAISE(ABORT, 'disk said no'); END;")
            .unwrap();

        let err = migrate(&|_| {}).unwrap_err();
        assert!(err.contains("disk said no"), "the log carries the cause: {err}");
        assert_eq!(crate::db::get_pkey().unwrap().as_deref(), Some("nsec1plainaccount"));
        assert!(!crate::state::resolve_encryption_enabled_from_db() && !crate::state::is_encryption_enabled_fast());
        assert_eq!(crate::db::get_sql_setting(crate::db::settings::DEVICE_WRAP_ROW.into()).unwrap(), None);
        assert!(m.keys.lock().unwrap().is_empty(), "the keystore lets go of a key nothing uses");
        assert_eq!(read(), vec!["kept on this device".to_string()]);
        assert!(crate::db::get_sql_setting(FAILED_ROW.into()).unwrap().unwrap().contains("disk said no"));
        assert!(!due(), "one attempt only");

        // A keystore that refuses to seal fails the same way, before anything is touched.
        crate::db::settings::remove_setting(FAILED_ROW).unwrap();
        crate::db::get_write_connection_guard_static().unwrap().execute_batch("DROP TRIGGER boom;").unwrap();
        m.fail_seal.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(migrate(&|_| {}).is_err());
        assert_eq!(crate::db::get_pkey().unwrap().as_deref(), Some("nsec1plainaccount"));
        assert!(!due());
    }

    #[test]
    fn a_move_cut_short_gets_one_more_try() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let _vault = Vault;
        let (_m, _ks) = use_memory();
        crate::db::set_pkey("nsec1plainaccount").unwrap();
        crate::db::set_sql_setting(FAILED_ROW.into(), format!("1{STARTED}")).unwrap();
        assert!(!due());
        assert!(take_interrupted().is_none(), "the first cut is not reported");
        assert!(due());
        assert!(take_interrupted().is_none(), "the retry stays owed until it runs");
        assert!(due());
        migrate(&|_| {}).unwrap();
        assert_eq!(crate::db::get_sql_setting(FAILED_ROW.into()).unwrap(), None);
        assert!(!due());
    }

    #[test]
    fn a_move_cut_short_twice_is_reported_once_and_not_tried_again() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let _vault = Vault;
        let (_m, _ks) = use_memory();
        crate::db::set_pkey("nsec1plainaccount").unwrap();
        crate::db::set_sql_setting(FAILED_ROW.into(), format!("1{STARTED_AGAIN}")).unwrap();
        assert!(!due());
        assert!(take_interrupted().is_some());
        assert!(take_interrupted().is_none(), "reported once");
        assert!(!due());
        assert_eq!(crate::db::get_pkey().unwrap().as_deref(), Some("nsec1plainaccount"));
    }

    #[test]
    fn a_finished_move_leaves_no_mark() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let _vault = Vault;
        let (_m, _ks) = use_memory();
        crate::db::set_pkey("nsec1plainaccount").unwrap();
        migrate(&|_| {}).unwrap();
        assert_eq!(crate::db::get_sql_setting(FAILED_ROW.into()).unwrap(), None);
        assert!(take_interrupted().is_none());
    }

    #[test]
    fn a_keyless_account_proves_its_key_by_the_canary() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let _vault = Vault;
        let (_m, _ks) = use_memory();
        migrate(&|_| {}).unwrap();
        let key = account_key().unwrap();
        assert!(crate::db::get_sql_setting("nip55_pin_check".into()).unwrap().is_some());
        assert!(crate::db::at_rest::key_matches_account(&key));
        assert!(!crate::db::at_rest::key_matches_account(&[0x55; 32]));
    }

    #[test]
    fn a_wrap_opens_only_for_its_id_and_backend() {
        let (_m, _g) = use_memory();
        let key = [5u8; 32];
        let stored = wrap("npub1a", &key).unwrap();
        assert_eq!(*unwrap("npub1a", &stored).unwrap(), key);
        assert!(is_key_lost(&unwrap("npub1b", &stored).unwrap_err()));
        assert!(is_key_lost(&unwrap("npub1a", &stored.replace(":memory:", ":dpapi:")).unwrap_err()));
        assert!(is_key_lost(&unwrap("npub1a", &stored.replacen("v1:", "v9:", 1)).unwrap_err()));
        assert!(is_key_lost(&unwrap("npub1a", "garbage").unwrap_err()));
        _m.locked.store(true, std::sync::atomic::Ordering::Relaxed);
        let err = unwrap("npub1a", &stored).unwrap_err();
        assert!(is_unreachable(&err) && !is_key_lost(&err), "{err}");
    }

    #[test]
    fn a_keystore_that_hands_back_another_key_is_refused_and_forgotten() {
        let (m, _g) = use_memory();
        m.wrong_open.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(wrap("npub1a", &[1u8; 32]).is_err());
        assert!(m.keys.lock().unwrap().is_empty());
    }
}

//! Who a notification may name while Local Encryption is locked: the contacts holding a push
//! ticket, their names and picture paths, sealed under a key the OS keystore holds. A copy of the
//! data folder opens nothing; code running as Vector on this device can read it.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use rand::RngCore;
use zeroize::Zeroizing;

use crate::db::settings::{get_sql_setting, remove_setting, set_sql_setting};
use crate::notify::ContentPrivacy;
use crate::profile::SlimProfile;

const KEY_ROW: &str = "lock_names_key";
const LIST_ROW: &str = "lock_names";

/// Nickname, name, cached picture, blocked, and the handle their pushes carry.
type Names = BTreeMap<String, (String, String, String, bool, String)>;

static KEPT: AtomicBool = AtomicBool::new(false);

/// For a client whose locked process still names who wrote (Android's push service).
pub fn keep() {
    KEPT.store(true, Ordering::Relaxed);
}

/// The keystore's id for `npub`'s list key, apart from the account's own.
pub(crate) fn keystore_id(npub: &str) -> String {
    format!("{npub}.names")
}

fn account_id() -> Result<String, String> {
    let dir = crate::db::current_account_dir()?;
    let npub = dir.file_name().ok_or("account directory unnamed")?.to_string_lossy(); // i18n-exempt: developer error
    Ok(keystore_id(&npub))
}

fn locked() -> bool {
    crate::state::is_encryption_enabled_fast() && !crate::state::ENCRYPTION_KEY.has_key()
}

fn held_key() -> Option<Zeroizing<[u8; 32]>> {
    let row = get_sql_setting(KEY_ROW.into()).ok().flatten()?;
    crate::device_key::unwrap(&account_id().ok()?, &row).ok()
}

fn read(key: &[u8; 32]) -> Option<Names> {
    let sealed = get_sql_setting(LIST_ROW.into()).ok().flatten()?;
    serde_json::from_str(&crate::crypto::decrypt_with_key(&sealed, key).ok()?).ok()
}

fn drop_list() -> Result<(), String> {
    for row in [LIST_ROW, KEY_ROW] {
        if get_sql_setting(row.into())?.is_some() {
            remove_setting(row)?;
        }
    }
    Ok(())
}

/// Bring the list up to date. Does nothing while locked, so what it holds stays.
pub fn refresh() -> Result<(), String> {
    // The flag and the vault describe the account on screen, never one switched away from.
    if !crate::db::writes_to_live_account() || locked() {
        return Ok(());
    }
    // An unencrypted account, or one the keystore already opens, names people from its database.
    let holders = crate::push::ticket_holders();
    if !crate::state::is_encryption_enabled_fast() || crate::device_key::is_protected() || holders.is_empty() {
        return drop_list();
    }
    let mut names: Names = holders.into_iter().map(|(npub, h)| (npub, (String::new(), String::new(), String::new(), false, h))).collect();
    for p in crate::db::profiles::get_all_profiles()? {
        if let Some(kept) = names.get_mut(&*p.id) {
            let name = if p.name.is_empty() { &p.display_name } else { &p.name };
            (kept.0, kept.1, kept.2, kept.3) = (p.nickname.to_string(), name.to_string(), p.avatar_cached.to_string(), p.is_blocked);
        }
    }
    if names.is_empty() {
        return drop_list();
    }
    let key = match held_key() {
        Some(key) if read(&key).as_ref() == Some(&names) => return Ok(()),
        Some(key) => key,
        None => {
            let mut key = Zeroizing::new([0u8; 32]);
            rand::rngs::OsRng.fill_bytes(key.as_mut());
            set_sql_setting(KEY_ROW.into(), crate::device_key::wrap(&account_id()?, &key)?)?;
            key
        }
    };
    let json = Zeroizing::new(serde_json::to_string(&names).map_err(|e| e.to_string())?);
    set_sql_setting(LIST_ROW.into(), crate::crypto::encrypt_with_key(&json, &key)?)
}

/// Who a locked account's push handle stands for.
pub(crate) fn holder(h: &str) -> Option<String> {
    let names = read(&*held_key()?)?;
    names.into_iter().find(|(_, kept)| kept.4 == h).map(|(npub, _)| npub)
}

/// Give a locked account the people the list holds: their names are sealed, and their own rows
/// can't even be told apart, so each is added here. A blocked one stays blocked.
pub fn fill(profiles: &mut Vec<SlimProfile>) {
    if !locked() {
        return;
    }
    let Some(names) = held_key().and_then(|key| read(&key)) else { return };
    // A call names its caller whatever the privacy setting, so a hidden sender gets no name here.
    let named = !matches!(ContentPrivacy::load(), ContentPrivacy::HideSender | ContentPrivacy::HideAll);
    for (npub, (nickname, name, avatar, blocked, _)) in names {
        let at = profiles.iter().position(|p| *p.id == *npub).unwrap_or_else(|| {
            profiles.push(SlimProfile { id: npub.as_str().into(), ..Default::default() });
            profiles.len() - 1
        });
        let p = &mut profiles[at];
        p.is_blocked = blocked;
        if named {
            p.nickname = nickname.as_str().into();
            p.name = name.as_str().into();
            if std::path::Path::new(&avatar).is_file() {
                p.avatar_cached = avatar.as_str().into();
            }
        }
    }
}

/// A name, picture or ticket changed: refresh shortly, once for a burst of them.
pub fn touched() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if !KEPT.load(Ordering::Relaxed) || tokio::runtime::Handle::try_current().is_err() {
            return;
        }
        #[derive(Default)]
        struct Pending(AtomicBool);
        let session = crate::db::current_session();
        if session.scoped::<Pending, Pending>().0.swap(true, Ordering::SeqCst) {
            return;
        }
        crate::db::spawn_bound(async {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            crate::db::current_session().scoped::<Pending, Pending>().0.store(false, Ordering::SeqCst);
            if let Err(e) = crate::db::blocking_bound(refresh).await.map_err(|e| e.to_string()).and_then(|r| r) {
                crate::log_warn!("[Notify] locked names not kept: {e}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::{Keys, ToBech32};

    struct Vault;
    impl Drop for Vault {
        fn drop(&mut self) {
            crate::state::ENCRYPTION_KEY.clear(&[]);
            crate::state::set_encryption_enabled(false);
        }
    }

    #[test]
    fn a_locked_account_names_only_ticket_holders_and_only_through_the_keystore() {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let account = Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        let (keystore, _keystore) = crate::device_key::tests::use_memory();
        let _vault = Vault;
        let _guard = guard;
        crate::state::ENCRYPTION_KEY.set([0x61; 32], &[]);
        crate::state::set_encryption_enabled(true);

        let friend = SlimProfile { id: "npub1friend".into(), display_name: "Satoshi".into(), nickname: "my dentist".into(), ..Default::default() };
        let stranger = SlimProfile { id: "npub1stranger".into(), name: "Nobody".into(), ..Default::default() };
        crate::db::profiles::set_profile(&friend).unwrap();
        crate::db::profiles::set_profile(&stranger).unwrap();
        set_sql_setting("push_issued".into(), r#"{"npub1friend":{"cap":"c","h":"h","mk":"m"}}"#.into()).unwrap();
        refresh().unwrap();
        let on_disk = get_sql_setting(LIST_ROW.into()).unwrap().unwrap();
        assert!(!on_disk.contains("dentist") && !on_disk.contains("Satoshi"));
        refresh().unwrap();
        assert_eq!(get_sql_setting(LIST_ROW.into()).unwrap().unwrap(), on_disk, "an unchanged list is not rewritten");

        crate::state::ENCRYPTION_KEY.clear(&[]);
        let mut loaded = crate::db::profiles::get_all_profiles().unwrap();
        assert!(loaded.iter().all(|p| p.nickname.is_empty() && p.name.is_empty()));
        refresh().unwrap();
        fill(&mut loaded);
        let named = |id: &str| loaded.iter().find(|p| &*p.id == id).map(|p| (p.nickname.to_string(), p.name.to_string()));
        assert_eq!(named("npub1friend"), Some(("my dentist".into(), "Satoshi".into())));
        assert_eq!(named("npub1stranger"), Some((String::new(), String::new())));

        // Sealed identities leave a locked store with no rows at all: the list adds its own.
        let mut none = Vec::new();
        fill(&mut none);
        assert_eq!(none.iter().map(|p| (&*p.id, &*p.name)).collect::<Vec<_>>(), [("npub1friend", "Satoshi")]);

        set_sql_setting("notif_content_privacy".into(), "hide_sender".into()).unwrap();
        let mut loaded = crate::db::profiles::get_all_profiles().unwrap();
        fill(&mut loaded);
        assert!(loaded.iter().all(|p| p.nickname.is_empty() && p.name.is_empty()));
        remove_setting("notif_content_privacy").unwrap();

        // Without the keystore's key the list is noise.
        keystore.keys.lock().unwrap().clear();
        let mut loaded = crate::db::profiles::get_all_profiles().unwrap();
        fill(&mut loaded);
        assert!(loaded.iter().all(|p| p.nickname.is_empty()));

        crate::state::ENCRYPTION_KEY.set([0x61; 32], &[]);
        set_sql_setting("push_issued".into(), "{}".into()).unwrap();
        refresh().unwrap();
        assert_eq!(get_sql_setting(LIST_ROW.into()).unwrap(), None, "no ticket, no list");
    }
}

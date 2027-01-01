//! Profile database operations — read/write SlimProfile to SQLite.

use crate::profile::{SlimProfile, Status};

/// What of a profile is sealed at rest: everything that says who someone is. Our own row stays
/// readable, as the account switcher shows it before unlock.
pub(crate) const SEALED: &[&str] = &[
    "name", "display_name", "nickname", "lud06", "lud16", "banner", "avatar", "about", "website", "nip05",
    "status_content", "status_url", "status_emoji_tags", "avatar_cached", "banner_cached",
];

fn is_own_row(npub: &str) -> bool {
    super::current_account_dir().is_ok_and(|d| d.file_name().is_some_and(|n| n == npub))
}

/// Load all profiles from the database.
pub fn get_all_profiles() -> Result<Vec<SlimProfile>, String> {
    let conn = super::get_db_connection_guard_static()?;

    let mut stmt = conn.prepare(
        "SELECT show(npub), name, display_name, nickname, lud06, lud16, banner, avatar, \
         about, website, nip05, status_content, status_url, bot, avatar_cached, \
         banner_cached, is_blocked, status_emoji_tags, stream_consent, checked_at FROM profiles"
    ).map_err(|e| format!("Failed to prepare statement: {}", e))?;

    let profiles = crate::crypto::open_batch(|opener| stmt.query_map([], |row| {
        let mut text = |i: usize| -> rusqlite::Result<String> {
            // Locked (a push woke us): empty, so a name falls back instead of showing ciphertext.
            Ok(opener.open(row.get(i)?).unwrap_or_default())
        };
        Ok(SlimProfile {
            id: row.get(0)?,
            name: text(1)?,
            display_name: text(2)?,
            nickname: text(3)?,
            lud06: text(4)?,
            lud16: text(5)?,
            banner: text(6)?,
            avatar: text(7)?,
            about: text(8)?,
            website: text(9)?,
            nip05: text(10)?,
            status: Status {
                title: text(11)?,
                purpose: String::new(),
                url: text(12)?,
                emoji_tags: {
                    let json = text(17)?;
                    if json.is_empty() { Vec::new() }
                    else { serde_json::from_str(&json).unwrap_or_default() }
                },
            },
            last_updated: row.get::<_, i64>(19)?.max(0) as u64,
            mine: false,
            bot: row.get::<_, i32>(13)? != 0,
            avatar_cached: {
                let p = text(14)?;
                if !p.is_empty() && !cached_file_present(&p) { String::new() } else { p }
            },
            banner_cached: {
                let p = text(15)?;
                if !p.is_empty() && !cached_file_present(&p) { String::new() } else { p }
            },
            is_blocked: row.get::<_, i32>(16).unwrap_or(0) != 0,
            stream_consent: row.get::<_, i32>(18)? != 0,
        })
    })
    .map_err(|e| format!("Failed to query profiles: {}", e))?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| format!("Failed to collect profiles: {}", e)))?;

    // Locked, a hidden identity reads as nobody.
    let mut profiles = profiles;
    profiles.retain(|p| !p.id.is_empty());
    Ok(profiles)
}

/// Upsert a profile to the database (INSERT ... ON CONFLICT DO UPDATE).
pub fn set_profile(profile: &SlimProfile) -> Result<(), String> {
    // Held across the seal and the write, so a key change can't land between them.
    let _sealing = crate::crypto::gate::sealing();
    let conn = super::get_write_connection_guard_static()?;

    // Tags ride the row so a fresh boot renders status emojis without
    // waiting on (or even needing) a relay answer.
    let status_emoji_tags = if profile.status.emoji_tags.is_empty() {
        String::new()
    } else {
        serde_json::to_string(&profile.status.emoji_tags).unwrap_or_default()
    };

    let plain: [&str; 15] = [
        &profile.name, &profile.display_name, &profile.nickname, &profile.lud06, &profile.lud16,
        &profile.banner, &profile.avatar, &profile.about, &profile.website, &profile.nip05,
        &profile.status.title, &profile.status.url, &status_emoji_tags, &profile.avatar_cached, &profile.banner_cached,
    ];
    let own = is_own_row(&profile.id);
    // A locked store read this row as empty; saving that back would erase what it holds.
    if !own && crate::db::writes_to_live_account() && crate::state::is_encryption_enabled_fast() && !crate::state::ENCRYPTION_KEY.has_key() {
        return Err("Locked: a profile can't be saved".to_string()); // i18n-exempt: developer error
    }
    let stored: Vec<String> = crate::crypto::seal_batch(|sealer| {
        plain.iter().map(|v| if own { Ok(v.to_string()) } else { sealer.seal_set(v) }).collect::<Result<_, _>>()
    })?;

    conn.execute(
        "INSERT INTO profiles (npub, name, display_name, nickname, lud06, lud16, banner, avatar, \
         about, website, nip05, status_content, status_url, bot, avatar_cached, banner_cached, is_blocked, \
         status_emoji_tags, stream_consent, checked_at) \
         VALUES (hide(?1), ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20) \
         ON CONFLICT(npub) DO UPDATE SET \
            name = excluded.name, display_name = excluded.display_name, \
            nickname = excluded.nickname, lud06 = excluded.lud06, lud16 = excluded.lud16, \
            banner = excluded.banner, avatar = excluded.avatar, about = excluded.about, \
            website = excluded.website, nip05 = excluded.nip05, \
            status_content = excluded.status_content, status_url = excluded.status_url, \
            bot = excluded.bot, avatar_cached = excluded.avatar_cached, \
            banner_cached = excluded.banner_cached, is_blocked = excluded.is_blocked, \
            status_emoji_tags = excluded.status_emoji_tags, stream_consent = excluded.stream_consent, \
            checked_at = MAX(checked_at, excluded.checked_at)",
        rusqlite::params![
            profile.id,
            stored[0],
            stored[1],
            stored[2],
            stored[3],
            stored[4],
            stored[5],
            stored[6],
            stored[7],
            stored[8],
            stored[9],
            stored[10],
            stored[11],
            profile.bot as i32,
            stored[13],
            stored[14],
            profile.is_blocked as i32,
            stored[12],
            profile.stream_consent as i32,
            profile.last_updated as i64,
        ],
    ).map_err(|e| format!("Failed to insert profile: {}", e))?;
    crate::lock_names::touched();

    Ok(())
}

/// Drop every stored status line: statuses now live only in sealed presence.
pub fn clear_statuses() -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "UPDATE profiles SET status_content = '', status_url = '', status_emoji_tags = '' \
         WHERE status_content != '' OR status_url != '' OR status_emoji_tags != ''",
        [],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Record that the relays were asked for this profile at `secs`, whether or not it changed.
pub fn mark_profile_checked(npub: &str, secs: u64) -> Result<(), String> {
    let conn = super::get_write_connection_guard_static()?;
    conn.execute(
        "UPDATE profiles SET checked_at = MAX(checked_at, ?2) WHERE npub = hide(?1)",
        rusqlite::params![npub, secs as i64],
    )
    .map_err(|e| format!("Failed to mark profile checked: {e}"))?;
    Ok(())
}

/// Whether a cached image path still points at a file. The web keeps its cache
/// in OPFS, which only answers asynchronously, so a local path is trusted there.
fn cached_file_present(path: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        // A remote URL stands in when no proxy could fetch it; don't keep it past this session.
        path.starts_with('/')
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::path::Path::new(path).exists()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        use nostr_sdk::prelude::ToBech32;
        let tmp = tempfile::tempdir().unwrap();
        let account = nostr_sdk::prelude::Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(tmp.path().join(&account)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        (tmp, guard)
    }

    fn stored(npub: &str) -> SlimProfile {
        get_all_profiles().unwrap().into_iter().find(|p| p.id == npub).unwrap()
    }

    #[test]
    fn stream_consent_survives_the_database() {
        let (_tmp, _guard) = init_test_db();
        let npub = "npub1streamconsent";
        let mut slim = SlimProfile { id: npub.into(), name: "a".into(), stream_consent: true, ..Default::default() };
        set_profile(&slim).unwrap();
        assert!(stored(npub).stream_consent);

        slim.stream_consent = false;
        set_profile(&slim).unwrap();
        assert!(!stored(npub).stream_consent, "the upsert clears it too");
    }

    /// Every sealed column of `npub`'s row, as the file holds it.
    fn on_disk(npub: &str) -> Vec<String> {
        let sql = format!("SELECT {} FROM profiles WHERE npub = hide(?1)", SEALED.join(", "));
        crate::db::get_db_connection_guard_static()
            .unwrap()
            .query_row(&sql, [npub], |r| (0..SEALED.len()).map(|i| r.get(i)).collect())
            .unwrap()
    }

    #[test]
    fn a_contact_is_unreadable_on_disk_through_enable_rekey_and_disable() {
        struct Vault;
        impl Drop for Vault {
            fn drop(&mut self) {
                crate::state::ENCRYPTION_KEY.clear(&[]);
                crate::state::set_encryption_enabled(false);
            }
        }
        let (_tmp, _guard) = init_test_db();
        let _vault = Vault;
        let own = crate::db::current_account_dir().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        let friend = SlimProfile {
            id: "npub1friend".into(),
            name: "Satoshi".into(),
            display_name: "Satoshi N".into(),
            nickname: "my dentist".into(),
            about: "about me".into(),
            avatar: "https://example.com/face.png".into(),
            ..Default::default()
        };
        let me = SlimProfile { id: own.clone(), name: "Me".into(), ..Default::default() };
        // Written while unencrypted, as an account that turns encryption on later has them.
        set_profile(&friend).unwrap();
        set_profile(&me).unwrap();

        const K: [u8; 32] = [0x51; 32];
        crate::state::ENCRYPTION_KEY.set(K, &[]);
        crate::state::set_encryption_enabled(true);
        let rekey = |old: &[u8; 32], new: &[u8; 32]| {
            let mut conn = crate::db::get_write_connection_guard_static().unwrap();
            let tx = conn.transaction().unwrap();
            crate::db::at_rest::rekey_columns_in_tx(&tx, old, new).unwrap();
            tx.commit().unwrap();
            crate::db::hide::reload(&crate::db::current_session(), &conn);
        };
        let npubs = || -> String {
            let conn = crate::db::get_db_connection_guard_static().unwrap();
            conn.query_row("SELECT group_concat(npub) FROM profiles", [], |r| r.get(0)).unwrap()
        };
        let reads_back = || {
            let p = stored("npub1friend");
            assert_eq!((p.name.as_str(), p.nickname.as_str(), p.about.as_str()), ("Satoshi", "my dentist", "about me"));
            assert_eq!(p.avatar, "https://example.com/face.png");
        };
        let unreadable = || {
            let cells = on_disk("npub1friend");
            for word in ["Satoshi", "dentist", "about me", "example.com"] {
                assert!(cells.iter().all(|c| !c.contains(word)), "{word} is on disk: {cells:?}");
            }
        };

        // A save under the key seals a contact and leaves our own row readable.
        set_profile(&friend).unwrap();
        set_profile(&me).unwrap();
        unreadable();
        reads_back();
        assert_eq!(on_disk(&own)[0], "Me");

        const K2: [u8; 32] = [0x52; 32];
        rekey(&K, &K2);
        crate::state::ENCRYPTION_KEY.set(K2, &[]);
        assert!(!npubs().contains("npub1friend") && npubs().contains(&own), "{}", npubs());
        unreadable();
        reads_back();
        assert_eq!(on_disk(&own)[0], "Me", "the sweep skips our own row");

        let sealed = on_disk("npub1friend");
        crate::state::ENCRYPTION_KEY.clear(&[]);
        let locked = get_all_profiles().unwrap();
        assert!(locked.iter().all(|p| p.id == own), "a locked store names nobody else");
        assert!(set_profile(&friend).is_err());
        crate::state::ENCRYPTION_KEY.set(K2, &[]);
        assert_eq!(on_disk("npub1friend"), sealed);
    }

    #[test]
    fn a_nickname_list_is_sealed_by_the_save_and_by_the_sweep() {
        use crate::synced_prefs::{load_local_raw, save_local_raw, Pref};
        struct Vault;
        impl Drop for Vault {
            fn drop(&mut self) {
                crate::state::ENCRYPTION_KEY.clear(&[]);
                crate::state::set_encryption_enabled(false);
            }
        }
        let (_tmp, _guard) = init_test_db();
        let _vault = Vault;
        let json = r#"{"npub1friend":"my dentist"}"#;
        let on_disk = || crate::db::get_sql_setting("synced_nicknames_local".into()).unwrap().unwrap();
        save_local_raw(Pref::Nicknames, json).unwrap();
        assert_eq!(on_disk(), json);

        const K: [u8; 32] = [0x53; 32];
        crate::state::ENCRYPTION_KEY.set(K, &[]);
        crate::state::set_encryption_enabled(true);
        {
            let mut conn = crate::db::get_write_connection_guard_static().unwrap();
            let tx = conn.transaction().unwrap();
            crate::db::at_rest::rekey_columns_in_tx(&tx, &K, &K).unwrap();
            tx.commit().unwrap();
        }
        assert!(!on_disk().contains("dentist") && !on_disk().contains("npub1"), "the sweep seals it");
        assert_eq!(load_local_raw(Pref::Nicknames).as_deref(), Some(json));

        save_local_raw(Pref::Nicknames, json).unwrap();
        assert!(!on_disk().contains("dentist"), "a save seals it");
        assert_eq!(load_local_raw(Pref::Nicknames).as_deref(), Some(json));
    }

    #[test]
    fn a_row_written_without_the_column_reads_as_no_consent() {
        let (_tmp, _guard) = init_test_db();
        crate::db::get_write_connection_guard_static()
            .unwrap()
            .execute("INSERT INTO profiles (npub, name) VALUES ('npub1legacyrow', 'old')", [])
            .unwrap();
        assert!(!stored("npub1legacyrow").stream_consent);
    }
}

//! A PIN account opened while locked (a restart, an auto-lock, a push) and then unlocked.
use vector_core::db::{self, at_rest, profiles, settings};
use vector_core::synced_prefs::{load_local_raw, save_local_raw, Pref};
use vector_core::{crypto, notify, state, SlimProfile, VectorCore, STATE};

#[tokio::test(flavor = "multi_thread")]
async fn a_locked_open_costs_nothing_after_unlock() {
    let dir = std::env::temp_dir().join(format!("locked-boot-{}", std::process::id()));
    let npub = || nostr_sdk::prelude::ToBech32::to_bech32(&nostr_sdk::prelude::Keys::generate().public_key()).unwrap();
    let (me, friend) = (npub(), npub());
    let (me, friend) = (me.as_str(), friend.as_str());
    std::fs::create_dir_all(dir.join(me)).unwrap();
    db::set_app_data_dir(dir.clone());
    db::set_current_account(me.into()).unwrap();
    db::init_database(me).unwrap();
    profiles::set_profile(&SlimProfile { id: friend.into(), name: "Friend".into(), nickname: "my dentist".into(), is_blocked: true, ..Default::default() }).unwrap();
    notify::set_mute(friend, -1).unwrap();
    let lists = [Pref::Blocks, Pref::Mutes, Pref::Nicknames, Pref::Notify];
    let doc = format!(r#"{{"v":1,"who":"{friend}"}}"#);
    for p in lists {
        save_local_raw(p, &doc).unwrap();
    }
    let kdf = crypto::Kdf::fresh();
    let key = crypto::derive_key("123456", &kdf).await;
    at_rest::enable(&key, &kdf, "pin", None, None, &|_| {}).unwrap();

    for round in ["restart", "second restart"] {
        VectorCore.swap_session().await;
        state::ENCRYPTION_KEY.clear(&[]);
        db::set_current_account(me.into()).unwrap();
        db::init_database(me).unwrap();
        state::init_encryption_enabled();
        // Locked: what a push-started process and the screens behind the PIN read.
        let locked = profiles::get_all_profiles().unwrap();
        {
            let mut s = STATE.lock().await;
            for p in locked {
                let id = p.id.clone();
                s.insert_or_replace_profile(&id, p.to_profile());
            }
        }
        let _ = (notify::prefs(friend), notify::is_loaded(), lists.map(load_local_raw), settings::get_sql_setting("theme".into()));

        crypto::install_unlocked_key(&key, &kdf).unwrap();
        db::init_database(me).unwrap();
        let loaded = profiles::get_all_profiles().unwrap();
        let mut s = STATE.lock().await;
        s.merge_db_profiles(loaded, me);
        let p = s.get_profile(friend).expect("profile");
        assert_eq!(p.nickname(), "my dentist", "{round}: nickname");
        assert!(p.flags.is_blocked(), "{round}: block");
        drop(s);
        for p in lists {
            assert_eq!(load_local_raw(p).as_deref(), Some(doc.as_str()), "{round}: {p:?}");
        }
        assert!(notify::prefs(friend).mute_until != 0, "{round}: mute");
    }
    let _ = std::fs::remove_dir_all(dir);
}

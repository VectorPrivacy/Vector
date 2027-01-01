//! Unlocks the PIN account in UP_DIR as the app does, running whatever upgrade it owes, then
//! reads it back through the app's own queries.
use vector_core::db;

#[tokio::test(flavor = "multi_thread")]
async fn upgrade_open() {
    let dir = std::path::PathBuf::from(std::env::var("UP_DIR").unwrap());
    let cast: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("cast.json")).unwrap()).unwrap();
    let me = cast["me"].as_str().unwrap();
    db::set_app_data_dir(dir.clone());
    db::set_current_account(me.to_string()).unwrap();
    db::init_database(me).unwrap();
    let kdf = vector_core::crypto::Kdf::of_account().unwrap();
    let key = vector_core::crypto::derive_key("123456", &kdf).await;
    vector_core::crypto::install_unlocked_key(&key, &kdf).unwrap();
    vector_core::state::init_encryption_enabled();
    println!("UPGRADE START");
    let t = std::time::Instant::now();
    db::at_rest::backfill_at_rest().unwrap();
    println!("UPGRADE DONE in {:?}", t.elapsed());
    db::compact::compact_storage().unwrap();

    let profiles = db::profiles::get_all_profiles().unwrap();
    let chats = db::chats::get_all_chats().unwrap();
    for (n, f) in cast["friends"].as_array().unwrap().iter().enumerate() {
        let (npub, hex) = (f["npub"].as_str().unwrap(), f["hex"].as_str().unwrap());
        let p = profiles.iter().find(|p| &*p.id == npub).unwrap_or_else(|| panic!("profile {n} gone"));
        assert_eq!(&*p.name, format!("Friend {n}"));
        assert_eq!(p.is_blocked, n % 7 == 6);
        if n % 3 == 0 {
            assert_eq!(&*p.nickname, format!("Nick {n}"));
        }
        let chat = chats.iter().find(|c| c.id == npub).unwrap_or_else(|| panic!("chat {n} gone"));
        assert_eq!(chat.participants, vec![npub.to_string()]);
        assert_eq!(chat.wallpaper_uploader, npub);
        let lines = db::events::get_system_events_for_chat(npub).unwrap();
        assert_eq!(lines.len(), 1, "system line {n}");
        assert!(lines[0].content.contains(&format!("Friend {n}")), "{}", lines[0].content);
        if n % 4 == 0 {
            assert_eq!(db::get_sql_setting(format!("self_destruct:{npub}")).unwrap().as_deref(), Some("3600"), "timer {n}");
            assert!(db::get_sql_setting(format!("dm_pins:{npub}")).unwrap().is_some(), "pins {n}");
            assert!(db::bots::get_bot_manifest(hex).unwrap().is_some(), "manifest {n}");
        }
        let chat_id = db::id_cache::get_chat_id_by_identifier(npub).unwrap();
        println!("COUNT {n} {}", db::events::get_chat_message_count(chat_id).unwrap());
    }
    println!("profiles {} chats {}", profiles.len(), chats.len());
    db::close_database();
}

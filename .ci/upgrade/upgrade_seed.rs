//! Builds an account the way a released build leaves it. UP_DIR names the data folder,
//! UP_STEP is `seed` or `enable`.
use nostr_sdk::prelude::*;
use vector_core::community::transport::{PlaneFetch, Query, Transport};
use vector_core::community::v2::service;
use vector_core::chat::{ChatMetadata, ChatType};
use vector_core::db::{self, chats::SlimChatDB};
use vector_core::{Attachment, Message, Reaction, SlimProfile};

const PIN: &str = "123456";

/// A relay that keeps what it is sent, so a real Community can be founded offline.
#[derive(Default)]
struct Shelf(std::sync::Mutex<Vec<Event>>);

#[async_trait::async_trait]
impl Transport for Shelf {
    async fn publish(&self, event: &Event, _: &[String]) -> Result<(), String> {
        self.0.lock().unwrap().push(event.clone());
        Ok(())
    }
    async fn fetch(&self, _: &Query, _: &[String]) -> Result<Vec<Event>, String> {
        Ok(Vec::new())
    }
    async fn fetch_plane(&self, _: &Keys, _: &Query, _: &[String]) -> Result<PlaneFetch, String> {
        Err("offline".into())
    }
    async fn publish_durable(&self, event: &Event, relays: &[String]) -> Result<(), String> {
        self.publish(event, relays).await
    }
}

fn open() -> (std::path::PathBuf, serde_json::Value) {
    let dir = std::path::PathBuf::from(std::env::var("UP_DIR").unwrap());
    let cast: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("cast.json")).unwrap()).unwrap();
    let me = cast["me"].as_str().unwrap();
    std::fs::create_dir_all(dir.join(me)).unwrap();
    db::set_app_data_dir(dir.clone());
    db::set_current_account(me.to_string()).unwrap();
    db::init_database(me).unwrap();
    (dir, cast)
}

#[tokio::test(flavor = "multi_thread")]
async fn upgrade_seed() {
    let (_dir, cast) = open();
    let me = cast["me"].as_str().unwrap().to_string();
    match std::env::var("UP_STEP").unwrap().as_str() {
        "community" => {
            let keys = Keys::new(SecretKey::parse(cast["nsec"].as_str().unwrap()).unwrap());
            vector_core::state::MY_SECRET_KEY.store_from_keys(&keys, &[]);
            vector_core::state::set_my_public_key(keys.public_key());
            let shelf = Shelf::default();
            for name in ["Bell Ringers", "Night Shift"] {
                let c = service::create_community(&shelf, name, vec!["wss://r.invalid".into()], Some(format!("about {name}"))).await.unwrap();
                let side = service::create_private_channel(&shelf, &c, "officers").await.unwrap();
                let c = db::community::load_community_v2(c.id()).unwrap().unwrap();
                service::send_message(&shelf, &c, &side, &format!("welcome to {name}")).await.unwrap();
            }
        }
        "enable" => {
            db::settings::set_pkey(cast["nsec"].as_str().unwrap()).unwrap();
            let kdf = vector_core::crypto::Kdf::fresh();
            let key = vector_core::crypto::derive_key(PIN, &kdf).await;
            std::fs::write(_dir.join("key.hex"), key.iter().map(|b| format!("{b:02x}")).collect::<String>()).unwrap();
            db::at_rest::enable(&key, &kdf, "pin", None, None, &|_| {}).unwrap();
        }
        _ => {
            let friends: Vec<(String, String)> = cast["friends"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| (f["npub"].as_str().unwrap().into(), f["hex"].as_str().unwrap().into()))
                .collect();
            let per_chat: u64 = std::env::var("UP_PER_CHAT").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
            db::profiles::set_profile(&SlimProfile { id: me.as_str().into(), name: "Myself".into(), ..Default::default() }).unwrap();
            for (n, (npub, hex)) in friends.iter().enumerate() {
                db::profiles::set_profile(&SlimProfile {
                    id: npub.as_str().into(),
                    name: format!("Friend {n}").into(),
                    nickname: if n % 3 == 0 { format!("Nick {n}").into() } else { "".into() },
                    about: format!("about {n}").into(),
                    avatar: format!("https://example.invalid/{n}.png").into(),
                    is_blocked: n % 7 == 6,
                    ..Default::default()
                })
                .unwrap();
                db::chats::save_slim_chat(&SlimChatDB {
                    id: npub.clone(),
                    chat_type: ChatType::DirectMessage,
                    participants: vec![npub.clone()],
                    last_read: String::new(),
                    unread_from: String::new(),
                    created_at: 1_700_000_000 + n as u64,
                    metadata: ChatMetadata::default(),
                    muted: false,
                    wallpaper_path: String::new(),
                    wallpaper_ts: 5,
                    wallpaper_blur: 1,
                    wallpaper_dim: 40,
                    wallpaper_url: "https://example.invalid/w.jpg".into(),
                    wallpaper_uploader: npub.clone(),
                    replied: false,
                })
                .unwrap();
                let mut prev = String::new();
                for i in 0..per_chat {
                    let id = format!("{:032x}{:032x}", n + 1, i + 1);
                    let mine = i % 2 == 0;
                    let mut msg = Message {
                        id: id.clone(),
                        content: if i % 11 == 0 { format!("hey @{npub} meet @{}", friends[(n + 1) % friends.len()].0) } else { format!("message {i} to friend {n}") },
                        replied_to: if i % 5 == 4 { prev.clone() } else { String::new() },
                        npub: Some(if mine { me.clone() } else { npub.clone() }),
                        mine,
                        at: 1_700_000_000_000 + (n as u64 * 1_000_000) + i * 1000,
                        ..Default::default()
                    };
                    if i % 9 == 0 {
                        msg.reactions.push(Reaction { id: format!("{:032x}{:032x}", n + 1000, i), reference_id: id.clone(), author_id: npub.clone(), emoji: "👍".into(), emoji_url: None });
                    }
                    if i % 13 == 0 {
                        msg.attachments.push(Attachment { id: format!("{:032x}{:032x}", n + 2000, i), key: "11".repeat(32), nonce: "22".repeat(16), extension: "jpg".into(), name: format!("holiday {n}-{i}.jpg"), url: "https://example.invalid/f".into(), size: 1234, ..Default::default() });
                    }
                    db::events::save_message(npub, &msg).await.unwrap();
                    prev = id;
                }
                db::events::save_system_event_by_id(&format!("{:032x}{:032x}", n + 3000, 1), npub, vector_core::stored_event::SystemEventType::WallpaperChanged, npub, Some(&format!("Friend {n}"))).await.unwrap();
                if n % 4 == 0 {
                    vector_core::notify::set_mute(npub, -1).unwrap();
                    db::settings::set_sql_setting(format!("self_destruct:{npub}"), "3600".into()).unwrap();
                    db::settings::set_sql_setting(format!("dm_pins:{npub}"), format!("[\"{prev}\"]")).unwrap();
                    db::settings::set_sql_setting(format!("history_read:{npub}"), "[]".into()).unwrap();
                    db::bots::upsert_bot_manifest(hex, "{\"commands\":[]}", 7).unwrap();
                }
            }
        }
    }
}

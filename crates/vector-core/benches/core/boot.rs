//! What a launch reads before the first paint: `backend::sync::load`, stage by stage, on a sealed
//! account of `VECTOR_BENCH_PROFILES` profiles, 200 chats and 100,000 messages.
//!
//! The account is built once per process, under `VECTOR_BENCH_DB` when set so later runs read it.

use std::hint::black_box;
use std::time::Instant;

const CHATS: usize = 200;
const PER_CHAT: usize = 500;
const ROUNDS: usize = 15;
const KEY: [u8; 32] = [0x55; 32];

fn npub(i: usize) -> String {
    format!("npub1{:q>58}", i)
}

fn profiles() -> usize {
    std::env::var("VECTOR_BENCH_PROFILES").ok().and_then(|v| v.parse().ok()).unwrap_or(4_000)
}

async fn setup() {
    let root = std::env::var("VECTOR_BENCH_DB")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| Box::leak(Box::new(tempfile::tempdir().expect("tempdir"))).path().to_path_buf());
    let me = format!("npub1{}", "p".repeat(58));
    let fresh = !root.join(&me).exists();
    crate::open_account(&root, &me);
    vector_core::state::ENCRYPTION_KEY.set(KEY, &[]);
    vector_core::state::set_encryption_enabled(true);
    if !fresh {
        return;
    }
    let t = Instant::now();
    let avatars = root.join("avatars");
    std::fs::create_dir_all(&avatars).expect("avatars");
    for i in 0..profiles() {
        // A third have a picture cached, as a real account's rows do.
        let cached = if i % 3 == 0 {
            let path = avatars.join(format!("{i:06}.webp"));
            std::fs::write(&path, [0u8; 16]).expect("avatar");
            path.to_string_lossy().into_owned()
        } else {
            String::new()
        };
        let profile = vector_core::SlimProfile {
            id: npub(i),
            name: format!("person {i}"),
            display_name: format!("Person Number {i}"),
            avatar: format!("https://media.example.com/{i:064x}.jpg"),
            banner: if i % 2 == 0 { format!("https://media.example.com/{i:064x}-banner.jpg") } else { String::new() },
            about: "Building things on Nostr. Coffee, bikes and late nights.".to_string(),
            nip05: format!("person{i}@vectorapp.io"),
            lud16: format!("person{i}@wallet.example.com"),
            avatar_cached: cached,
            last_updated: 1_700_000_000,
            ..Default::default()
        };
        vector_core::db::profiles::set_profile(&profile).expect("profile");
    }
    let text = "hey! are we still on for tomorrow? I'll bring the snacks, and the tickets are on me this time";
    for c in 0..CHATS {
        let chat = npub(c);
        vector_core::db::id_cache::get_or_create_chat_id(&chat).expect("chat");
        let msgs: Vec<vector_core::Message> = (0..PER_CHAT)
            .map(|n| vector_core::Message {
                id: format!("{:016x}{:048x}", c, n),
                content: format!("{text} #{n}"),
                at: 1_700_000_000_000 + (n as u64) * 60_000 + c as u64,
                mine: n % 3 == 0,
                npub: Some(chat.clone()),
                ..Default::default()
            })
            .collect();
        let refs: Vec<&vector_core::Message> = msgs.iter().collect();
        vector_core::db::events::save_messages_batch(&chat, &refs).await.expect("save");
    }
    println!("built {} profiles, {CHATS} chats, {} messages in {:?}", profiles(), CHATS * PER_CHAT, t.elapsed());
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

pub fn account_load() {
    crate::multi_thread().block_on(async {
        setup().await;
        let mut rows: [(&str, Vec<f64>); 6] =
            [("open the database", Vec::new()), ("profiles", Vec::new()), ("last message per chat", Vec::new()), ("chats", Vec::new()), ("merge + copy for the UI", Vec::new()), ("total", Vec::new())];
        let me = vector_core::db::get_current_account().unwrap();
        for round in 0..ROUNDS + 2 {
            *vector_core::STATE.lock().await = Default::default();
            let mut times = [0f64; 6];
            vector_core::db::close_database();
            let total = Instant::now();
            let t = Instant::now();
            vector_core::db::set_current_account(me.clone()).unwrap();
            vector_core::db::init_database(&me).unwrap();
            vector_core::db::compact::compact_storage().unwrap();
            times[5] = t.elapsed().as_secs_f64() * 1e3;
            vector_core::state::ENCRYPTION_KEY.set(KEY, &[]);
            vector_core::state::set_encryption_enabled(true);
            let t = Instant::now();
            let profiles = vector_core::db::profiles::get_all_profiles().unwrap();
            times[0] = t.elapsed().as_secs_f64() * 1e3;
            let t = Instant::now();
            let mut last = vector_core::db::events::get_all_chats_last_messages().await.unwrap();
            times[1] = t.elapsed().as_secs_f64() * 1e3;
            let t = Instant::now();
            let chats = vector_core::db::chats::get_all_chats().unwrap();
            times[2] = t.elapsed().as_secs_f64() * 1e3;
            let t = Instant::now();
            let mut state = vector_core::STATE.lock().await;
            state.merge_db_profiles(profiles, &me);
            for slim in chats {
                let mut chat = slim.to_chat(&mut state.interner);
                let id = chat.id().to_string();
                for message in last.remove(&id).unwrap_or_default() {
                    chat.internal_add_message(message, &mut state.interner);
                }
                state.chats.push(chat);
            }
            state.chats.sort_by_key(|c| std::cmp::Reverse(c.last_message_time()));
            let ui_chats: Vec<_> = state.chats.iter().map(|c| c.to_serializable(&state.interner)).collect();
            let ui_profiles: Vec<_> = state.profiles.iter().map(|p| vector_core::SlimProfile::from_profile(p, &state.interner)).collect();
            black_box((ui_chats, ui_profiles));
            drop(state);
            times[3] = t.elapsed().as_secs_f64() * 1e3;
            times[4] = total.elapsed().as_secs_f64() * 1e3;
            if round >= 2 {
                let times = [times[5], times[0], times[1], times[2], times[3], times[4]];
                for (row, t) in rows.iter_mut().zip(times) {
                    row.1.push(t);
                }
            }
        }
        for (name, t) in rows {
            println!("{name:<28} {:>8.2} ms", median(t));
        }
    });
}

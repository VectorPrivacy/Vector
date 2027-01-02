//! Threads in a text Channel: comments under an ordinary message.

use super::*;
use crate::community::forum::{comment_notice, CommentNotice};

fn held(community: &CommunityV2) -> CommunityV2 {
    crate::db::community::load_community_v2(community.id()).unwrap().unwrap()
}

async fn ingest(relay: &MemoryRelay, community: &CommunityV2, ch: &ChannelId) {
    use crate::community::v2::inbound as inb;
    let page = fetch_channel(relay, community, ch, 100).await.unwrap();
    let chat = crate::simd::hex::bytes_to_hex_32(&ch.0);
    let me = crate::state::my_public_key().unwrap();
    let stored = crate::db::events::existing_event_ids(&inb::page_event_ids(page.iter().map(|f| &f.event))).unwrap_or_default();
    let mut outcomes = Vec::new();
    for f in &page {
        inb::hydrate_target(&f.event, &chat).await;
        let mut st = crate::state::STATE.lock().await;
        outcomes.extend(inb::apply_page_event_to_state(&mut st, &f.event, &chat, &me, &stored));
    }
    inb::persist_chat_page(&chat, &outcomes, &crate::db::current_session()).await;
}

async fn say(bed: &TestBed, c: &CommunityV2, ch: &ChannelId, text: &str) -> String {
    send_chat_message(&bed.relay, &held(c), ch, text, None, &[], vec![]).await.unwrap()
}

async fn reply(bed: &TestBed, c: &CommunityV2, ch: &ChannelId, root: &str, parent: Option<&str>, text: &str) -> Result<String, String> {
    try_send_comment_at(&bed.relay, &held(c), ch, root, parent, text, &[], vec![], next_send_ms()).await.map_err(|u| u.error)
}

#[tokio::test]
async fn a_thread_hangs_from_a_message_without_badging_its_channel() {
    let (bed, owner, member) = TestBed::new();
    bed.swap_to(&owner);
    let community = create_community(&bed.relay, "Threads", bed.relays.clone(), None).await.unwrap();
    let general = community.channels[0].id;
    let chat = crate::simd::hex::bytes_to_hex_32(&general.0);
    send_direct_invite(&bed.relay, &held(&community), &member.keys.public_key(), None, None).await.unwrap();
    let root = say(&bed, &community, &general, "who's in?").await;

    bed.swap_to(&member);
    accept_direct_invite(&bed.relay, &fetch_direct_invite(&bed.relay, &bed.relays, &member.keys.public_key()).await).await.unwrap();
    follow_control(&bed.relay, &held(&community)).await.unwrap();
    ingest(&bed.relay, &held(&community), &general).await;
    let first = reply(&bed, &community, &general, &root, None, "me").await.unwrap();
    let nested = reply(&bed, &community, &general, &root, Some(&first), "and a friend").await.unwrap();
    assert!(reply(&bed, &community, &general, &first, None, "no threads in threads").await.is_err());

    bed.swap_to(&owner);
    ingest(&bed.relay, &held(&community), &general).await;
    let threads = crate::db::threads::channel_threads(&chat).unwrap();
    assert_eq!(threads.len(), 1);
    let t = &threads[0];
    assert_eq!((t.id.as_str(), t.title.as_str(), t.comments, t.unread, t.joined), (root.as_str(), "", 2, true, true));
    assert!(crate::db::threads::forum_posts(&chat).unwrap().is_empty(), "no Forum post among them");
    let held_replies = crate::db::threads::thread_messages(&chat, &root).await.unwrap();
    assert_eq!(held_replies.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), [first.as_str(), nested.as_str()]);
    assert_eq!(held_replies[1].replied_to, first);
    let notice = comment_notice(&chat, &held_replies[0]);
    assert_eq!(notice, Some(CommentNotice::Ping), "on my message");
    assert_eq!(crate::db::events::unread_count_for_chat(&chat).await.unwrap(), 0, "read in the thread, not the channel");
    assert_eq!(crate::db::events::unread_counts().await.unwrap().get(&chat), None);

    crate::community::forum::mark_post_read(&root, t.last_at);
    assert!(!crate::db::threads::channel_threads(&chat).unwrap()[0].unread);
}

#[tokio::test]
async fn replies_in_my_threads_stay_unread_until_the_thread_itself_is_read() {
    use crate::community::forum::{mark_post_read, set_post_follow};
    use crate::db::threads::{channel_threads, unread_threads};
    let unread = |chat: &str| {
        let all: Vec<String> = unread_threads().unwrap().into_iter().filter(|t| t.channel == chat).map(|t| t.root).collect();
        // The channel's own list says the same of every thread this account is in.
        let mut listed: Vec<String> = channel_threads(chat).unwrap().into_iter().filter(|p| p.unread && p.joined && p.follow != Some(false)).map(|p| p.id).collect();
        listed.sort();
        let mut sorted = all.clone();
        sorted.sort();
        assert_eq!(sorted, listed);
        sorted
    };
    let (bed, owner, member) = TestBed::new();
    bed.swap_to(&owner);
    let community = create_community(&bed.relay, "threads", bed.relays.clone(), None).await.unwrap();
    let general = community.channels[0].id;
    let chat = crate::simd::hex::bytes_to_hex_32(&general.0);
    send_direct_invite(&bed.relay, &held(&community), &member.keys.public_key(), None, None).await.unwrap();
    let root = say(&bed, &community, &general, "root").await;

    bed.swap_to(&member);
    accept_direct_invite(&bed.relay, &fetch_direct_invite(&bed.relay, &bed.relays, &member.keys.public_key()).await).await.unwrap();
    follow_control(&bed.relay, &held(&community)).await.unwrap();
    ingest(&bed.relay, &held(&community), &general).await;
    let lone = say(&bed, &community, &general, "lone").await;
    reply(&bed, &community, &general, &root, None, "me").await.unwrap();
    reply(&bed, &community, &general, &lone, None, "me").await.unwrap();
    assert!(unread(&chat).is_empty(), "my own replies are no news");

    bed.swap_to(&owner);
    ingest(&bed.relay, &held(&community), &general).await;
    assert_eq!(unread(&chat), [root.clone()], "mine, not the thread I never joined");
    let at = channel_threads(&chat).unwrap().iter().find(|t| t.id == root).unwrap().last_at;

    crate::read_sync::local_read(&chat, at / 1000 + 5);
    assert_eq!(unread(&chat), [root.clone()], "reading the channel shows no thread's replies");

    let npub = nostr_sdk::prelude::ToBech32::to_bech32(&member.keys.public_key()).unwrap();
    let mute = |on: bool| {
        let conn = crate::db::get_write_connection_guard_static().unwrap();
        conn.execute("INSERT OR IGNORE INTO chats (chat_identifier, chat_type, participants, created_at) VALUES (?1, 0, '', 1000)", [&npub]).unwrap();
        conn.execute("UPDATE chats SET muted = ?2 WHERE chat_identifier = ?1", rusqlite::params![npub, on]).unwrap();
    };
    mute(true);
    assert!(unread(&chat).is_empty(), "a muted person's replies are no news");
    mute(false);
    set_post_follow(&root, Some(false)).unwrap();
    assert!(unread(&chat).is_empty(), "a muted thread is quiet");
    set_post_follow(&root, None).unwrap();
    assert_eq!(unread(&chat), [root.clone()]);

    // Another device of this account read the thread: its marker arrives over the relays.
    let mut sibling = crate::read_sync::Marks::default();
    sibling.join_one(crate::read_sync::key_of(&root), crate::read_sync::Mark { read: (at / 1000) as u32, read_at: (at / 1000) as u32, ..Default::default() });
    assert!(crate::read_sync::adopt(&sibling.encode(), true, || Ok(())).unwrap());
    assert!(unread(&chat).is_empty(), "read there, read here");
    assert!(crate::read_sync::take_landed().iter().any(|(k, _)| *k == crate::read_sync::key_of(&root)), "and the client hears of it");

    // Read here, the marker is what goes out to the others.
    mark_post_read(&root, at + 60_000);
    assert!(crate::read_sync::pending());
}

/// A thread sealed by Armada's own `buildConcordCommentTags` and `wrapSeal`, under the channel
/// secret `[7; 32]`, id `[9; 32]`, epoch 0.
#[tokio::test]
async fn a_thread_armada_wrote_reads_as_a_thread_here() {
    use crate::community::v2::{chat, derive, inbound as inb};
    #[derive(serde::Deserialize)]
    struct Armada {
        ids: [String; 3],
        wraps: Vec<serde_json::Value>,
    }
    let armada: Armada = serde_json::from_str(include_str!("armada_thread.json")).unwrap();
    let (bed, owner, _) = TestBed::new();
    bed.swap_to(&owner);
    let channel = ChannelId([9; 32]);
    let group = derive::channel_group_key(&[7; 32], &channel, Epoch(0));
    let cid = crate::simd::hex::bytes_to_hex_32(&channel.0);
    let me = crate::state::my_public_key().unwrap();
    for wrap in &armada.wraps {
        let wrap = crate::event_json::event(&wrap.to_string()).unwrap();
        let ev = chat::open_chat_event(&wrap, &group, &channel, Epoch(0)).unwrap();
        assert!(inb::persist_chat_event(&ev, &cid, &me).await.is_some());
    }

    let [root, first, nested] = &armada.ids;
    let threads = crate::db::threads::channel_threads(&cid).unwrap();
    assert_eq!(threads.len(), 1);
    assert_eq!((threads[0].id.as_str(), threads[0].comments), (root.as_str(), 2));
    let replies = crate::db::threads::thread_messages(&cid, root).await.unwrap();
    assert_eq!(replies.iter().map(|m| (m.id.as_str(), m.replied_to.as_str())).collect::<Vec<_>>(), [(first.as_str(), root.as_str()), (nested.as_str(), first.as_str())]);
    assert!(replies.iter().all(|m| m.thread.as_deref() == Some(root.as_str())));
}

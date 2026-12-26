//! Mini App shared state on a Channel (CORD-XDC): what each device reads back across rotations,
//! history, bans and permissions.

use super::*;
use crate::db::xdc_state as store;
use crate::xdc_state::instance::{write_local, Log};
use crate::xdc_state::Update;

fn topic() -> String {
    crate::webxdc::mint_topic_id(&"ab".repeat(32), &"cd".repeat(32))
}

fn update(uid: &str, ms: u64) -> Update {
    Update { uid: uid.into(), ms, payload: serde_json::json!({ "move": uid }), info: None, href: None, document: None, summary: None, notify: None }
}

fn held(community: &CommunityV2) -> CommunityV2 {
    crate::db::community::load_community_v2(community.id()).unwrap().unwrap()
}

/// Make a move as whoever is acting, on the Channel as this device now holds it.
async fn play(relay: &MemoryRelay, community: &CommunityV2, ch: &ChannelId, topic: &str, uid: &str, ms: u64) {
    let me = crate::state::my_public_key().unwrap();
    write_local(topic, &me.to_hex(), &update(uid, ms)).unwrap();
    let log = Log::channel(community, ch, topic).unwrap();
    let signer = crate::signer::active_signer().unwrap();
    assert_eq!(log.push(relay, &signer, me, now_ms(), None).await.unwrap(), 1);
}

/// What a fresh device reads, in serial order.
async fn fresh_read(relay: &MemoryRelay, community: &CommunityV2, ch: &ChannelId, topic: &str) -> Vec<String> {
    store::purge(topic).unwrap();
    let log = Log::channel(community, ch, topic).unwrap();
    log.pull(relay).await.unwrap().into_iter().map(|s| s.update.uid).collect()
}

async fn rotate(relay: &MemoryRelay, community: &CommunityV2, ch: &ChannelId) -> Epoch {
    let cid = crate::simd::hex::bytes_to_hex_32(&community.id().0);
    let roster = crate::db::community::get_community_roles(&cid).unwrap();
    rekey_channel_excluding(relay, &held(community), ch, &roster, &[], &[]).await.unwrap();
    held(community).channel(ch).unwrap().epoch
}

#[tokio::test]
async fn a_rotation_mid_game_loses_nothing_and_a_late_first_read_numbers_by_time() {
    let (bed, _owner, _x, community) = v2_bed_with_admin("Game").await;
    let ch = create_private_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let t = topic();
    play(&bed.relay, &held(&community), &ch, &t, "a", 1_000).await;
    let first = held(&community).channel(&ch).unwrap().epoch;
    let next = rotate(&bed.relay, &community, &ch).await;
    assert!(next > first);
    play(&bed.relay, &held(&community), &ch, &t, "b", 2_000).await;
    let log = Log::channel(&held(&community), &ch, &t).unwrap();
    assert_eq!(log.planes.len(), 2, "one plane per epoch held");
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["a", "b"]);
    let again = Log::channel(&held(&community), &ch, &t).unwrap().pull(&bed.relay).await.unwrap();
    assert!(again.is_empty(), "a second pull reads nothing twice");
}

#[tokio::test]
async fn a_writer_lagging_an_epoch_behind_is_still_read() {
    let (bed, _owner, _x, community) = v2_bed_with_admin("Lag").await;
    let ch = create_private_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let t = topic();
    let stale = held(&community);
    rotate(&bed.relay, &community, &ch).await;
    play(&bed.relay, &stale, &ch, &t, "late", 1_000).await;
    play(&bed.relay, &held(&community), &ch, &t, "now", 2_000).await;
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["late", "now"]);
}

/// Leave this device holding `ch` as a newcomer would: only the current epoch's key, plus a
/// history view of each earlier epoch when `history`.
fn as_newcomer(community: &CommunityV2, ch: &ChannelId, history: bool) {
    let cid = crate::simd::hex::bytes_to_hex_32(&community.id().0);
    let chan = crate::simd::hex::bytes_to_hex_32(&ch.0);
    let now = held(community).channel(ch).unwrap().epoch;
    let past: Vec<(Epoch, [u8; 32])> = crate::db::community::held_epoch_keys(&cid, &chan).unwrap().into_iter().filter(|(e, _)| *e < now).collect();
    assert!(!past.is_empty());
    crate::db::get_write_connection_guard_static()
        .unwrap()
        .execute("DELETE FROM community_epoch_keys WHERE community_id = ?1 AND scope_id = ?2 AND epoch < ?3", rusqlite::params![cid, chan, now.0 as i64])
        .unwrap();
    if history {
        for (e, secret) in past {
            let view = rekey::HistoryView::of(&channel_group_key(&secret, ch, e));
            crate::db::community::store_history_view(&cid, &chan, e.0, &view).unwrap();
        }
    }
}

#[tokio::test]
async fn a_newcomer_with_view_history_reads_the_whole_game() {
    let (bed, _owner, _x, community) = v2_bed_with_admin("Saga").await;
    let ch = create_private_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let t = topic();
    play(&bed.relay, &held(&community), &ch, &t, "a", 1_000).await;
    rotate(&bed.relay, &community, &ch).await;
    play(&bed.relay, &held(&community), &ch, &t, "b", 2_000).await;
    rotate(&bed.relay, &community, &ch).await;
    play(&bed.relay, &held(&community), &ch, &t, "c", 3_000).await;
    as_newcomer(&community, &ch, true);
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["a", "b", "c"]);
}

#[tokio::test]
async fn a_newcomer_without_view_history_starts_where_access_did() {
    let (bed, _owner, _x, community) = v2_bed_with_admin("Closed").await;
    let ch = create_private_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let t = topic();
    play(&bed.relay, &held(&community), &ch, &t, "a", 1_000).await;
    rotate(&bed.relay, &community, &ch).await;
    play(&bed.relay, &held(&community), &ch, &t, "b", 2_000).await;
    as_newcomer(&community, &ch, false);
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["b"]);
}

#[tokio::test]
async fn a_banned_players_moves_are_dropped_and_a_departed_ones_kept() {
    let (bed, owner, x, community) = v2_bed_with_admin("Bans").await;
    let ch = create_public_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let t = topic();
    play(&bed.relay, &held(&community), &ch, &t, "owner", 1_000).await;
    act_as(&x);
    play(&bed.relay, &held(&community), &ch, &t, "x", 2_000).await;
    let k = Keys::generate();
    act_as(&k);
    play(&bed.relay, &held(&community), &ch, &t, "kicked", 3_000).await;
    act_as(&owner.keys);
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["owner", "x", "kicked"]);
    set_members_banned(&bed.relay, community.id(), &[x.public_key()], true).await.unwrap();
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["owner", "kicked"], "a ban drops their moves; leaving never does");
}

#[tokio::test]
async fn a_member_without_add_reactions_cannot_write_the_game() {
    use crate::community::roles::OverwriteTarget;
    let (bed, owner, x, community) = v2_bed_with_admin("Rights").await;
    let ch = create_public_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let t = topic();
    set_overwrite(&bed.relay, &held(&community), ch.0, OverwriteTarget::Member(x.public_key().to_hex()), 0, Permissions::ADD_REACTIONS).await.unwrap();
    follow_control(&bed.relay, &held(&community)).await.unwrap();
    act_as(&x);
    play(&bed.relay, &held(&community), &ch, &t, "x", 1_000).await;
    act_as(&owner.keys);
    play(&bed.relay, &held(&community), &ch, &t, "owner", 2_000).await;
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["owner"]);
}

#[tokio::test]
async fn an_instance_in_another_channel_or_topic_reads_nothing_of_this_one() {
    let (bed, _owner, _x, community) = v2_bed_with_admin("Apart").await;
    let a = create_public_channel(&bed.relay, &held(&community), "a").await.unwrap();
    let b = create_public_channel(&bed.relay, &held(&community), "b").await.unwrap();
    let t = topic();
    play(&bed.relay, &held(&community), &a, &t, "a1", 1_000).await;
    assert!(fresh_read(&bed.relay, &held(&community), &b, &t).await.is_empty());
    assert!(fresh_read(&bed.relay, &held(&community), &a, &topic()).await.is_empty());
}

fn info(uid: &str, text: &str, href: Option<&str>) -> crate::xdc_state::ChatFields {
    crate::xdc_state::ChatFields { uid: uid.into(), ms: now_ms(), info: Some(text.into()), href: href.map(Into::into), ..Default::default() }
}

/// The Channel's messages as STATE holds them: (content, is info line).
async fn lines(ch: &ChannelId) -> Vec<(String, bool)> {
    let st = crate::state::STATE.lock().await;
    let chat = st.get_chat(&crate::simd::hex::bytes_to_hex_32(&ch.0)).unwrap();
    chat.messages.iter().map(|m| (m.to_message(&st.interner).content, m.xdc_info().is_some())).collect()
}

#[tokio::test]
async fn info_lines_collapse_like_delta_chat_and_the_card_keeps_the_newest_summary() {
    let (bed, _owner, _x, community) = v2_bed_with_admin("Info").await;
    let ch = create_public_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let t = topic();
    let app = send_chat_message(&bed.relay, &held(&community), &ch, "app", None, &[], vec![]).await.unwrap();
    let send = |updates: Vec<crate::xdc_state::ChatFields>| {
        let (relay, c, t, app) = (&bed.relay, held(&community), t.clone(), app.clone());
        async move {
            let body = crate::xdc_state::InfoBody { topic: t, updates };
            send_xdc_info(relay, &c, &ch, &app, &body, None).await.unwrap();
        }
    };
    send(vec![info("1", "Alice moved", None)]).await;
    send(vec![info("2", "Alice moved again", None)]).await;
    assert_eq!(lines(&ch).await, [("app".to_string(), false), ("Alice moved again".to_string(), true)], "the same author's line is rewritten");
    send(vec![info("3", "Open the board", Some("#board"))]).await;
    assert_eq!(lines(&ch).await.len(), 3, "an href always adds a line");
    send_chat_message(&bed.relay, &held(&community), &ch, "chat", None, &[], vec![]).await.unwrap();
    send(vec![info("4", "Alice moved", None)]).await;
    assert_eq!(lines(&ch).await.len(), 5, "a message between them starts a new line");
    let mut s = info("5", "x", None);
    s.info = None;
    s.summary = Some("Round 3".into());
    s.ms = 10;
    send(vec![s.clone()]).await;
    let mut older = s.clone();
    older.uid = "6".into();
    older.summary = Some("Round 1".into());
    older.ms = 5;
    send(vec![older]).await;
    let card = store::instance(&t).unwrap().unwrap();
    assert_eq!(card.summary.as_deref(), Some("Round 3"));
    assert_eq!(card.message_id, app);
    assert_eq!(lines(&ch).await.len(), 5, "a summary alone adds no line");
}

#[tokio::test]
async fn our_own_info_line_reaches_the_ui_as_it_is_sent() {
    struct Heard(std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>);
    impl crate::traits::EventEmitter for Heard {
        fn emit(&self, event: &str, payload: serde_json::Value) {
            if let Some(text) = payload["message"]["content"].as_str() {
                self.0.lock().unwrap().push((event.to_string(), text.to_string()));
            }
        }
    }
    let (bed, _owner, _x, community) = v2_bed_with_admin("Heard").await;
    let ch = create_public_channel(&bed.relay, &held(&community), "table").await.unwrap();
    let app = send_chat_message(&bed.relay, &held(&community), &ch, "app", None, &[], vec![]).await.unwrap();
    let heard = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    crate::traits::set_event_emitter(Box::new(Heard(heard.clone())));
    let t = topic();
    for (uid, text) in [("1", "rode Coast"), ("2", "rode Coast faster")] {
        let body = crate::xdc_state::InfoBody { topic: t.clone(), updates: vec![info(uid, text, None)] };
        send_xdc_info(&bed.relay, &held(&community), &ch, &app, &body, None).await.unwrap();
    }
    let heard = heard.lock().unwrap().clone();
    assert!(heard.contains(&("message_new".into(), "rode Coast".into())), "{heard:?}");
    assert!(heard.contains(&("message_update".into(), "rode Coast faster".into())), "{heard:?}");
}

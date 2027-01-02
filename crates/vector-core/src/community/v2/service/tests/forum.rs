//! Forum Channels: titled posts, comments by Send Messages in Threads, post states and locks,
//! and comments in restricted and Locked Forums.

use super::*;
use crate::community::forum::{ForumSettings, ForumTag, PostStateChange};
use crate::community::roles::OverwriteTarget;

fn held(community: &CommunityV2) -> CommunityV2 {
    crate::db::community::load_community_v2(community.id()).unwrap().unwrap()
}

fn tag(id: &str, moderated: bool) -> ForumTag {
    ForumTag { id: id.into(), name: id.into(), emoji: None, moderated }
}

/// An owner and a plain member of a community whose #general is a Forum, both having read it so.
async fn forum_bed(name: &str) -> (TestBed, Actor, Actor, CommunityV2, ChannelId) {
    let (bed, owner, member) = TestBed::new();
    bed.swap_to(&owner);
    let community = create_community(&bed.relay, name, bed.relays.clone(), None).await.unwrap();
    activate_roles_v2(&bed.relay, &community, crate::community::v2::roles::EVERYONE_DEFAULT).await.unwrap();
    follow_control(&bed.relay, &community).await.unwrap();
    let general = community.channels[0].id;
    edit_channel_details(&bed.relay, &held(&community), &general, "general", None, super::super::super::community::ChannelView::Forum).await.unwrap();
    let role = create_role_v2(&bed.relay, &held(&community), "Member", 0, 0).await.unwrap();
    set_member_roles(&bed.relay, &held(&community), &member.keys.public_key(), vec![role]).await.unwrap();
    send_direct_invite(&bed.relay, &held(&community), &member.keys.public_key(), None, None).await.unwrap();
    bed.swap_to(&member);
    accept_direct_invite(&bed.relay, &fetch_direct_invite(&bed.relay, &bed.relays, &member.keys.public_key()).await).await.unwrap();
    follow_control(&bed.relay, &held(&community)).await.unwrap();
    bed.swap_to(&owner);
    let community = held(&community);
    (bed, owner, member, community, general)
}

/// Become `actor` and read the community's latest Control and writer keys.
async fn read_as(bed: &TestBed, actor: &Actor, community: &CommunityV2) {
    bed.swap_to(actor);
    follow_control(&bed.relay, &held(community)).await.unwrap();
    collect_writers(&bed.relay, &held(community)).await.unwrap();
}

async fn post(bed: &TestBed, c: &CommunityV2, ch: &ChannelId, title: &str, tags: &[&str], extra: Vec<nostr_sdk::prelude::Tag>) -> Result<String, String> {
    let tags: Vec<String> = tags.iter().map(|t| t.to_string()).collect();
    try_send_post_at(&bed.relay, &held(c), ch, title, "body", &tags, &[], extra, next_send_ms()).await.map_err(|u| u.error)
}

async fn comment(bed: &TestBed, c: &CommunityV2, ch: &ChannelId, post: &str, parent: Option<&str>, text: &str) -> Result<String, String> {
    try_send_comment_at(&bed.relay, &held(c), ch, post, parent, text, &[], vec![], next_send_ms()).await.map_err(|u| u.error)
}

/// The comments a fresh read of `ch` shows: (text, marked).
async fn comments(relay: &MemoryRelay, community: &CommunityV2, ch: &ChannelId) -> Vec<(String, bool)> {
    fetch_channel(relay, community, ch, 100)
        .await
        .unwrap()
        .into_iter()
        .filter(|f| f.event.opened().rumor.kind.as_u16() == super::super::super::kind::COMMENT)
        .map(|f| (f.event.opened().rumor.content.clone(), f.event.opened().held))
        .collect()
}

/// Read `ch` as a device's sync does: fetch, judge, apply and persist every event.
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

#[tokio::test]
async fn a_post_carries_its_title_and_only_the_tags_its_author_may_apply() {
    let (bed, _owner, member, community, general) = forum_bed("Tags").await;
    let settings = ForumSettings { tags: vec![tag("0000000a", false), tag("0000000b", true)], require_tag: true, ..Default::default() };
    set_forum_settings(&bed.relay, &held(&community), &general, &settings).await.unwrap();
    assert_eq!(held(&community).channel(&general).unwrap().forum_settings(), settings, "the settings round-trip through the Channel's metadata");
    let pinned = post(&bed, &community, &general, "Rules", &["0000000b"], vec![]).await.unwrap();

    read_as(&bed, &member, &community).await;
    assert_eq!(held(&community).channel(&general).unwrap().forum_tags().len(), 2);
    assert_eq!(post(&bed, &community, &general, "Untagged", &[], vec![]).await.unwrap_err(), "Pick a tag for your post.");
    assert_eq!(post(&bed, &community, &general, "Odd", &["0000000c"], vec![]).await.unwrap_err(), "That tag isn't one this forum has.");
    assert_eq!(post(&bed, &community, &general, "Sneaky", &["0000000b"], vec![]).await.unwrap_err(), "Only moderators can apply that tag.");
    assert!(post(&bed, &community, &general, "", &["0000000a"], vec![]).await.is_err(), "a post needs a title");
    let id = post(&bed, &community, &general, "Hello", &["0000000a"], vec![]).await.unwrap();

    let (_, m) = crate::db::events::get_message_by_id(&id).await.unwrap().unwrap();
    assert_eq!((m.title.as_deref(), m.forum_tags.clone()), (Some("Hello"), vec!["0000000a".to_string()]));
    let chat = crate::simd::hex::bytes_to_hex_32(&general.0);
    ingest(&bed.relay, &held(&community), &general).await;
    let feed = crate::db::threads::forum_posts(&chat).unwrap();
    assert!(feed.iter().any(|p| p.id == pinned) && feed.iter().any(|p| p.id == id), "the feed holds both posts");
    let rumor = fetch_channel(&bed.relay, &held(&community), &general, 50).await.unwrap().into_iter().find(|f| f.event.opened().rumor.id.unwrap().to_hex() == id).unwrap().event.opened().rumor.clone();
    let tags: Vec<Vec<String>> = rumor.tags.iter().map(|t| t.as_slice().to_vec()).collect();
    assert!(tags.contains(&vec!["subject".to_string(), "Hello".to_string()]) && tags.contains(&vec!["t".to_string(), "0000000a".to_string()]), "{tags:?}");
}

#[tokio::test]
async fn a_locked_post_takes_comments_only_from_whoever_manages_threads() {
    let (bed, owner, member, community, general) = forum_bed("Locks").await;
    let chat = crate::simd::hex::bytes_to_hex_32(&general.0);
    read_as(&bed, &member, &community).await;
    let id = post(&bed, &community, &general, "Question", &[], vec![]).await.unwrap();
    let first = comment(&bed, &community, &general, &id, None, "me too").await.unwrap();
    assert_eq!(crate::db::events::get_message_by_id(&first).await.unwrap().unwrap().1.thread.as_deref(), Some(id.as_str()));
    let lock = PostStateChange { locked: Some(true), ..Default::default() };
    assert_eq!(set_post_state(&bed.relay, &held(&community), &general, &id, &lock).await.unwrap_err(), "Only moderators can lock a post.");
    let retitle = PostStateChange { title: Some("Question, answered".into()), ..Default::default() };
    set_post_state(&bed.relay, &held(&community), &general, &id, &retitle).await.unwrap();

    read_as(&bed, &owner, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let theirs = crate::db::threads::forum_post(&chat, &id).unwrap().expect("the owner holds the post");
    assert_eq!((theirs.title.as_str(), theirs.edited, theirs.comments), ("Question, answered", true, 1));
    let stranger_edit = PostStateChange { title: Some("Mine now".into()), ..Default::default() };
    set_post_state(&bed.relay, &held(&community), &general, &id, &stranger_edit).await.expect("a manager retitles anyone's post");
    set_post_state(&bed.relay, &held(&community), &general, &id, &lock).await.unwrap();
    comment(&bed, &community, &general, &id, Some(&first), "locked, as answered").await.expect("a manager still comments");

    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let seen = crate::db::threads::forum_post(&chat, &id).unwrap().unwrap();
    assert!(seen.locked && seen.locked_by.as_deref() == Some({ use nostr_sdk::prelude::ToBech32; owner.keys.public_key().to_bech32().unwrap() }.as_str()), "{seen:?}");
    assert_eq!(seen.title, "Mine now");
    assert_eq!(comment(&bed, &community, &general, &id, None, "but wait").await.unwrap_err(), "This post is locked.");

    // A comment forced past the lock stands for nobody: readers hide it.
    let ch = held(&community).channel(&general).cloned().unwrap();
    let (_, group, epoch) = chat_send_context(&held(&community), &general).unwrap();
    let late = chat::build_comment_rumor(member.keys.public_key(), &general, epoch, "forced", &id, super::super::super::kind::MESSAGE, &member.keys.public_key().to_hex(), None, &[], vec![], now_ms() + 1_000);
    let (wrap, _) = chat::seal_chat_rumor(&late, &group, &member.keys, Timestamp::from_secs(now_ms() / 1000), false).unwrap();
    bed.relay.publish(&wrap, &community.relays).await.unwrap();
    assert!(!ch.restricted());
    read_as(&bed, &owner, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let thread: Vec<String> = crate::db::threads::thread_messages(&chat, &id).await.unwrap().into_iter().map(|m| m.content).collect();
    assert_eq!(thread, vec!["me too".to_string(), "locked, as answered".to_string()], "only what came before the lock, and a manager's after");

    let reopen = PostStateChange { locked: Some(false), ..Default::default() };
    set_post_state(&bed.relay, &held(&community), &general, &id, &reopen).await.unwrap();
    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    comment(&bed, &community, &general, &id, None, "thanks").await.expect("reopened, it takes comments again");
}

#[tokio::test]
async fn a_comment_goes_with_its_post() {
    let (bed, _owner, _member, community, general) = forum_bed("Expiry").await;
    let soon = now_ms() / 1000 + 600;
    let id = post(&bed, &community, &general, "Ephemeral", &[], vec![nostr_sdk::prelude::Tag::expiration(Timestamp::from_secs(soon))]).await.unwrap();
    let plain = comment(&bed, &community, &general, &id, None, "plain").await.unwrap();
    assert_eq!(crate::db::events::get_message_by_id(&plain).await.unwrap().unwrap().1.expiration, Some(soon), "a comment takes its post's expiry");
    let later = try_send_comment_at(&bed.relay, &held(&community), &general, &id, None, "later", &[], vec![nostr_sdk::prelude::Tag::expiration(Timestamp::from_secs(soon + 600))], next_send_ms()).await.unwrap();
    assert_eq!(crate::db::events::get_message_by_id(&later).await.unwrap().unwrap().1.expiration, Some(soon), "and never outlives it");
    let sooner = try_send_comment_at(&bed.relay, &held(&community), &general, &id, None, "sooner", &[], vec![nostr_sdk::prelude::Tag::expiration(Timestamp::from_secs(soon - 300))], next_send_ms()).await.unwrap();
    assert_eq!(crate::db::events::get_message_by_id(&sooner).await.unwrap().unwrap().1.expiration, Some(soon - 300));
    assert_eq!(comment(&bed, &community, &general, &plain, None, "on a comment").await.unwrap_err(), "That post isn't here.", "a comment answers a post");
}

#[tokio::test]
async fn a_read_only_forum_refuses_comments_from_members() {
    let (bed, _owner, member, community, general) = forum_bed("FAQ").await;
    let id = post(&bed, &community, &general, "FAQ", &[], vec![]).await.unwrap();
    set_overwrite(&bed.relay, &held(&community), general.0, OverwriteTarget::Everyone, 0, Permissions::SEND_MESSAGES | Permissions::SEND_IN_THREADS).await.unwrap();
    comment(&bed, &community, &general, &id, None, "addendum").await.expect("the owner comments");

    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    assert_eq!(comment(&bed, &community, &general, &id, None, "question?").await.unwrap_err(), "you can't comment in this channel");
    assert!(post(&bed, &community, &general, "New", &[], vec![]).await.is_err(), "nor post");
    // One forced out at the read address stands nowhere.
    let read = channel_group_key(&community.community_root, &general, community.root_epoch);
    let forced = chat::build_comment_rumor(member.keys.public_key(), &general, community.root_epoch, "forced", &id, super::super::super::kind::MESSAGE, &member.keys.public_key().to_hex(), None, &[], vec![], now_ms());
    let (wrap, _) = chat::seal_chat_rumor(&forced, &read, &member.keys, Timestamp::from_secs(now_ms() / 1000), false).unwrap();
    bed.relay.publish(&wrap, &community.relays).await.unwrap();
    let seen = comments(&bed.relay, &held(&community), &general).await;
    assert_eq!(seen, vec![("addendum".to_string(), false)], "{seen:?}");
}

#[tokio::test]
async fn in_a_restricted_forum_a_commenter_writes_at_the_read_address() {
    let (bed, owner, member, community, general) = forum_bed("Announce").await;
    set_overwrite(&bed.relay, &held(&community), general.0, OverwriteTarget::Everyone, 0, Permissions::SEND_MESSAGES).await.unwrap();
    let ch = held(&community).channel(&general).cloned().unwrap();
    assert!(ch.restricted() && !ch.locked());
    let id = post(&bed, &community, &general, "Release notes", &[], vec![]).await.unwrap();

    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    assert!(post(&bed, &community, &general, "Mine", &[], vec![]).await.is_err(), "staff post");
    comment(&bed, &community, &general, &id, None, "nice").await.expect("everyone comments");

    read_as(&bed, &owner, &community).await;
    assert_eq!(comments(&bed.relay, &held(&community), &general).await, vec![("nice".to_string(), false)], "the read address carries a commenter's comment");
    // Judged by the Roster as it stands: a member who may no longer comment has none standing.
    set_overwrite(&bed.relay, &held(&community), general.0, OverwriteTarget::Member(member.keys.public_key().to_hex()), 0, Permissions::SEND_IN_THREADS).await.unwrap();
    let seen = comments(&bed.relay, &held(&community), &general).await;
    assert!(seen.iter().all(|(_, marked)| *marked) || seen.is_empty(), "{seen:?}");
}

#[tokio::test]
async fn a_locked_forum_hands_commenters_a_certificate_for_comments_alone() {
    let (bed, owner, member, community, general) = forum_bed("Sealed").await;
    let nothing = Permissions::SEND_MESSAGES | Permissions::ADD_REACTIONS | Permissions::CONNECT;
    set_overwrite(&bed.relay, &held(&community), general.0, OverwriteTarget::Everyone, 0, nothing).await.unwrap();
    let ch = held(&community).channel(&general).cloned().unwrap();
    assert!(ch.restricted() && ch.locked());
    let id = post(&bed, &community, &general, "Changelog", &[], vec![]).await.unwrap();

    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let ch = held(&community).channel(&general).cloned().unwrap();
    let (live, ..) = writing::live_writer(&held(&community), &ch).expect("a commenter holds the key");
    assert!(writing::my_cert(&held(&community), &ch, live).is_none());
    assert_eq!(writing::my_scoped_cert(&held(&community), &ch, live).map(|(_, r)| r), Some(Permissions::SEND_IN_THREADS));
    assert!(post(&bed, &community, &general, "Mine", &[], vec![]).await.is_err());
    comment(&bed, &community, &general, &id, None, "thanks").await.unwrap();

    read_as(&bed, &owner, &community).await;
    assert_eq!(comments(&bed.relay, &held(&community), &general).await, vec![("thanks".to_string(), false)]);
}

#[tokio::test]
async fn a_comment_rings_the_posts_author_and_whoever_it_answers() {
    use crate::community::forum::{comment_notice, set_post_follow, CommentNotice};
    let (bed, owner, member, community, general) = forum_bed("Rings").await;
    let chat = crate::simd::hex::bytes_to_hex_32(&general.0);
    let mine = post(&bed, &community, &general, "Mine", &[], vec![]).await.unwrap();
    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let theirs = post(&bed, &community, &general, "Theirs", &[], vec![]).await.unwrap();
    comment(&bed, &community, &general, &mine, None, "on yours").await.unwrap();
    let side = comment(&bed, &community, &general, &theirs, None, "aside").await.unwrap();

    read_as(&bed, &owner, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let reply = comment(&bed, &community, &general, &theirs, Some(&side), "answering").await.unwrap();
    let notice = |id: &str| {
        let id = id.to_string();
        let chat = chat.clone();
        async move { comment_notice(&chat, &crate::db::events::get_message_by_id(&id).await.unwrap().unwrap().1) }
    };
    let on_mine = crate::db::threads::thread_messages(&chat, &mine).await.unwrap().pop().unwrap().id;
    assert_eq!(notice(&on_mine).await, Some(CommentNotice::Ping), "on my post");
    assert_eq!(notice(&side).await, Some(CommentNotice::Normal), "on someone else's");
    assert_eq!(notice(&reply).await, Some(CommentNotice::Silent), "my own");
    assert_eq!(notice(&mine).await, None, "a post is no comment");
    set_post_follow(&theirs, Some(true)).unwrap();
    assert_eq!(notice(&side).await, Some(CommentNotice::Ping), "on a post I follow");
    set_post_follow(&mine, Some(false)).unwrap();
    assert_eq!(notice(&on_mine).await, Some(CommentNotice::Silent), "nor on one I muted");

    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    assert_eq!(notice(&reply).await, Some(CommentNotice::Ping), "answering my comment");
}

#[tokio::test]
async fn a_post_held_without_its_title_regains_it_when_read_again() {
    let (bed, _owner, _member, community, general) = forum_bed("Old Build").await;
    let id = post(&bed, &community, &general, "Kept", &[], vec![]).await.unwrap();
    comment(&bed, &community, &general, &id, None, "first").await.unwrap();
    let chat = crate::simd::hex::bytes_to_hex_32(&general.0);
    crate::db::get_write_connection_guard_static().unwrap().execute("DELETE FROM threads", []).unwrap();
    assert!(crate::db::threads::forum_posts(&chat).unwrap().is_empty(), "stored as a plain message, as a build without Forums kept it");
    ingest(&bed.relay, &community, &general).await;
    let posts = crate::db::threads::forum_posts(&chat).unwrap();
    assert_eq!(posts.iter().map(|p| (p.id.as_str(), p.title.as_str(), p.comments)).collect::<Vec<_>>(), vec![(id.as_str(), "Kept", 1)]);
    ingest(&bed.relay, &community, &general).await;
    assert_eq!(crate::db::threads::forum_posts(&chat).unwrap().len(), 1, "a second read changes nothing");
}

#[tokio::test]
async fn a_poll_on_a_post_is_voted_on_and_keeps_its_words() {
    const NOTE: &str = "This post has a poll.";
    let (bed, owner, member, community, general) = forum_bed("Polls").await;
    let chat = crate::simd::hex::bytes_to_hex_32(&general.0);
    let poll = crate::polls::Poll::compose(&["Pizza", "Sushi"], false, None).unwrap();
    let (content, tags) = poll.on_post("Friday, my treat.", NOTE);
    let id = try_send_post_at(&bed.relay, &held(&community), &general, "Lunch?", &content, &[], &[], tags, next_send_ms()).await.map_err(|u| u.error).unwrap();
    let sent = fetch_channel(&bed.relay, &held(&community), &general, 50).await.unwrap().into_iter().find(|f| f.event.opened().rumor.id.unwrap().to_hex() == id).unwrap();
    let rumor = &sent.event.opened().rumor;
    assert_eq!((rumor.kind.as_u16(), rumor.content.as_str()), (super::super::super::kind::MESSAGE, "Friday, my treat.\n\nThis post has a poll."), "an ordinary titled post to apps without Forum polls");

    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let read = |id: String| async move { crate::db::events::get_message_by_id(&id).await.unwrap().unwrap().1 };
    let theirs = read(id.clone()).await;
    assert_eq!((theirs.content.as_str(), theirs.title.as_deref()), ("Friday, my treat.", Some("Lunch?")));
    assert_eq!(theirs.poll.as_deref().map(|p| p.options.clone()), Some(poll.options.clone()));
    send_poll_vote(&bed.relay, &held(&community), &general, &id, 0b10).await.unwrap();
    comment(&bed, &community, &general, &id, None, "sushi!").await.unwrap();

    read_as(&bed, &owner, &community).await;
    let retitle = PostStateChange { title: Some("Dinner?".into()), ..Default::default() };
    assert_eq!(set_post_state(&bed.relay, &held(&community), &general, &id, &retitle).await.unwrap_err(), "A poll's title can't be changed.");
    send_edit(&bed.relay, &held(&community), &general, &id, "You pay.", &[]).await.unwrap();
    ingest(&bed.relay, &held(&community), &general).await;
    let mine = read(id.clone()).await;
    assert_eq!((mine.content.as_str(), mine.poll.as_deref().unwrap().tally(None).counts), ("Friday, my treat.", vec![0, 1]));
    assert_eq!(crate::db::threads::forum_post(&chat, &id).unwrap().unwrap().comments, 1);

    // As a build without Forum polls kept it: the note in its words, no poll, the vote unread.
    {
        let conn = crate::db::get_write_connection_guard_static().unwrap();
        let bare = serde_json::to_string(&Vec::<Vec<String>>::new()).unwrap();
        conn.execute("UPDATE events SET tags = ?2 WHERE id = pack(?1)", rusqlite::params![id, bare]).unwrap();
        conn.execute("DELETE FROM events WHERE kind = 1018", []).unwrap();
    }
    crate::state::STATE.lock().await.remove_message(&id);
    assert!(read(id.clone()).await.poll.is_none());
    ingest(&bed.relay, &held(&community), &general).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let restored = read(id.clone()).await;
    assert_eq!((restored.content.as_str(), restored.poll.as_deref().unwrap().tally(None).counts), ("Friday, my treat.", vec![0, 1]), "a re-read restores the poll and its votes");
}

#[tokio::test]
async fn a_ban_takes_a_members_votes_out_of_every_count_and_an_unban_returns_them() {
    let (bed, owner, member, community, general) = forum_bed("Polls").await;
    let poll = crate::polls::Poll::compose(&["Pizza", "Sushi"], false, None).unwrap();
    let id = try_send_poll_at(&bed.relay, &held(&community), &general, "Lunch?", poll.wire_tags("Lunch?"), next_send_ms()).await.map_err(|u| u.error).unwrap();
    send_poll_vote(&bed.relay, &held(&community), &general, &id, 0b01).await.unwrap();
    read_as(&bed, &member, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    send_poll_vote(&bed.relay, &held(&community), &general, &id, 0b10).await.unwrap();

    read_as(&bed, &owner, &community).await;
    ingest(&bed.relay, &held(&community), &general).await;
    let counts = |id: String| async move {
        let stored = crate::db::events::get_message_by_id(&id).await.unwrap().unwrap().1;
        let live = crate::state::STATE.lock().await.find_message(&id).unwrap().1;
        [stored, live].map(|m| m.poll.unwrap().tally(None).counts)
    };
    assert_eq!(counts(id.clone()).await, [vec![1, 1], vec![1, 1]]);
    let who = member.keys.public_key().to_hex();
    let cid = crate::simd::hex::bytes_to_hex_32(&community.id().0);
    let version = crate::db::community::get_community_banlist_at(&cid).unwrap_or(0);
    super::super::store_banlist(&cid, std::slice::from_ref(&who), version + 1).await;
    assert_eq!(counts(id.clone()).await, [vec![1, 0], vec![1, 0]], "stored and in memory");
    ingest(&bed.relay, &held(&community), &general).await;
    assert_eq!(counts(id.clone()).await, [vec![1, 0], vec![1, 0]], "a re-read brings nothing back");
    super::super::store_banlist(&cid, &[], version + 2).await;
    assert_eq!(counts(id).await, [vec![1, 1], vec![1, 1]]);
}

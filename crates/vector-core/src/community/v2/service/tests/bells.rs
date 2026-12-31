//! Community push end to end: accounts sharing one relay, and the pusher's own matcher.

use super::*;
use crate::community::bells::{authority, link::pusher, phone, ring, staff};
use crate::community::CommunityId;
use crate::notify::{self, NotifyLevel};
use crate::synced_prefs::{mark_hydrated, Pref};

fn held(id: &CommunityId) -> CommunityV2 {
    crate::db::community::load_community_v2(id).unwrap().unwrap()
}

/// Accounts of one Community, each with a phone. The pusher's clock moves a second at a time.
struct World {
    bed: TestBed,
    owner: Actor,
    id: CommunityId,
    general: ChannelId,
}

fn tick(secs: u64) {
    pusher::with(|p| p.now += secs);
}

impl World {
    async fn new() -> World {
        let (bed, owner, _) = TestBed::new();
        pusher::set(Some(pusher::Pusher { now: crate::clock::now_secs(), ..Default::default() }));
        bed.swap_to(&owner);
        let c = create_community(&bed.relay, "Bells", bed.relays.clone(), None).await.unwrap();
        activate_roles_v2(&bed.relay, &c, super::super::super::roles::EVERYONE_DEFAULT).await.unwrap();
        follow_control(&bed.relay, &c).await.unwrap();
        // With one Channel it is a group chat, where everything rings by default.
        create_public_channel(&bed.relay, &held(c.id()), "second").await.unwrap();
        let w = World { owner, id: *c.id(), general: c.channels[0].id, bed };
        w.phone().await;
        w.catch_up(&w.owner).await;
        w.settle(true).await;
        w
    }

    /// Give whoever is signed in a phone.
    async fn phone(&self) {
        mark_hydrated(Pref::Presence);
        let id = crate::state::my_public_key().unwrap().to_hex()[..16].to_string();
        let b = |n: usize| vector_push::b64url(&vec![4u8; n]);
        let dev = crate::push::Device { endpoint: format!("https://push.example/{id}"), id, p256dh: b(65), auth: b(16), vapid: b(32), origin: "https://v.example".into() };
        crate::push::set_device(dev).await.unwrap();
    }

    /// A new member, with a phone, who has opened Vector once.
    async fn join(&self) -> Actor {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(120_000);
        let a = Actor { keys: Keys::generate(), account: account_name(N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) };
        self.bed.swap_to(&self.owner);
        send_direct_invite(&self.bed.relay, &held(&self.id), &a.keys.public_key(), None, None).await.unwrap();
        std::fs::create_dir_all(self.bed._tmp.path().join(&a.account)).unwrap();
        self.bed.swap_to(&a);
        let wrap = fetch_direct_invite(&self.bed.relay, &self.bed.relays, &a.keys.public_key()).await;
        accept_direct_invite(&self.bed.relay, &wrap).await.unwrap();
        self.phone().await;
        self.open(&a).await;
        a
    }

    /// Open Vector as `a`: catch up, moderate if that falls to them, register.
    async fn open(&self, a: &Actor) {
        self.catch_up(a).await;
        self.settle(false).await;
    }

    async fn catch_up(&self, a: &Actor) {
        self.bed.swap_to(a);
        mark_hydrated(Pref::Presence);
        let session = crate::db::current_session();
        for _ in 0..2 {
            follow_control(&self.bed.relay, &held(&self.id)).await.unwrap();
            follow_rekeys(&self.bed.relay, &held(&self.id), &session).await.unwrap();
            let _ = collect_writers(&self.bed.relay, &held(&self.id)).await;
        }
        sync_guestbook(&self.bed.relay, &held(&self.id)).await.unwrap();
    }

    async fn settle(&self, mine: bool) {
        tick(1);
        staff::run_over(&self.bed.relay, &self.id, mine).await.unwrap();
        phone::refresh(&self.id).await.unwrap();
    }

    /// Make `a` a moderator, and leave the owner's device up to date with it.
    async fn promote(&self, a: &Actor) {
        self.catch_up(&self.owner).await;
        let bits = Permissions::BAN | Permissions::KICK | Permissions::MANAGE_CHANNELS | Permissions::MENTION_EVERYONE;
        let role = create_role_v2(&self.bed.relay, &held(&self.id), "Mod", 0, bits).await.unwrap();
        self.catch_up(&self.owner).await;
        set_member_roles(&self.bed.relay, &held(&self.id), &a.keys.public_key(), vec![role]).await.unwrap();
        self.catch_up(&self.owner).await;
        self.settle(true).await;
    }

    async fn say(&self, a: &Actor, text: &str) -> Vec<String> {
        self.say_in(a, &self.general, text, None).await
    }

    /// Send as `a`, and name everyone whose phone rang.
    async fn say_in(&self, a: &Actor, ch: &ChannelId, text: &str, reply: Option<(&str, &str)>) -> Vec<String> {
        self.bed.swap_to(a);
        pusher::with(|p| p.rung.clear());
        tick(1);
        send_chat_message(&self.bed.relay, &held(&self.id), ch, text, reply, &[], vec![]).await.unwrap();
        ring::ring_waiting().await.unwrap();
        self.rung()
    }

    fn rung(&self) -> Vec<String> {
        let mut out: Vec<String> = pusher::with(|p| p.rung.iter().map(|h| h.end.url.rsplit('/').next().unwrap().to_string()).collect());
        out.sort();
        out
    }

    /// What `a`'s closed phone makes of the push that just rang it.
    async fn hears(&self, a: &Actor) -> Option<ring::Heard> {
        self.bed.swap_to(a);
        mark_hydrated(Pref::Presence);
        let mine = names(&[a]).remove(0);
        let hand = pusher::with(|p| p.rung.iter().find(|h| h.end.url.ends_with(&mine)).cloned())?;
        let message = vector_push::bell::member::message(&hand.end.origin, &hand.hint, 0, &hand.note).unwrap();
        ring::receive(&message).await
    }

    fn auth(&self) -> authority::Held {
        authority::held(&self.id)
    }
}

impl Drop for World {
    fn drop(&mut self) {
        pusher::set(None);
    }
}

fn names(who: &[&Actor]) -> Vec<String> {
    let mut out: Vec<String> = who.iter().map(|a| a.keys.public_key().to_hex()[..16].to_string()).collect();
    out.sort();
    out
}

fn at(a: &Actor) -> String {
    use nostr_sdk::prelude::ToBech32;
    format!("@{}", a.keys.public_key().to_bech32().unwrap())
}

#[tokio::test]
async fn a_mention_rings_whom_it_names_and_says_what_was_said() {
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    assert_eq!(w.say(&w.owner, "just chatting").await, names(&[]), "nobody asked for every message");
    assert_eq!(w.say(&a, &format!("hey {} and {}", at(&b), at(&a))).await, names(&[&b]), "not its author, nor anyone it doesn't name");
    let heard = w.hears(&b).await.expect("the phone can read it");
    assert_eq!(heard.channel, crate::simd::hex::bytes_to_hex_32(&w.general.0));
    assert_eq!(heard.community, w.id.to_hex());
    assert!(heard.text.starts_with("hey @npub1"));
    assert_eq!(crate::state::my_public_key(), Some(b.keys.public_key()));

    let first = w.say(&b, "a question").await;
    assert!(first.is_empty());
    let id = crate::db::get_db_connection_guard_static().unwrap().query_row("SELECT unpack(id) FROM events WHERE mine = 1 ORDER BY created_at DESC LIMIT 1", [], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(w.say_in(&a, &w.general, "an answer", Some((&id, &b.keys.public_key().to_hex()))).await, names(&[&b]), "a reply rings who it answers");
}

#[tokio::test]
async fn everyone_rings_for_those_who_may_say_it_and_whoever_wants_all_hears_all() {
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    w.bed.swap_to(&w.owner);
    let r = create_role_v2(&w.bed.relay, &held(&w.id), "Quiet", 0, 0).await.unwrap();
    follow_control(&w.bed.relay, &held(&w.id)).await.unwrap();
    // @everyone keeps its bit by default; take it away.
    let everyone = crate::db::community::get_community_roles(&w.id.to_hex()).unwrap().everyone.unwrap();
    set_everyone(&w.bed.relay, &held(&w.id), everyone.0 & !Permissions::MENTION_EVERYONE).await.unwrap();
    let _ = r;
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    w.open(&a).await;
    w.open(&b).await;
    assert_eq!(w.say(&w.owner, "@everyone lunch").await, names(&[&a, &b]));
    assert_eq!(w.say(&a, "@everyone lunch").await, names(&[]), "a member who may not");

    w.bed.swap_to(&b);
    notify::set_suppress_everyone(&w.id.to_hex(), Some(true)).unwrap();
    w.settle(false).await;
    assert_eq!(w.say(&w.owner, "@everyone again").await, names(&[&a]));

    w.bed.swap_to(&b);
    notify::set_level(&w.id.to_hex(), Some(NotifyLevel::All)).unwrap();
    w.settle(false).await;
    assert_eq!(w.say(&a, "anything").await, names(&[&b]));
    w.bed.swap_to(&b);
    notify::set_mute(&crate::simd::hex::bytes_to_hex_32(&w.general.0), notify::MUTE_FOREVER).unwrap();
    w.settle(false).await;
    assert_eq!(w.say(&a, "anything").await, names(&[]), "muted");
    assert_eq!(w.say(&a, &at(&b)).await, names(&[&b]), "a mention breaks through");
}

#[tokio::test]
async fn a_ban_silences_a_closed_phone_and_nobody_elses() {
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    w.open(&w.owner).await;
    assert_eq!(w.say(&w.owner, "@everyone one").await, names(&[&a, &b]));

    set_members_banned(&w.bed.relay, &w.id, &[a.keys.public_key()], true).await.unwrap();
    w.catch_up(&w.owner).await;
    assert_eq!(held(&w.id).root_epoch, Epoch(1), "a ban re-founds");
    w.settle(true).await;
    assert_eq!(w.say(&w.owner, "@everyone two").await, names(&[&b]), "b's phone was brought along, closed");
    let heard = w.hears(&b).await.expect("and reads what was said, under a key it never fetched");
    assert_eq!(heard.text, "@everyone two");

    // Opening changes nothing about who rings.
    w.open(&b).await;
    assert_eq!(w.say(&w.owner, "@everyone three").await, names(&[&b]));
}

#[tokio::test]
async fn a_kick_silences_a_closed_phone_until_it_comes_back() {
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    w.open(&w.owner).await;
    kick_member(&w.bed.relay, &held(&w.id), &a.keys.public_key()).await.unwrap();
    sync_guestbook(&w.bed.relay, &held(&w.id)).await.unwrap();
    staff::note_kicked(&w.id, &[a.keys.public_key()]);
    w.settle(true).await;
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&b]));
}

#[tokio::test]
async fn a_demoted_moderator_leads_nobody_away() {
    let w = World::new().await;
    let (m, a, b) = (w.join().await, w.join().await, w.join().await);
    w.promote(&m).await;
    w.catch_up(&m).await;
    w.settle(true).await;
    assert!(w.auth().authority.has_card(&m.keys.public_key().to_bytes()), "it says what its key is");
    w.open(&w.owner).await;
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    assert!(w.auth().authority.lists(&m.keys.public_key().to_bytes()));
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&m, &a, &b]), "both list changes brought everyone");

    // It bans a, from its own device.
    w.catch_up(&m).await;
    set_members_banned(&w.bed.relay, &w.id, &[a.keys.public_key()], true).await.unwrap();
    w.catch_up(&m).await;
    w.settle(true).await;
    assert_eq!(w.say(&m, "@everyone").await, names(&[&w.owner, &b]));

    w.catch_up(&w.owner).await;
    let before = w.auth().authority;
    set_member_roles(&w.bed.relay, &held(&w.id), &m.keys.public_key(), vec![]).await.unwrap();
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    let after = w.auth().authority;
    assert!(before.lists(&m.keys.public_key().to_bytes()) && !after.lists(&m.keys.public_key().to_bytes()));
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&m, &b]), "a stays banned though the one who banned it is gone");
}

#[tokio::test]
async fn an_unban_brings_a_closed_phone_back_once_it_opens() {
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    w.open(&w.owner).await;
    set_members_banned(&w.bed.relay, &w.id, &[a.keys.public_key()], true).await.unwrap();
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&b]));
    set_members_banned(&w.bed.relay, &w.id, &[a.keys.public_key()], false).await.unwrap();
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    send_direct_invite(&w.bed.relay, &held(&w.id), &a.keys.public_key(), None, None).await.unwrap();
    w.bed.swap_to(&a);
    let q = Query { kinds: vec![stream::KIND_WRAP], p_tags: vec![a.keys.public_key().to_hex()], k_tags: vec!["3313".into()], ..Default::default() };
    for wrap in w.bed.relay.fetch(&q, &w.bed.relays).await.unwrap() {
        crate::db::community::delete_community(&w.id.to_hex()).unwrap();
        if accept_direct_invite(&w.bed.relay, &wrap).await.is_ok_and(|c| c.root_epoch == Epoch(1)) {
            break;
        }
    }
    assert_eq!(held(&w.id).root_epoch, Epoch(1));
    w.open(&a).await;
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&a, &b]));
}

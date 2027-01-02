//! Community push end to end: accounts sharing one relay, and the pusher's own matcher.

use std::collections::HashMap;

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
        match self.makes_of(a).await? {
            ring::Push::Heard(h) => Some(h),
            _ => None,
        }
    }

    async fn makes_of(&self, a: &Actor) -> Option<ring::Push> {
        let mine = names(&[a]).remove(0);
        let hand = pusher::with(|p| p.rung.iter().find(|h| h.end.url.ends_with(&mine)).cloned())?;
        let note = vector_push::bell::wire::Note { body: hand.body.to_vec(), ..hand.note.clone() };
        let message = vector_push::bell::member::message(&hand.end.origin, &hand.hint, 0, &note).unwrap();
        Some(ring::receive(&message).await)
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
async fn a_push_is_read_with_vector_closed_and_nobody_signed_in() {
    let w = World::new().await;
    let b = w.join().await;
    w.say(&w.owner, &at(&b)).await;
    // A push process: the account's database, a fresh session, and no identity.
    w.bed.swap_to(&w.owner);
    w.bed.swap_to(&b);
    mark_hydrated(Pref::Presence);
    crate::state::clear_my_public_key();
    let heard = w.makes_of(&b).await;
    assert!(matches!(heard, Some(ring::Push::Heard(_))), "{heard:?}");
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

/// Read `ch` as a device's sync does.
async fn ingest(w: &World, ch: &ChannelId) {
    use crate::community::v2::inbound as inb;
    let page = fetch_channel(&w.bed.relay, &held(&w.id), ch, 200).await.unwrap();
    let chat = hex(ch);
    let me = crate::state::my_public_key().unwrap();
    let stored = crate::db::events::existing_event_ids(&inb::page_event_ids(page.iter().map(|f| &f.event))).unwrap_or_default();
    let mut outcomes = Vec::new();
    for f in &page {
        inb::hydrate_target(&f.event, &chat).await;
        let mut st = crate::state::STATE.lock().await;
        outcomes.extend(inb::apply_page_event_to_state(&mut st, &f.event, &chat, &me, &stored));
    }
    inb::persist_chat_page(&chat, &outcomes, &crate::db::current_session()).await;
    let mut st = crate::state::STATE.lock().await;
    st.ensure_community_chat(&chat);
    st.chats.iter_mut().find(|c| c.id == chat).unwrap().metadata.insert("community_id", w.id.to_hex());
}

fn hex(ch: &ChannelId) -> String {
    crate::simd::hex::bytes_to_hex_32(&ch.0)
}

fn npub(a: &Actor) -> String {
    at(a)[1..].to_string()
}

/// A Role, mentionable or not, given to `who`.
async fn role(w: &World, name: &str, mentionable: bool, who: &[&Actor]) -> String {
    w.catch_up(&w.owner).await;
    let id = create_role_v2(&w.bed.relay, &held(&w.id), name, 0, 0).await.unwrap();
    w.catch_up(&w.owner).await;
    edit_role_v2(&w.bed.relay, &held(&w.id), &id, name, 0, 0, false, mentionable).await.unwrap();
    for a in who {
        w.catch_up(&w.owner).await;
        let roster = crate::db::community::get_community_roles(&w.id.to_hex()).unwrap();
        let mut held_now: Vec<String> = roster.roles_of(&a.keys.public_key().to_hex()).map(|r| r.role_id.clone()).collect();
        held_now.push(id.clone());
        set_member_roles(&w.bed.relay, &held(&w.id), &a.keys.public_key(), held_now).await.unwrap();
    }
    w.catch_up(&w.owner).await;
    id
}

/// A Channel only `who` and those who manage it read.
async fn private(w: &World, name: &str, who: &[&Actor]) -> ChannelId {
    w.catch_up(&w.owner).await;
    let ch = create_private_channel(&w.bed.relay, &held(&w.id), name).await.unwrap();
    for a in who {
        w.catch_up(&w.owner).await;
        grant_channel_access(&w.bed.relay, &held(&w.id), &ch, &a.keys.public_key()).await.unwrap();
    }
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    let c = held(&w.id);
    let (cid, ours) = (w.id.to_hex(), c.channel(&ch).unwrap());
    for a in who {
        w.catch_up(a).await;
        // As if the owner's direct message with the key had come.
        crate::db::community::park_channel_key(&cid, &hex(&ch), ours.epoch.0, &ours.key.unwrap(), &w.owner.keys.public_key().to_hex()).unwrap();
        assert_eq!(absorb_parked_channel_keys(&held(&w.id), &crate::db::current_session()), [ch]);
    }
    ch
}

#[tokio::test]
async fn a_private_channel_rings_its_readers_and_a_new_key_brings_them_along() {
    let w = World::new().await;
    let (a, b, c) = (w.join().await, w.join().await, w.join().await);
    let ch = private(&w, "staff", &[&a, &b]).await;
    w.open(&a).await;
    w.open(&b).await;
    w.open(&c).await;
    assert!(held(&w.id).channel(&ch).is_none_or(|x| x.key.is_none()), "c can't read it");
    assert_eq!(w.say_in(&w.owner, &ch, "@everyone", None).await, names(&[&a, &b]));
    let heard = w.hears(&a).await.expect("readable");
    assert_eq!((heard.channel, heard.text.as_str()), (hex(&ch), "@everyone"));

    // Taking one reader out gives the Channel a new key; the other's phone stays closed.
    w.catch_up(&w.owner).await;
    revoke_channel_access(&w.bed.relay, &held(&w.id), &ch, &b.keys.public_key()).await.unwrap();
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    assert_eq!(w.say_in(&w.owner, &ch, "@everyone", None).await, names(&[&a]));
    assert!(w.hears(&a).await.is_some(), "with the key it holds");
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&a, &b, &c]), "elsewhere nothing changed");
}

#[tokio::test]
async fn another_moderator_finishes_what_one_left() {
    let w = World::new().await;
    let (m, a, b) = (w.join().await, w.join().await, w.join().await);
    w.promote(&m).await;
    w.catch_up(&m).await;
    w.settle(true).await;
    w.catch_up(&w.owner).await;
    w.settle(true).await;
    // The owner bans a and goes away before bringing anyone along.
    set_members_banned(&w.bed.relay, &w.id, &[a.keys.public_key()], true).await.unwrap();
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[]), "the new key rings nobody yet");
    w.catch_up(&m).await;
    w.settle(true).await;
    w.catch_up(&w.owner).await;
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&m, &b]));
    assert!(w.hears(&b).await.is_some());
}

/// Every phone, for every message, rings exactly when the open app would have.
#[tokio::test]
async fn random_settings_ring_a_closed_phone_exactly_when_the_open_app_would() {
    use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
    // For a longer look: BELLS_ROUNDS=600 BELLS_SEED=7.
    let set = |k: &str, or: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let mut r = StdRng::seed_from_u64(set("BELLS_SEED", 41));
    let w = World::new().await;
    let m = w.join().await;
    let people = [w.join().await, w.join().await, w.join().await];
    w.promote(&m).await;
    let everyone = crate::db::community::get_community_roles(&w.id.to_hex()).unwrap().everyone.unwrap();
    set_everyone(&w.bed.relay, &held(&w.id), everyone.0 & !Permissions::MENTION_EVERYONE).await.unwrap();
    let open = role(&w, "Open", true, &[&people[0], &people[1]]).await;
    let shy = role(&w, "Shy", false, &[&people[1], &people[2]]).await;
    let secret = private(&w, "secret", &[&people[0], &people[1], &m]).await;
    w.settle(true).await;
    let second = held(&w.id).channels.iter().find(|c| c.name == "second").unwrap().id;
    let rooms = [w.general, second, secret];
    let everybody: Vec<&Actor> = [&w.owner, &m].into_iter().chain(&people).collect();
    for a in &everybody {
        w.catch_up(a).await;
        w.settle(true).await;
    }
    for a in &everybody {
        w.open(a).await;
    }
    let mut blocks: HashMap<String, Vec<String>> = HashMap::new();
    let mut posted: Vec<(ChannelId, String, String)> = vec![];
    let (mut rang, mut quiet) = (0, 0);
    for round in 0..set("BELLS_ROUNDS", 40) {
        // One of them changes something and puts the phone away.
        let a = *everybody.choose(&mut r).unwrap();
        w.bed.swap_to(a);
        mark_hydrated(Pref::Presence);
        let scope = [w.id.to_hex(), hex(&rooms[0]), hex(&rooms[1]), hex(&rooms[2])].choose(&mut r).unwrap().clone();
        let level = [None, Some(NotifyLevel::All), Some(NotifyLevel::Mentions), Some(NotifyLevel::Nothing)];
        match r.gen_range(0..7) {
            0..=2 => notify::set_level(&scope, *level.choose(&mut r).unwrap()).unwrap(),
            3 => notify::set_mute(&scope, *[notify::MUTE_OFF, notify::MUTE_FOREVER, notify::now_ms() + 86_400_000, notify::now_ms() - 5_000].choose(&mut r).unwrap()).unwrap(),
            4 => notify::set_suppress_everyone(&w.id.to_hex(), *[None, Some(true), Some(false)].choose(&mut r).unwrap()).unwrap(),
            5 => notify::set_suppress_roles(&w.id.to_hex(), *[None, Some(true), Some(false)].choose(&mut r).unwrap()).unwrap(),
            _ => {
                let mine = blocks.entry(npub(a)).or_default();
                match mine.pop() {
                    Some(_) => {}
                    None => mine.extend(everybody.choose(&mut r).map(|b| npub(b)).filter(|b| *b != npub(a))),
                }
            }
        }
        if let Some((_, id, _)) = posted.choose(&mut r).filter(|_| r.gen_bool(0.2)) {
            crate::community::forum::set_post_follow(id, *[None, Some(true), Some(false)].choose(&mut r).unwrap()).unwrap();
        }
        be(&w, &blocks, a).await;
        w.settle(false).await;

        let from = *everybody.choose(&mut r).unwrap();
        let ch = *rooms.choose(&mut r).unwrap();
        be(&w, &blocks, from).await;
        if held(&w.id).channel(&ch).is_none_or(|c| c.private && c.key.is_none()) {
            continue;
        }
        ingest(&w, &ch).await;
        let mut text = format!("round {round}");
        let mut tags = vec![];
        if r.gen_bool(0.3) {
            text += &format!(" {}", at(everybody.choose(&mut r).unwrap()));
        }
        if r.gen_bool(0.2) {
            text += " @everyone";
        }
        for (id, name) in [(&open, "Open"), (&shy, "Shy")] {
            if r.gen_bool(0.2) {
                text += &format!(" @{name}");
                tags.extend(crate::community::mentions::to_tags(&[id.clone()]));
            }
        }
        let here: Vec<&(ChannelId, String, String)> = posted.iter().filter(|p| p.0 == ch).collect();
        let earlier = here.choose(&mut r).map(|p| (p.1.clone(), p.2.clone()));
        pusher::with(|p| p.rung.clear());
        tick(1);
        let relay = &w.bed.relay;
        let id = match (r.gen_range(0..4), earlier) {
            (0, Some((root, _))) => try_send_comment_at(relay, &held(&w.id), &ch, &root, None, &text, &[], tags, next_send_ms()).await.map_err(|e| e.error).unwrap(),
            (1, Some((id, by))) => send_chat_message(relay, &held(&w.id), &ch, &text, Some((&id, &by)), &[], tags).await.unwrap(),
            _ => {
                let id = send_chat_message(relay, &held(&w.id), &ch, &text, None, &[], tags).await.unwrap();
                posted.push((ch, id.clone(), from.keys.public_key().to_hex()));
                id
            }
        };
        ring::ring_waiting().await.unwrap();
        w.settle(false).await;
        let got = w.rung();
        let mut want = vec![];
        let mut log = vec![];
        for reader in everybody.iter().filter(|a| a.keys != from.keys) {
            be(&w, &blocks, reader).await;
            if held(&w.id).channel(&ch).is_none_or(|c| c.private && c.key.is_none()) {
                continue;
            }
            ingest(&w, &ch).await;
            let (_, msg) = crate::db::events::get_message_by_id(&id).await.unwrap().expect("it arrived");
            let rung = notify::community_rings(&w.id.to_hex(), &hex(&ch), &msg).await;
            log.push(format!("{} {rung:?} thread {:?} follow {:?} reply {:?} blocks {:?} comm {:?} ch {:?}", names(&[reader])[0], msg.thread, msg.thread.as_deref().and_then(crate::community::forum::post_follow), msg.replied_to, blocks.get(&npub(reader)), notify::prefs(&w.id.to_hex()), notify::prefs(&hex(&ch))));
            if rung.is_some() {
                want.extend(names(&[reader]));
                assert!(matches!(w.makes_of(reader).await, None | Some(ring::Push::Heard(_))), "round {round}: rung, then hushed: {}", log.last().unwrap());
            }
        }
        want.sort();
        assert_eq!(got, want, "round {round}: {text:?} from {}\n{}", npub(from), log.join("\n"));
        rang += want.len();
        quiet += everybody.len() - 1 - want.len();
    }
    println!("{rang} rang, {quiet} didn't");
    assert!(rang > 20 && quiet > 20, "{rang} rang, {quiet} didn't");
}

/// Become `a`, with whom they blocked.
async fn be(w: &World, blocks: &HashMap<String, Vec<String>>, a: &Actor) {
    w.bed.swap_to(a);
    mark_hydrated(Pref::Presence);
    let mut st = crate::state::STATE.lock().await;
    for b in blocks.get(&npub(a)).into_iter().flatten() {
        let mut p = crate::profile::Profile::new();
        p.flags.set_blocked(true);
        st.insert_or_replace_profile(b, p);
    }
}

#[tokio::test]
async fn an_ordinary_message_asks_nothing_where_nobody_wants_them_all() {
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    let asked = || pusher::with(|p| std::mem::take(&mut p.asked).0);
    w.bed.swap_to(&a);
    asked();
    let send = async |text: &str| {
        tick(1);
        send_chat_message(&w.bed.relay, &held(&w.id), &w.general, text, None, &[], vec![]).await.unwrap();
        ring::ring_waiting().await.unwrap();
    };
    send("one").await;
    assert_eq!(asked(), 1, "the first asks who is there");
    for text in ["two", "three", "four"] {
        send(text).await;
    }
    assert_eq!(asked(), 0);
    let call = at(&b);
    send(&call).await;
    assert_eq!(asked(), 1, "a call always goes");

    w.bed.swap_to(&b);
    notify::set_level(&hex(&w.general), Some(NotifyLevel::All)).unwrap();
    w.settle(false).await;
    pusher::with(|p| p.rung.clear());
    asked();
    // A new session, as after the ten minutes an answer is good for.
    w.bed.swap_to(&a);
    for text in ["five", "six"] {
        send(text).await;
    }
    assert_eq!((asked(), w.rung()), (2, [names(&[&b]), names(&[&b])].concat()));
}

#[tokio::test]
async fn a_phone_goes_by_what_it_knows_of_whoever_signed() {
    use nostr_sdk::prelude::ToBech32;
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    let call = at(&b);
    assert_eq!(w.say(&a, &call).await, names(&[&b]));
    assert!(w.hears(&b).await.is_some());

    // Blocked a moment ago: the pusher doesn't know yet.
    let mut p = crate::profile::Profile::new();
    p.flags.set_blocked(true);
    crate::state::STATE.lock().await.insert_or_replace_profile(&a.keys.public_key().to_bech32().unwrap(), p);
    assert_eq!(w.makes_of(&b).await, Some(ring::Push::Unwanted));
    crate::state::STATE.lock().await.insert_or_replace_profile(&a.keys.public_key().to_bech32().unwrap(), crate::profile::Profile::new());
    assert!(matches!(w.makes_of(&b).await, Some(ring::Push::Heard(_))));

    // Banned, by a list this phone has seen.
    crate::db::community::set_community_banlist(&w.id.to_hex(), &[a.keys.public_key().to_hex()], 99).unwrap();
    assert_eq!(w.makes_of(&b).await, Some(ring::Push::Unwanted));
}

#[tokio::test]
async fn leaving_with_the_pusher_out_of_reach_is_said_once_it_is_back() {
    let w = World::new().await;
    let (a, b) = (w.join().await, w.join().await);
    w.bed.swap_to(&a);
    pusher::with(|p| p.away = true);
    crate::db::community::delete_community(&w.id.to_hex()).unwrap();
    // `left` tells it in the background.
    for _ in 0..50 {
        crate::rt::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    pusher::with(|p| p.away = false);
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&a, &b]), "it was never told");
    w.bed.swap_to(&a);
    mark_hydrated(Pref::Presence);
    assert_eq!(w.makes_of(&a).await, Some(ring::Push::Unwanted), "and shows nothing meanwhile");
    phone::finish_leaving().await;
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&b]));
    w.bed.swap_to(&a);
    assert!(crate::db::settings::settings_under("bells_left:").is_empty());
}

#[tokio::test]
async fn an_entry_nobody_can_read_is_put_right_by_a_moderator() {
    let w = World::new().await;
    let a = w.join().await;
    w.bed.swap_to(&w.owner);
    let stands = w.auth().authority;
    let me = w.owner.keys.public_key();
    let c = held(&w.id);
    assert!(authority::folded(&c, "{}", 900, &me).unwrap());
    assert!(w.auth().refused && w.auth().authority == stands, "the last good one stays in force");
    assert!(!authority::folded(&c, "{}", 900, &me).unwrap(), "said once");
    assert!(!authority::folded(&c, &stands.to_content().unwrap(), 899, &me).unwrap(), "nor does an older one undo that");
    // Seen again once it can be judged: the Roster behind it came late.
    assert!(authority::folded(&c, &stands.to_content().unwrap(), 900, &me).unwrap());
    assert!(!w.auth().refused);
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&a]));
}

#[tokio::test]
async fn a_browser_is_told_of_everyone_blocked_member_or_not() {
    use nostr_sdk::prelude::ToBech32;
    let w = World::new().await;
    w.bed.swap_to(&w.owner);
    mark_hydrated(Pref::Presence);
    let stranger = Keys::generate().public_key();
    let mut p = crate::profile::Profile::new();
    p.flags.set_blocked(true);
    crate::state::STATE.lock().await.insert_or_replace_profile(&stranger.to_bech32().unwrap(), p);
    let told = phone::worker_state().await;
    assert_eq!(told["communities"][w.id.to_hex()]["quiet"], serde_json::json!([stranger.to_hex()]));
}

/// However often a device had to put an entry right, a Role taken away counts at once.
#[tokio::test]
async fn a_demotion_waits_for_no_allowance() {
    for by_owner in [true, false] {
        let w = World::new().await;
        let m = w.join().await;
        w.promote(&m).await;
        w.catch_up(&m).await;
        w.settle(true).await;
        w.catch_up(&w.owner).await;
        w.settle(true).await;
        let it = m.keys.public_key().to_bytes();
        assert!(w.auth().authority.lists(&it));
        while staff::may_say(&w.id, true) {}
        while staff::may_say(&w.id, false) {}
        set_member_roles(&w.bed.relay, &held(&w.id), &m.keys.public_key(), vec![]).await.unwrap();
        let session = crate::db::current_session();
        follow_control(&w.bed.relay, &held(&w.id)).await.unwrap();
        follow_rekeys(&w.bed.relay, &held(&w.id), &session).await.unwrap();
        w.settle(by_owner).await;
        // Unasked, it waits its turn first.
        assert_eq!(w.auth().authority.lists(&it), !by_owner);
    }
}

/// What this device changed stays its own to finish, however the first try went.
#[tokio::test]
async fn a_kick_the_pusher_missed_is_carried_once_it_is_back() {
    let w = World::new().await;
    let a = w.join().await;
    assert_eq!(w.say(&w.owner, "@everyone").await, names(&[&a]));
    w.open(&w.owner).await;
    staff::note_kicked(&w.id, &[a.keys.public_key()]);
    pusher::with(|p| p.away = true);
    let _ = staff::run_over(&w.bed.relay, &w.id, true).await;
    pusher::with(|p| p.away = false);
    w.settle(false).await;
    assert!(w.say(&w.owner, "@everyone").await.is_empty());
}

#[tokio::test]
async fn a_device_repeats_itself_only_so_often() {
    let w = World::new().await;
    w.bed.swap_to(&w.owner);
    assert_eq!((0..50).filter(|_| staff::may_say(&w.id, true)).count(), 3);
    assert_eq!((0..50).filter(|_| staff::may_say(&w.id, false)).count(), 9);
}

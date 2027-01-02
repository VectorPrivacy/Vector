//! Game invites on a Channel: guests write once a member opens the game, go quiet after a day of
//! nobody playing, and follow the game across an epoch change.

use super::*;
use crate::db::xdc_state as store;
use crate::xdc_state::instance::{write_local, Log};
use crate::xdc_state::invite::{self, Control, Invite, GUEST_IDLE_MS};
use crate::xdc_state::Update;

fn topic() -> String {
    crate::webxdc::mint_topic_id(&"ab".repeat(32), &"ef".repeat(32))
}

fn update(uid: &str, ms: u64) -> Update {
    Update { uid: uid.into(), ms, payload: serde_json::json!({ "move": uid }), info: None, href: None, document: None, summary: None, notify: None }
}

fn held(community: &CommunityV2) -> CommunityV2 {
    crate::db::community::load_community_v2(community.id()).unwrap().unwrap()
}

async fn push(relay: &MemoryRelay, log: &Log, uid: &str, ms: u64) {
    let me = crate::state::my_public_key().unwrap();
    write_local(&log.topic, &me.to_hex(), &update(uid, ms)).unwrap();
    let signer = crate::signer::active_signer().unwrap();
    assert_eq!(log.push(relay, &signer, me, now_ms(), None).await.unwrap(), 1);
}

async fn control(relay: &MemoryRelay, log: &Log, c: Control) {
    let me = crate::state::my_public_key().unwrap();
    let signer = crate::signer::active_signer().unwrap();
    log.post_control(relay, &signer, me, c, None, None).await.unwrap();
}

fn invite_from(log: &Log) -> Invite {
    Invite {
        v: 1,
        id: invite::new_id(),
        name: "Snek".into(),
        store: None,
        topic: log.topic.clone(),
        planes: log.planes.iter().map(invite::plane_hex).collect(),
        relays: log.relays.clone(),
        host: crate::state::my_public_key().unwrap().to_hex(),
        public: false,
        expires: None,
        file: None,
        epoch: log.epoch,
    }
}

/// What a fresh member device reads, in serial order.
async fn fresh_read(relay: &MemoryRelay, community: &CommunityV2, ch: &ChannelId, topic: &str) -> Vec<String> {
    store::purge(topic).unwrap();
    let log = Log::channel(community, ch, topic).unwrap();
    log.pull(relay).await.unwrap().into_iter().map(|s| s.update.uid).collect()
}

/// A Channel whose @everyone may not play, so only an opened game admits an outsider.
async fn closed_table(name: &str) -> (TestBed, Actor, CommunityV2, ChannelId) {
    use crate::community::roles::OverwriteTarget;
    let (bed, owner, _x, community) = v2_bed_with_admin(name).await;
    let ch = create_private_channel(&bed.relay, &held(&community), "table").await.unwrap();
    set_overwrite(&bed.relay, &held(&community), ch.0, OverwriteTarget::Everyone, 0, Permissions::ADD_REACTIONS).await.unwrap();
    follow_control(&bed.relay, &held(&community)).await.unwrap();
    (bed, owner, community, ch)
}

#[tokio::test]
async fn a_guest_plays_once_a_member_opens_the_game() {
    let (bed, owner, community, ch) = closed_table("Invites").await;
    let t = topic();
    let log = Log::channel(&held(&community), &ch, &t).unwrap();
    push(&bed.relay, &log, "host", now_ms()).await;
    let inv = invite_from(&log);

    let guest = Keys::generate();
    act_as(&guest);
    let theirs = Log::guest(&inv).unwrap();
    push(&bed.relay, &theirs, "early", now_ms()).await;
    act_as(&owner.keys);
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["host"], "not yet open: a stranger's move is refused");

    control(&bed.relay, &log, Control::Open { id: inv.id.clone() }).await;
    act_as(&guest);
    control(&bed.relay, &theirs, Control::Seat).await;
    push(&bed.relay, &theirs, "guest", now_ms() + 1).await;
    act_as(&owner.keys);
    let read = fresh_read(&bed.relay, &held(&community), &ch, &t).await;
    assert!(read.contains(&"guest".to_string()) && read.contains(&"host".to_string()), "{read:?}");

    act_as(&guest);
    control(&bed.relay, &theirs, Control::Open { id: "mine".into() }).await;
    act_as(&owner.keys);
    fresh_read(&bed.relay, &held(&community), &ch, &t).await;
    assert!(store::controls(&t, "open").unwrap().iter().all(|c| c.author == owner.keys.public_key().to_hex()), "a guest can't open the game to others");
}

#[tokio::test]
async fn a_guest_goes_quiet_after_a_day_with_nobody_playing() {
    let (bed, owner, community, ch) = closed_table("Idle").await;
    let t = topic();
    let log = Log::channel(&held(&community), &ch, &t).unwrap();
    let start = now_ms();
    push(&bed.relay, &log, "host", start).await;
    control(&bed.relay, &log, Control::Open { id: "x".into() }).await;
    let inv = invite_from(&log);

    let guest = Keys::generate();
    act_as(&guest);
    let theirs = Log::guest(&inv).unwrap();
    control(&bed.relay, &theirs, Control::Seat).await;
    push(&bed.relay, &theirs, "soon", start + 3_600_000).await;
    push(&bed.relay, &theirs, "chain", start + 3_600_000 + GUEST_IDLE_MS - 1).await;
    push(&bed.relay, &theirs, "stale", start + 3 * GUEST_IDLE_MS).await;
    act_as(&owner.keys);
    assert_eq!(fresh_read(&bed.relay, &held(&community), &ch, &t).await, ["host", "soon", "chain"], "a guest's own play keeps it alive, a gap of a day ends it");
}

#[tokio::test]
async fn a_rekey_carries_a_seated_guest_onto_the_next_epoch() {
    let (bed, owner, community, ch) = closed_table("Rekey").await;
    let t = topic();
    let log = Log::channel(&held(&community), &ch, &t).unwrap();
    push(&bed.relay, &log, "host", now_ms()).await;
    control(&bed.relay, &log, Control::Open { id: "x".into() }).await;
    let inv = invite_from(&log);

    let guest = Keys::generate();
    act_as(&guest);
    invite::join(inv.clone(), "npub-chat", "msg").unwrap();
    control(&bed.relay, &Log::guest(&inv).unwrap(), Control::Seat).await;

    act_as(&owner.keys);
    let cid = crate::simd::hex::bytes_to_hex_32(&community.id().0);
    let roster = crate::db::community::get_community_roles(&cid).unwrap();
    rekey_channel_excluding(&bed.relay, &held(&community), &ch, &roster, &[], &[]).await.unwrap();
    let after = Log::channel(&held(&community), &ch, &t).unwrap();
    after.pull(&bed.relay).await.unwrap();
    let signer = crate::signer::active_signer().unwrap();
    assert_eq!(after.rekey_guests(&bed.relay, &signer, owner.keys.public_key(), None).await.unwrap(), 1);
    assert_eq!(after.rekey_guests(&bed.relay, &signer, owner.keys.public_key(), None).await.unwrap(), 0, "one rekey per epoch");

    act_as(&guest);
    let signer = crate::signer::active_signer().unwrap();
    let next = invite::adopt_rekeys(&t, &signer, &guest.public_key().to_hex()).await.unwrap().expect("the guest learns the new plane");
    assert_eq!(next.planes.len(), 2);
    assert_eq!(next.planes[0], invite::plane_hex(&after.planes[0]));
    assert!(invite::adopt_rekeys(&t, &signer, &guest.public_key().to_hex()).await.unwrap().is_none(), "nothing new the second time");
    let theirs = Log::guest(&next).unwrap();
    control(&bed.relay, &theirs, Control::Seat).await;
    push(&bed.relay, &theirs, "after", now_ms() + 1).await;

    act_as(&owner.keys);
    let read = fresh_read(&bed.relay, &held(&community), &ch, &t).await;
    assert!(read.contains(&"after".to_string()), "{read:?}");
}

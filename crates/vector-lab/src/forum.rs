//! Forum Channels across permission levels. `owner` builds a Community of Forums; `moder` holds
//! Manage Threads; `sender` holds Send Messages; `threader` only Send Messages in Threads in the
//! main Forum; `none` neither there; `late` joins once it is all said. Each checks, from its own
//! view, posts and their tags, comments and replies, edits, locks and auto-lock, restricted and
//! read-only Forums, the Channel timer, history and a moderator's removal. Armada-shaped posts
//! and comments, built as Armada's client builds them, go in beside Vector's own.

use crate::{bot, now_ms, Checks, Lab};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use vector_sdk::forum::{ForumPost, ForumSettings, ForumTag, PostStateChange};
use vector_sdk::vector_core;
use vector_sdk::*;

const READERS: [&str; 5] = ["owner", "moder", "sender", "threader", "none"];
const MEMBERS: [&str; 4] = ["moder", "sender", "threader", "none"];
const GENERAL: &str = "0000000a";
const ANNOUNCE: &str = "0000000b";
const AUTOLOCK_SECS: u64 = 30;
const TIMER_SECS: u64 = 40;
const WAIT: u64 = 90;

pub async fn run(role: &str, lab: Lab) {
    match role {
        "owner" => owner(lab).await,
        "late" => late(lab).await,
        who => member(who, lab).await,
    }
}

/// Poll `f` every 200 ms for up to `secs`.
pub(crate) async fn until<T>(secs: u64, mut f: impl AsyncFnMut() -> Option<T>) -> Option<T> {
    let t = Instant::now();
    loop {
        if let Some(v) = f().await {
            return Some(v);
        }
        if t.elapsed().as_secs() >= secs {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

async fn post_of(ch: &Channel, id: &str) -> Option<ForumPost> {
    ch.forum_posts().await.ok()?.into_iter().find(|p| p.id == id)
}

/// The post `id` once this reader's view of it satisfies `ok`.
async fn view(ch: &Channel, id: &str, ok: impl Fn(&ForumPost) -> bool) -> Option<ForumPost> {
    until(WAIT, async || post_of(ch, id).await.filter(|p| ok(p))).await
}

fn brief(p: &Option<ForumPost>) -> String {
    match p {
        None => "never".into(),
        Some(p) => format!(
            "title {:?} tags {:?} comments {} locked {} auto {} edited {} last_npub {:?} participants {}",
            p.title,
            p.tags,
            p.comments,
            p.locked,
            p.auto_locked,
            p.edited,
            p.last_npub.as_deref().map(|n| &n[..12]),
            p.participants.len()
        ),
    }
}

/// What every reader must agree on about a post.
fn snap(p: &ForumPost) -> Value {
    json!({ "title": p.title, "tags": p.tags, "comments": p.comments, "last_at": p.last_at, "last_npub": p.last_npub,
        "participants": p.participants, "locked": p.locked, "edited": p.edited })
}

fn refused<T>(r: &Result<T>) -> String {
    match r {
        Ok(_) => "sent: should have been refused".into(),
        Err(e) => format!("refused: {e}"),
    }
}

fn tag(id: &str, name: &str, moderated: bool) -> ForumTag {
    ForumTag { id: id.into(), name: name.into(), emoji: None, moderated }
}

/// Keep trying `f` while a grant or key is still on its way.
async fn able<T>(secs: u64, mut f: impl AsyncFnMut() -> Result<T>) -> Result<T> {
    let t = Instant::now();
    loop {
        let r = f().await;
        if r.is_ok() || t.elapsed().as_secs() >= secs {
            return r;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// A sealed event and the relays it goes to.
pub(crate) type Wrap = (nostr_sdk::prelude::Event, Vec<String>);

/// Publish a rumor of `kind` in `channel` as a client that skips every local check would:
/// the read address, the channel's binding, then `tags`, then the `ms` remainder.
pub(crate) async fn force(channel: &str, kind: u16, content: &str, tags: Vec<Vec<String>>, ms: u64) -> std::result::Result<String, String> {
    publish_wrap(seal(channel, kind, content, tags)?(ms)).await
}

pub(crate) async fn publish_wrap(wrap: std::result::Result<(String, Wrap), String>) -> std::result::Result<String, String> {
    use vector_core::community::transport::{LiveTransport, Transport};
    let (id, (wrap, relays)) = wrap?;
    LiveTransport::with_timeout(Duration::from_secs(12)).publish(&wrap, &relays).await?;
    Ok(id)
}

/// The rumor [`force`] sends, ready to seal at a later time with the keys held now.
pub(crate) fn seal(channel: &str, kind: u16, content: &str, tags: Vec<Vec<String>>) -> std::result::Result<impl FnOnce(u64) -> std::result::Result<(String, Wrap), String> + Send, String> {
    use nostr_sdk::prelude::{Kind, Tag, Timestamp, UnsignedEvent};
    use vector_core::community::v2::{chat, derive, stream};
    use vector_core::community::{ChannelId, CommunityId};
    let hex = |h: &str| vector_core::simd::hex::hex_to_bytes_32_checked(h).ok_or("bad id".to_string());
    let cid = vector_core::db::community::community_id_for_channel(channel)?.ok_or("no community")?;
    let community = vector_core::db::community::load_community_v2(&CommunityId(hex(&cid)?))?.ok_or("no community")?;
    let ch_id = ChannelId(hex(channel)?);
    let ch = community.channel(&ch_id).ok_or("no channel")?;
    let (secret, epoch) = community.channel_secret(ch);
    let group = derive::channel_group_key(&secret, &ch_id, epoch);
    let mut all = stream::channel_binding_tags(&ch_id, epoch);
    for t in tags {
        all.push(Tag::parse(t).map_err(|e| e.to_string())?);
    }
    let me = vector_core::state::my_public_key().ok_or("not logged in")?;
    let (relays, content) = (community.relays.clone(), content.to_string());
    Ok(move |ms: u64| {
        all.push(Tag::custom("ms", [(ms % 1000).to_string()]));
        let mut rumor = UnsignedEvent::new(me, Timestamp::from_secs(ms / 1000), Kind::from(kind), all, content);
        rumor.ensure_id();
        let id = rumor.id.ok_or("no id")?.to_hex();
        let (wrap, _) = vector_core::state::MY_SECRET_KEY
            .with_keys(|k| chat::seal_chat_rumor(&rumor, &group, k, Timestamp::from_secs(ms / 1000), false))
            .ok_or("no key")?
            .map_err(|e| format!("{e:?}"))?;
        Ok((id, (wrap, relays)))
    })
}

pub(crate) fn hex_of(npub: &str) -> String {
    use vector_sdk::nostr::FromBech32;
    vector_sdk::nostr::PublicKey::from_bech32(npub).map(|p| p.to_hex()).unwrap_or_default()
}

pub(crate) fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

/// A comment's tags as Armada's `buildConcordCommentTags` lays them out, its client tag after.
fn armada_comment_tags(parent_id: &str, parent_kind: u16, parent_author: &str, root: Option<(&str, u16, &str)>) -> Vec<Vec<String>> {
    let (rid, rkind, rauthor) = root.unwrap_or((parent_id, parent_kind, parent_author));
    vec![
        s(&["K", &rkind.to_string()]),
        s(&["E", rid, "", rauthor]),
        s(&["P", rauthor]),
        s(&["k", &parent_kind.to_string()]),
        s(&["e", parent_id, "", parent_author]),
        s(&["p", parent_author]),
        s(&["client", "Armada"]),
    ]
}

struct Ids {
    invite: String,
    f: String,
    r: String,
    q: String,
    a: String,
    t: String,
    h: String,
}

fn ids(state: &Value) -> Ids {
    let f = |k: &str| state[k].as_str().unwrap_or_default().to_string();
    Ids { invite: f("invite"), f: f("f"), r: f("r"), q: f("q"), a: f("a"), t: f("t"), h: f("h") }
}

async fn owner(lab: Lab) {
    let mut checks = Checks::new(&lab, "owner");
    let (bot, _seen) = bot(&lab, "owner").await;
    let c = bot.create_community(&format!("vector-lab forum {}", now_ms() / 1000), lab.community("forum")).await.expect("a Community");
    let mods = c.create_role(RoleSpec::new("Mods").permissions(Permissions::MANAGE_THREADS | Permissions::MANAGE_MESSAGES)).await.expect("a Role");
    let forum = |name: &'static str| {
        let c = c.clone();
        async move { c.create_channel_with(name, NewChannel::default().view("forum")).await.expect("a Forum") }
    };
    let (f, r, q, a, t) = (forum("forum").await, forum("restricted").await, forum("faq").await, forum("autolock").await, forum("timer").await);
    let h = c.create_channel_with("no-history", NewChannel::default().view("forum").private()).await.expect("a private Forum");
    let regulars = c.create_role(RoleSpec::new("Regulars")).await.expect("a Role");
    let info = f.info();
    checks.check("a Forum Channel opens as a forum", info.as_ref().is_ok_and(|i| i.view == "forum"), format!("{:?}", info.map(|i| i.view)));

    let set = f.set_forum_settings(ForumSettings { tags: vec![tag(GENERAL, "General", false), tag(ANNOUNCE, "Announcement", true)], require_tag: true, ..Default::default() }).await;
    checks.check("tags, one moderated, a tag required", set.is_ok(), crate::outcome(&set));
    let set = a.set_forum_settings(ForumSettings { autolock_secs: AUTOLOCK_SECS, ..Default::default() }).await;
    checks.check("an auto-lock", set.is_ok(), crate::outcome(&set));
    let timer = VectorCore.set_channel_timer(c.id(), t.id(), Some(TIMER_SECS)).await;
    checks.check("a Channel timer", timer.is_ok(), crate::outcome(&timer));
    let (send, threads, history) = (Permissions::SEND_MESSAGES, Permissions::SEND_IN_THREADS, Permissions::READ_MESSAGE_HISTORY);
    r.set_overwrite(Overwrite::everyone().deny(send).allow(threads)).await.expect("an overwrite");
    r.set_overwrite(Overwrite::role(&mods).allow(send)).await.expect("an overwrite");
    q.set_overwrite(Overwrite::everyone().deny(send | threads)).await.expect("an overwrite");
    q.set_overwrite(Overwrite::role(&mods).allow(send | threads)).await.expect("an overwrite");
    h.set_overwrite(Overwrite::role(&regulars).allow(Permissions::VIEW_CHANNEL | send | threads).deny(history)).await.expect("an overwrite");
    let invite = c.create_invite().await.expect("an invite");
    lab.put("state.json", &json!({ "invite": invite, "f": f.id(), "r": r.id(), "q": q.id(), "a": a.id(), "t": t.id(), "h": h.id() }).to_string());

    let mut npubs = std::collections::HashMap::new();
    for who in MEMBERS {
        npubs.insert(who, lab.wait(&format!("joined-{who}"), 300).await.expect("a member joined"));
    }
    let all_in = until(120, async || {
        let held = c.members().await;
        npubs.values().all(|n| held.iter().any(|m| m.npub() == *n)).then_some(())
    })
    .await;
    checks.check("every member is in", all_in.is_some(), "");
    let granted = c.member(&npubs["moder"]).add_role(&mods).await;
    checks.check("moder holds Manage Threads", granted.is_ok(), crate::outcome(&granted));
    let o1 = f.set_overwrite(Overwrite::member(npubs["threader"].clone()).deny(send)).await;
    let o2 = f.set_overwrite(Overwrite::member(npubs["none"].clone()).deny(send | threads)).await;
    checks.check("threader and none lose rights in the Forum", o1.is_ok() && o2.is_ok(), format!("{} / {}", crate::outcome(&o1), crate::outcome(&o2)));
    let regular = c.member(&npubs["sender"]).add_role(&regulars).await;
    checks.check("sender may read the private Forum, not its history", regular.is_ok(), crate::outcome(&regular));
    let early = h.create_post("Said before you came", "history", &[]).await;
    checks.check("a post where history is closed", early.is_ok(), crate::outcome(&early));
    lab.put("setup-done", "1");

    // From here every reader's steps run on the same files.
    reader("owner", &lab, &bot, &mut checks).await;

    // Pins, then the late joiner, then the moderator's removal.
    let post_s = lab.wait("post-sender", 10).await.unwrap_or_default();
    let pinned = f.pin(&post_s).await;
    checks.check("pin a post", pinned.is_ok(), crate::outcome(&pinned));
    lab.put("late-go", "1");
    let late = lab.wait("joined-late", 300).await.expect("the late joiner joined");
    let _ = until(120, async || c.members().await.iter().any(|m| m.npub() == late).then_some(())).await;
    let regular = c.member(&late).add_role(&regulars).await;
    checks.check("the late joiner may read the private Forum, not its history", regular.is_ok(), crate::outcome(&regular));
    lab.wait("done-late-view", 400).await;
    lab.put("go-remove", "1");
    removal("owner", &lab, &bot, &mut checks).await;
    for who in READERS.iter().chain(["late"].iter()) {
        lab.wait(&format!("removed-{who}"), 300).await;
    }

    // Every reader saw the same of each post at each step.
    for step in ["comments", "edit", "lock", "unlock", "restricted", "armada"] {
        let snaps: Vec<(String, Option<String>)> = READERS.iter().map(|w| (w.to_string(), std::fs::read_to_string(lab.dir.join(format!("snap-{step}-{w}"))).ok())).collect();
        let first = snaps[0].1.clone();
        let agree = first.is_some() && snaps.iter().all(|(_, v)| *v == first);
        checks.check(&format!("every reader agrees after {step}"), agree, if agree { first.unwrap_or_default() } else { format!("{snaps:?}") });
    }
    let gone = c.dissolve().await;
    checks.check("dissolve", gone.is_ok(), crate::outcome(&gone));
}

/// One member's part: join, then read along with the others.
async fn member(who: &str, lab: Lab) {
    let mut checks = Checks::new(&lab, who);
    let (bot, _seen) = bot(&lab, who).await;
    let state: Value = serde_json::from_str(&lab.wait("state.json", 300).await.expect("the owner's Community")).unwrap();
    let joined = bot.join(&ids(&state).invite).await;
    checks.check("join by link", joined.is_ok(), crate::outcome(&joined));
    if joined.is_err() {
        return;
    }
    lab.put(&format!("joined-{who}"), bot.npub());
    reader(who, &lab, &bot, &mut checks).await;
    lab.wait("go-remove", 900).await;
    removal(who, &lab, &bot, &mut checks).await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    bot.logout().await;
}

/// The steps every reader takes in turn, each waiting on the last.
async fn reader(who: &str, lab: &Lab, bot: &VectorBot, checks: &mut Checks) {
    let state: Value = serde_json::from_str(&lab.wait("state.json", 300).await.unwrap()).unwrap();
    let id = ids(&state);
    let (f, r, q, a, t, h) = (bot.channel(&id.f), bot.channel(&id.r), bot.channel(&id.q), bot.channel(&id.a), bot.channel(&id.t), bot.channel(&id.h));
    let me = bot.npub().to_string();
    lab.wait("setup-done", 600).await.expect("set up");

    // Wait until the rights each role holds have folded here.
    let ready = until(180, async || {
        let tags = f.forum_settings().ok().is_some_and(|s| s.tags.len() == 2 && s.require_tag);
        let auto = a.forum_settings().ok().is_some_and(|s| s.autolock_secs == AUTOLOCK_SECS);
        let perms = f.permissions_of(&me).ok()?;
        let mine = match who {
            "moder" => vector_core::community::forum::ForumContext::of_chat(&id.f).manages(&me),
            "threader" => !perms.contains(Permissions::SEND_MESSAGES) && perms.contains(Permissions::SEND_IN_THREADS),
            "none" => !perms.contains(Permissions::SEND_IN_THREADS),
            _ => true,
        };
        (tags && auto && mine).then_some(())
    })
    .await;
    checks.check("the Forum's settings and my rights are here", ready.is_some(), "");
    lab.put(&format!("ready-{who}"), "1");
    for w in READERS {
        lab.wait(&format!("ready-{w}"), 300).await;
    }

    // Posts.
    match who {
        "sender" => {
            let untagged = f.create_post("No tag", "body", &[]).await;
            checks.check("an untagged post is refused", untagged.is_err(), refused(&untagged));
            let moderated = f.create_post("Announcing", "body", &[ANNOUNCE]).await;
            checks.check("a moderated tag is refused to a member", moderated.is_err(), refused(&moderated));
            let ok = f.create_post("Hello  forum", "the first post", &[GENERAL]).await;
            checks.check("a tagged post", ok.is_ok(), crate::outcome(&ok));
            lab.put("post-sender", &ok.unwrap_or_default());
        }
        "moder" => {
            let ok = able(60, async || f.create_post("Rules", "read me", &[ANNOUNCE]).await).await;
            checks.check("a moderator applies a moderated tag", ok.is_ok(), crate::outcome(&ok));
            lab.put("post-moder", &ok.unwrap_or_default());
        }
        "threader" | "none" => {
            let no = f.create_post("Mine", "body", &[GENERAL]).await;
            checks.check("no post without Send Messages", no.is_err(), refused(&no));
        }
        _ => {}
    }
    let post_s = lab.wait("post-sender", 300).await.unwrap_or_default();
    let post_m = lab.wait("post-moder", 300).await.unwrap_or_default();
    let p = view(&f, &post_s, |p| p.title == "Hello forum" && p.tags == [GENERAL]).await;
    checks.check("the post arrives titled and tagged", p.is_some(), brief(&p));
    let p = view(&f, &post_m, |p| p.tags == [ANNOUNCE]).await;
    checks.check("the moderator's post keeps its moderated tag", p.is_some(), brief(&p));

    // Comments and a nested reply.
    match who {
        "threader" => {
            let c1 = f.comment(&post_s, None, "first comment").await;
            checks.check("comment with Send Messages in Threads alone", c1.is_ok(), crate::outcome(&c1));
            lab.put("c1", &c1.unwrap_or_default());
        }
        "moder" => {
            let c1 = lab.wait("c1", 120).await.unwrap_or_default();
            let _ = until(WAIT, async || f.post_comments(&post_s).await.ok()?.iter().any(|m| m.id == c1).then_some(())).await;
            let c2 = f.comment(&post_s, Some(&c1), "a reply to the first").await;
            checks.check("reply to a comment", c2.is_ok(), crate::outcome(&c2));
            lab.put("c2", &c2.unwrap_or_default());
        }
        "sender" => {
            let c2 = lab.wait("c2", 180).await.unwrap_or_default();
            let _ = until(WAIT, async || f.post_comments(&post_s).await.ok()?.iter().any(|m| m.id == c2).then_some(())).await;
            let c3 = f.comment(&post_s, None, "the author answers").await;
            checks.check("the author comments", c3.is_ok(), crate::outcome(&c3));
            lab.put("c3", &c3.unwrap_or_default());
        }
        "none" => {
            let no = f.comment(&post_s, None, "let me in").await;
            checks.check("no comment without Send Messages in Threads", no.is_err(), refused(&no));
        }
        _ => {}
    }
    let (c1, c2) = (lab.wait("c1", 300).await.unwrap_or_default(), lab.wait("c2", 300).await.unwrap_or_default());
    let sender_npub = lab.wait("joined-sender", 10).await.unwrap_or_default();
    let p = view(&f, &post_s, |p| p.comments == 3 && p.last_npub.as_deref() == Some(sender_npub.as_str()) && p.participants.len() == 3).await;
    checks.check("three comments, the author's last, three participants", p.is_some(), brief(&p));
    let thread = f.post_comments(&post_s).await.unwrap_or_default();
    let nested = thread.iter().find(|m| m.id == c2);
    checks.check(
        "the reply names its post and its parent",
        nested.is_some_and(|m| m.thread.as_deref() == Some(post_s.as_str()) && m.replied_to == c1),
        format!("{:?}", nested.map(|m| (&m.thread, &m.replied_to))),
    );
    checks.check("every comment names the post", thread.len() == 3 && thread.iter().all(|m| m.thread.as_deref() == Some(post_s.as_str())), format!("{} comments", thread.len()));
    lab.put(&format!("snap-comments-{who}"), &p.as_ref().map(snap).unwrap_or_default().to_string());

    // Edits: the author, then a moderator; newest wins.
    for w in READERS {
        lab.wait(&format!("snap-comments-{w}"), 300).await;
    }
    match who {
        "sender" => {
            let e = f.set_post_state(&post_s, PostStateChange { title: Some("Hello v2".into()), ..Default::default() }).await;
            checks.check("the author retitles", e.is_ok(), crate::outcome(&e));
            lab.put("edit-sender", "1");
        }
        "moder" => {
            lab.wait("edit-sender", 120).await;
            let _ = view(&f, &post_s, |p| p.title == "Hello v2").await;
            let e = f.set_post_state(&post_s, PostStateChange { title: Some("Hello v3".into()), tags: Some(vec![GENERAL.into(), ANNOUNCE.into()]), ..Default::default() }).await;
            checks.check("a moderator retitles and adds a moderated tag", e.is_ok(), crate::outcome(&e));
        }
        "threader" => {
            let no = f.set_post_state(&post_s, PostStateChange { title: Some("Mine now".into()), ..Default::default() }).await;
            checks.check("no edit of someone else's post", no.is_err(), refused(&no));
            let no = f.set_post_state(&post_s, PostStateChange { locked: Some(true), ..Default::default() }).await;
            checks.check("no lock without Manage Threads", no.is_err(), refused(&no));
        }
        _ => {}
    }
    let p = view(&f, &post_s, |p| p.title == "Hello v3" && p.tags == [GENERAL, ANNOUNCE] && p.edited).await;
    checks.check("the newest edit stands", p.is_some(), brief(&p));
    lab.put(&format!("snap-edit-{who}"), &p.as_ref().map(snap).unwrap_or_default().to_string());

    // A lock: members are refused, a comment forced past it is hidden, a moderator still speaks.
    for w in READERS {
        lab.wait(&format!("snap-edit-{w}"), 300).await;
    }
    if who == "moder" {
        let l = f.set_post_state(&post_s, PostStateChange { locked: Some(true), ..Default::default() }).await;
        checks.check("a moderator locks", l.is_ok(), crate::outcome(&l));
        lab.put("locked", "1");
    }
    lab.wait("locked", 120).await;
    let p = view(&f, &post_s, |p| p.locked).await;
    checks.check("the post reads locked", p.as_ref().is_some_and(|p| !p.auto_locked && p.locked_by.is_some()), brief(&p));
    match who {
        "sender" => {
            let no = f.comment(&post_s, None, "but wait").await;
            checks.check("a member's comment on a locked post is refused", no.is_err(), refused(&no));
            let sh = hex_of(&sender_npub);
            let forced = force(&id.f, 1111, "forced past the lock", armada_comment_tags(&post_s, 9, &sh, None), now_ms()).await;
            checks.check("a comment forced past the lock goes out", forced.is_ok(), format!("{forced:?}"));
            lab.put("forced", &forced.unwrap_or_default());
        }
        "moder" => {
            let ok = f.comment(&post_s, None, "a moderator's word after the lock").await;
            checks.check("a moderator comments on a locked post", ok.is_ok(), crate::outcome(&ok));
            lab.put("c-mod", &ok.unwrap_or_default());
        }
        _ => {}
    }
    let (forced, c_mod) = (lab.wait("forced", 120).await.unwrap_or_default(), lab.wait("c-mod", 120).await.unwrap_or_default());
    let held = until(WAIT, async || vector_core::db::events::get_message_by_id(&forced).await.ok().flatten().map(|_| ())).await;
    checks.check("the forced comment reached this reader", held.is_some(), "");
    let p = view(&f, &post_s, |p| p.comments == 4).await;
    let thread = f.post_comments(&post_s).await.unwrap_or_default();
    checks.check(
        "it is hidden; the moderator's shows",
        p.is_some() && !thread.iter().any(|m| m.id == forced) && thread.iter().any(|m| m.id == c_mod),
        brief(&p),
    );
    lab.put(&format!("snap-lock-{who}"), &p.as_ref().map(snap).unwrap_or_default().to_string());

    for w in READERS {
        lab.wait(&format!("snap-lock-{w}"), 300).await;
    }
    if who == "moder" {
        let u = f.set_post_state(&post_s, PostStateChange { locked: Some(false), ..Default::default() }).await;
        checks.check("a moderator reopens", u.is_ok(), crate::outcome(&u));
        lab.put("unlocked", "1");
    }
    lab.wait("unlocked", 120).await;
    let p = view(&f, &post_s, |p| !p.locked).await;
    checks.check("the post reads open", p.is_some(), brief(&p));
    if who == "sender" {
        let ok = able(30, async || f.comment(&post_s, None, "open again").await).await;
        checks.check("a member comments once it reopens", ok.is_ok(), crate::outcome(&ok));
        lab.put("c-open", &ok.unwrap_or_default());
    }
    lab.wait("c-open", 120).await;
    let p = view(&f, &post_s, |p| p.comments == 5).await;
    let thread = f.post_comments(&post_s).await.unwrap_or_default();
    checks.check("the reopened post counts the new comment, not the forced one", p.is_some() && !thread.iter().any(|m| m.id == forced), brief(&p));
    lab.put(&format!("snap-unlock-{who}"), &p.as_ref().map(snap).unwrap_or_default().to_string());

    // Auto-lock: a post quiet for longer than the window reads locked.
    if who == "owner" {
        let (community, ch) = forum_target(&id.a);
        let transport = vector_core::community::transport::LiveTransport::with_timeout(Duration::from_secs(12));
        let at = now_ms() - (AUTOLOCK_SECS + 90) * 1000;
        let old = vector_core::community::v2::service::try_send_post_at(&transport, &community, &ch, "Quiet for a while", "old news", &[], &[], Vec::new(), at).await;
        checks.check("a post dated before the auto-lock window", old.is_ok(), format!("{:?}", old.as_ref().map_err(|u| &u.error)));
        lab.put("post-auto", &old.map(|s| s).unwrap_or_default());
    }
    let post_a = lab.wait("post-auto", 120).await.unwrap_or_default();
    let p = view(&a, &post_a, |p| p.locked && p.auto_locked).await;
    checks.check("a quiet post reads auto-locked", p.is_some(), brief(&p));
    if who == "sender" {
        let no = a.comment(&post_a, None, "anyone?").await;
        checks.check("a member's comment on an auto-locked post is refused", no.is_err(), refused(&no));
    }
    if who == "owner" {
        tokio::time::sleep(Duration::from_secs(3)).await;
        let ok = a.comment(&post_a, None, "the owner revives it").await;
        checks.check("a manager comments on an auto-locked post", ok.is_ok(), crate::outcome(&ok));
    }
    let p = view(&a, &post_a, |p| p.comments == 1).await;
    checks.check("the manager's comment shows", p.is_some(), brief(&p));

    // A restricted Forum: staff post, everyone comments.
    match who {
        "moder" => {
            let ok = able(120, async || r.create_post("Staff only", "comment below", &[]).await).await;
            checks.check("staff post in a restricted Forum", ok.is_ok(), crate::outcome(&ok));
            lab.put("post-r", &ok.unwrap_or_default());
        }
        "sender" => {
            let no = r.create_post("Me too", "body", &[]).await;
            checks.check("a member can't post in a restricted Forum", no.is_err(), refused(&no));
        }
        _ => {}
    }
    let post_r = lab.wait("post-r", 200).await.unwrap_or_default();
    let p = view(&r, &post_r, |_| true).await;
    checks.check("the restricted Forum's post arrives", p.is_some(), brief(&p));
    if matches!(who, "sender" | "threader" | "none") {
        let ok = able(60, async || r.comment(&post_r, None, &format!("{who} comments")).await).await;
        checks.check("a member comments in a restricted Forum", ok.is_ok(), crate::outcome(&ok));
    }
    let p = view(&r, &post_r, |p| p.comments == 3).await;
    checks.check("every member's comment reaches every reader", p.is_some(), brief(&p));
    lab.put(&format!("snap-restricted-{who}"), &p.as_ref().map(|p| json!({ "comments": p.comments, "participants": p.participants.len() })).unwrap_or_default().to_string());

    // A read-only FAQ: staff alone write.
    match who {
        "moder" => {
            let ok = able(120, async || q.create_post("FAQ", "answers", &[]).await).await;
            checks.check("staff post in a read-only Forum", ok.is_ok(), crate::outcome(&ok));
            lab.put("post-q", &ok.unwrap_or_default());
        }
        "sender" => {
            let no = q.create_post("Q", "?", &[]).await;
            checks.check("a member can't post in a read-only Forum", no.is_err(), refused(&no));
        }
        _ => {}
    }
    let post_q = lab.wait("post-q", 200).await.unwrap_or_default();
    let _ = view(&q, &post_q, |_| true).await;
    match who {
        "sender" => {
            let no = q.comment(&post_q, None, "a question").await;
            checks.check("a member can't comment in a read-only Forum", no.is_err(), refused(&no));
            let forced = force(&id.q, 1111, "forced into the FAQ", armada_comment_tags(&post_q, 9, &hex_of(&lab.wait("joined-moder", 5).await.unwrap_or_default()), None), now_ms()).await;
            lab.put("forced-q", &forced.unwrap_or_default());
        }
        "moder" => {
            let ok = q.comment(&post_q, None, "an answer").await;
            checks.check("staff comment in a read-only Forum", ok.is_ok(), crate::outcome(&ok));
        }
        _ => {}
    }
    let forced_q = lab.wait("forced-q", 120).await.unwrap_or_default();
    let _ = until(30, async || vector_core::db::events::get_message_by_id(&forced_q).await.ok().flatten().map(|_| ())).await;
    let p = view(&q, &post_q, |p| p.comments == 1).await;
    let thread = q.post_comments(&post_q).await.unwrap_or_default();
    checks.check("only staff's comment shows in the FAQ", p.is_some() && !thread.iter().any(|m| m.id == forced_q), brief(&p));

    // Armada-shaped: a post and a nested comment, tags laid out as Armada's client sends them.
    if who == "sender" {
        let tags = vec![s(&["subject", "  From   Armada "]), s(&["t", GENERAL]), s(&["client", "Armada"])];
        let post = force(&id.f, 9, "posted the way Armada posts", tags, now_ms()).await;
        checks.check("an Armada-shaped post goes out", post.is_ok(), format!("{post:?}"));
        let post = post.unwrap_or_default();
        lab.put("armada-post", &post);
        let me_hex = hex_of(&me);
        let c = force(&id.f, 1111, "an Armada comment", armada_comment_tags(&post, 9, &me_hex, None), now_ms()).await;
        let c = c.unwrap_or_default();
        tokio::time::sleep(Duration::from_millis(50)).await;
        let nested = force(&id.f, 1111, "an Armada reply", armada_comment_tags(&c, 1111, &me_hex, Some((&post, 9, &me_hex))), now_ms()).await;
        checks.check("Armada-shaped comments go out", nested.is_ok(), format!("{nested:?}"));
        lab.put("armada-c", &c);
        lab.put("armada-nested", &nested.unwrap_or_default());
    }
    let (ap, ac, an) = (lab.wait("armada-post", 120).await.unwrap_or_default(), lab.wait("armada-c", 120).await.unwrap_or_default(), lab.wait("armada-nested", 120).await.unwrap_or_default());
    if who == "sender" {
        // Its client sent them, so they come back by a read, as they would to its other devices.
        let _ = f.sync(500).await;
    }
    let p = view(&f, &ap, |p| p.comments == 2).await;
    let mut why = brief(&p);
    if p.is_none() {
        let held = |id: String| async move { vector_core::db::events::get_message_by_id(&id).await.ok().flatten().map(|(c, m)| (c, m.title, m.thread, m.unauthorized, m.mine)) };
        why = format!("now {} | post {:?} | c {:?} | nested {:?}", brief(&post_of(&f, &ap).await), held(ap.clone()).await, held(ac.clone()).await, held(an.clone()).await);
        let synced = f.sync(500).await;
        why = format!("{why} | after a sync ({synced:?}): post {:?}", held(ap.clone()).await);
    }
    checks.check("an Armada post reads titled, tagged and with both comments", p.as_ref().is_some_and(|p| p.title == "From Armada" && p.tags == [GENERAL]), why);
    let thread = f.post_comments(&ap).await.unwrap_or_default();
    let nested = thread.iter().find(|m| m.id == an);
    checks.check("an Armada reply names its post and parent", nested.is_some_and(|m| m.thread.as_deref() == Some(ap.as_str()) && m.replied_to == ac), format!("{:?}", nested.map(|m| (&m.thread, &m.replied_to))));
    lab.put(&format!("snap-armada-{who}"), &p.as_ref().map(snap).unwrap_or_default().to_string());

    // The Channel timer: a post and its comments go together.
    match who {
        "sender" => {
            let ok = t.create_post("Gone soon", "this self-destructs", &[]).await;
            checks.check("a post under a Channel timer", ok.is_ok(), crate::outcome(&ok));
            lab.put("post-t", &ok.unwrap_or_default());
        }
        "threader" => {
            let post_t = lab.wait("post-t", 120).await.unwrap_or_default();
            let _ = view(&t, &post_t, |_| true).await;
            tokio::time::sleep(Duration::from_secs(3)).await;
            let ok = t.comment(&post_t, None, "and so does this").await;
            checks.check("a comment under a Channel timer", ok.is_ok(), crate::outcome(&ok));
            lab.put("c-t", &ok.unwrap_or_default());
        }
        _ => {}
    }
    let post_t = lab.wait("post-t", 120).await.unwrap_or_default();
    let c_t = lab.wait("c-t", 120).await.unwrap_or_default();
    let held = until(WAIT, async || {
        let post = vector_core::db::events::get_message_by_id(&post_t).await.ok().flatten()?.1;
        let comment = t.post_comments(&post_t).await.ok()?.into_iter().find(|m| m.id == c_t)?;
        Some((post.expiration, comment.expiration))
    })
    .await;
    checks.check("the comment expires with its post", held.is_some_and(|(p, c)| p.is_some() && c == p), format!("{held:?}"));
    let gone = until(TIMER_SECS + 60, async || {
        let none = post_of(&t, &post_t).await.is_none() && t.post_comments(&post_t).await.map(|v| v.is_empty()).unwrap_or(true);
        none.then_some(())
    })
    .await;
    checks.check("both are gone once the timer runs out", gone.is_some(), "");

    // History closed: a member let in before it was said still reads it.
    if who == "sender" {
        let held = until(WAIT, async || h.forum_posts().await.ok().filter(|v| !v.is_empty()).map(|v| v.len())).await;
        checks.check("a member keyed before the post reads it", held == Some(1), format!("{held:?}"));
    }
}

pub(crate) fn forum_target(channel: &str) -> (vector_core::community::v2::community::CommunityV2, vector_core::community::ChannelId) {
    let hex = |h: &str| vector_core::simd::hex::hex_to_bytes_32(h);
    let cid = vector_core::db::community::community_id_for_channel(channel).ok().flatten().expect("a community");
    let community = vector_core::db::community::load_community_v2(&vector_core::community::CommunityId(hex(&cid))).ok().flatten().expect("a community");
    (community, vector_core::community::ChannelId(hex(channel)))
}

/// A moderator removes the first post; every reader, the late joiner too, loses it.
async fn removal(who: &str, lab: &Lab, bot: &VectorBot, checks: &mut Checks) {
    let state: Value = serde_json::from_str(&lab.wait("state.json", 30).await.unwrap()).unwrap();
    let f = bot.channel(ids(&state).f);
    let post_s = lab.wait("post-sender", 30).await.unwrap_or_default();
    if who == "moder" {
        let ok = f.hide(&post_s).await;
        checks.check("a moderator removes a member's post", ok.is_ok(), crate::outcome(&ok));
    }
    let gone = until(WAIT, async || post_of(&f, &post_s).await.is_none().then_some(())).await;
    checks.check("the removed post leaves the feed", gone.is_some(), brief(&post_of(&f, &post_s).await));
    lab.put(&format!("removed-{who}"), "1");
}

async fn late(lab: Lab) {
    let mut checks = Checks::new(&lab, "late");
    let (bot, _seen) = bot(&lab, "late").await;
    let state: Value = serde_json::from_str(&lab.wait("state.json", 300).await.expect("the owner's Community")).unwrap();
    let id = ids(&state);
    lab.wait("late-go", 1500).await.expect("its turn");
    let joined = bot.join(&id.invite).await;
    checks.check("join late", joined.is_ok(), crate::outcome(&joined));
    lab.put("joined-late", bot.npub());
    let (f, h) = (bot.channel(&id.f), bot.channel(&id.h));
    let post_s = lab.wait("post-sender", 10).await.unwrap_or_default();
    let owner_view: Value = serde_json::from_str(&lab.wait("snap-unlock-owner", 10).await.unwrap_or_default()).unwrap_or_default();
    let mut synced = None;
    let p = until(240, async || {
        if synced.is_none() {
            synced = Some(f.sync(500).await);
        }
        post_of(&f, &post_s).await.filter(|p| p.title == "Hello v3" && p.comments as u64 == owner_view["comments"].as_u64().unwrap_or(5))
    })
    .await;
    checks.check("history shows the post as it stands, every comment counted", p.as_ref().is_some_and(|p| p.tags == [GENERAL, ANNOUNCE] && p.edited && !p.locked), brief(&p));
    let pins = until(60, async || f.pins().ok().filter(|v| v.iter().any(|p| p.message_id == post_s))).await;
    checks.check("the pinned post reads pinned", pins.is_some(), "");
    let keyed = until(240, async || {
        let c = h.community()?;
        c.channels().await.iter().any(|ch| ch.id() == id.h && ch.is_readable()).then_some(())
    })
    .await;
    checks.check("the late joiner holds the private Forum", keyed.is_some(), "");
    let _ = h.sync(200).await;
    tokio::time::sleep(Duration::from_secs(10)).await;
    let held = h.forum_posts().await.map(|v| v.len());
    checks.check("no history where Read Message History is denied", matches!(held, Ok(0)), format!("{held:?}"));
    lab.put("done-late-view", "1");
    lab.wait("go-remove", 300).await;
    removal("late", &lab, &bot, &mut checks).await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    bot.logout().await;
}

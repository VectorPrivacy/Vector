//! Polls on Forum posts beside polls in a text Channel: every vote goes to both, and both must
//! count it the same. `owner` posts and moderates; `a` votes, then restarts as `again`; `away`
//! is gone for the votes and returns as `back`; `muted`, `kicked`, `banned` and `left` vote past
//! the local checks; `late` joins once it is all said.

use crate::forum::{force, hex_of, s, until};
use crate::{bot, now_ms, outcome, Checks, Lab};
use serde_json::{json, Value};
use std::time::Duration;
use vector_sdk::vector_core::community::transport::LiveTransport;
use vector_sdk::vector_core::community::v2::service;
use vector_sdk::vector_core::polls::Poll;
use vector_sdk::*;

const NOTE: &str = "📊 This post has a poll. Open it in the latest version of Vector to vote.";
const WAIT: u64 = 90;
const FORCED: [&str; 4] = ["muted", "kicked", "banned", "left"];

pub async fn run(role: &str, lab: Lab) {
    match role {
        "owner" => owner(lab).await,
        "a" => a(lab).await,
        "again" => returned("again", "a", "a-down", lab).await,
        "away" => away(lab).await,
        "back" => returned("back", "away", "voted", lab).await,
        "late" => late(lab).await,
        who => forced(who, lab).await,
    }
}

struct Ids {
    invite: String,
    forum: String,
    text: String,
}

async fn ids(lab: &Lab) -> Ids {
    let v: Value = serde_json::from_str(&lab.wait("state.json", 300).await.expect("the owner's Community")).unwrap();
    let f = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    Ids { invite: f("invite"), forum: f("forum"), text: f("text") }
}

/// The polls' ids: the Forum post's, the text Channel's.
async fn polls(lab: &Lab) -> [String; 2] {
    let v: Vec<String> = serde_json::from_str(&lab.wait("polls.json", 600).await.expect("the polls")).unwrap();
    [v[0].clone(), v[1].clone()]
}

/// A poll as this copy stores it.
async fn stored(id: &str) -> Option<(Message, Poll)> {
    let m = vector_core::db::events::get_message_by_id(id).await.ok().flatten()?.1;
    let poll = m.poll.as_deref()?.clone();
    Some((m, poll))
}

/// Who picked what, the same in every copy.
fn votes(p: &Poll) -> Value {
    let mut v: Vec<(String, u32)> = p.votes.iter().map(|v| (v.voter.clone(), v.picks)).collect();
    v.sort();
    json!(v)
}

/// Votes less those of `who`: a ban read after the vote it bars leaves the vote standing in that
/// copy, in any poll, so copies are compared without them.
fn without(snap: &str, who: &str) -> Value {
    let mut v: Value = serde_json::from_str(snap).unwrap_or_default();
    for poll in v.as_array_mut().into_iter().flatten() {
        if let Some(votes) = poll.as_array_mut() {
            votes.retain(|x| x[0] != who);
        }
    }
    v
}

/// Both polls once they agree and hold `n` voters; else how they stand.
async fn tally(polls: &[String; 2], n: usize) -> (bool, Value) {
    let read = async || {
        let (f, t) = (stored(&polls[0]).await?.1, stored(&polls[1]).await?.1);
        Some((votes(&f), votes(&t)))
    };
    let good = until(WAIT, async || read().await.filter(|(f, t)| f == t && f.as_array().map_or(0, Vec::len) == n)).await;
    match good {
        Some((f, _)) => (true, f),
        None => (false, json!(read().await)),
    }
}

async fn vote(channel: &str, poll: &str, picks: u32) -> std::result::Result<String, String> {
    let (community, ch) = crate::forum::forum_target(channel);
    service::send_poll_vote(&LiveTransport::with_timeout(Duration::from_secs(12)), &community, &ch, poll, picks).await
}

/// Vote on both polls as a client that skips every local check would.
async fn force_both(id: &Ids, polls: &[String; 2], option: usize) -> std::result::Result<(), String> {
    for (channel, poll) in [(&id.forum, &polls[0]), (&id.text, &polls[1])] {
        let held = stored(poll).await.ok_or("no poll here")?.1;
        force(channel, 1018, "", vec![s(&["e", poll]), s(&["response", &held.options[option].id])], now_ms()).await?;
    }
    Ok(())
}

async fn join(who: &str, lab: &Lab, checks: &mut Checks) -> (VectorBot, Ids) {
    let (bot, _) = bot(lab, who).await;
    let id = ids(lab).await;
    let joined = bot.join(&id.invite).await;
    checks.check("join by link", joined.is_ok(), outcome(&joined));
    lab.put(&format!("joined-{who}"), bot.npub());
    (bot, id)
}

async fn owner(lab: Lab) {
    let mut checks = Checks::new(&lab, "owner");
    let (bot, _) = bot(&lab, "owner").await;
    let c = bot.create_community(&format!("vector-lab polls {}", now_ms() / 1000), lab.community("polls")).await.expect("a Community");
    let f = c.create_channel_with("forum", NewChannel::default().view("forum")).await.expect("a Forum");
    let t = c.primary_channel().expect("its first Channel");
    lab.put("state.json", &json!({ "invite": c.create_invite().await.expect("an invite"), "forum": f.id(), "text": t.id() }).to_string());
    let mut npubs = std::collections::HashMap::new();
    for who in ["a", "away", "muted", "kicked", "banned", "left"] {
        npubs.insert(who, lab.wait(&format!("joined-{who}"), 300).await.expect("a member joined"));
    }

    let transport = LiveTransport::with_timeout(Duration::from_secs(12));
    let ends = Some(now_ms() / 1000 + 86_400);
    let poll = Poll::compose(&["Pizza", "Sushi", "Tacos"], false, ends).expect("a poll");
    let (content, tags) = poll.on_post("I'm paying.", NOTE);
    let (community, fch) = crate::forum::forum_target(&f.id());
    let post = service::try_send_post_at(&transport, &community, &fch, "Lunch?", &content, &[], &[], tags, now_ms()).await.map_err(|u| u.error);
    checks.check("a post with a poll", post.is_ok(), outcome(&post));
    let (community, tch) = crate::forum::forum_target(&t.id());
    let text = service::try_send_poll_at(&transport, &community, &tch, "Lunch?", poll.wire_tags("Lunch?"), now_ms()).await.map_err(|u| u.error);
    checks.check("a poll in a text Channel", text.is_ok(), outcome(&text));
    let polls = [post.unwrap_or_default(), text.unwrap_or_default()];
    lab.put("polls.json", &json!(polls).to_string());

    lab.wait("away-down", 300).await.expect("one copy went away");
    let v = (vote(&f.id(), &polls[0], 0b010).await, vote(&t.id(), &polls[1], 0b010).await);
    checks.check("the author votes", v.0.is_ok() && v.1.is_ok(), format!("{v:?}"));
    let twice = vote(&f.id(), &polls[0], 0b001).await;
    checks.check("a second vote is refused", twice.is_err(), format!("{twice:?}"));
    lab.put("voted-owner", "1");
    lab.wait("voted-a", 300).await;
    let (ok, v) = tally(&polls, 2).await;
    checks.check("both polls count two voters", ok, v.to_string());

    let retitle = f.set_post_state(&polls[0], vector_sdk::forum::PostStateChange { title: Some("Dinner?".into()), ..Default::default() }).await;
    checks.check("its title is kept", retitle.is_err(), outcome(&retitle));
    lab.put("voted", "1");

    // Moderation, then a vote from each in turn; both polls must judge it alike.
    let m = c.member(&npubs["muted"]).timeout(Duration::from_secs(1800)).await;
    checks.check("time a member out", m.is_ok(), outcome(&m));
    let k = c.member(&npubs["kicked"]).kick().await;
    checks.check("kick a member", k.is_ok(), outcome(&k));
    let b = c.member(&npubs["banned"]).ban().await;
    checks.check("ban a member", b.is_ok(), outcome(&b));
    tokio::time::sleep(Duration::from_secs(6)).await;
    lab.put("moderated", "1");
    for who in FORCED {
        lab.wait(&format!("forced-{who}"), 300).await;
    }
    lab.wait("back-voted", 400).await;
    tokio::time::sleep(Duration::from_secs(10)).await;
    let now = async |i: usize| stored(&polls[i]).await.map(|(_, p)| votes(&p)).unwrap_or_default();
    let (fv, tv) = (now(0).await, now(1).await);
    checks.check("both polls hold the same votes", fv == tv, format!("Forum {fv} text {tv}"));
    for who in FORCED {
        let counted = |v: &Value| v.as_array().is_some_and(|v| v.iter().any(|x| x[0] == npubs[who]));
        checks.check(&format!("a vote forced by the {who} member is judged alike"), counted(&fv) == counted(&tv), format!("Forum counts it: {}, text Channel: {}", counted(&fv), counted(&tv)));
    }
    lab.put("snap-owner", &json!([fv, tv]).to_string());

    // An older build, when one plays along.
    if std::env::var_os("VECTOR_LAB_OLD").is_some() {
        let old = lab.wait("old-comment", 600).await.unwrap_or_default();
        let seen = until(WAIT, async || f.post_comments(&polls[0]).await.ok()?.into_iter().find(|m| m.id == old)).await;
        checks.check("an older build's comment arrives", seen.is_some(), format!("{:?}", seen.map(|m| m.content)));
        let reply = f.comment(&polls[0], Some(&old), "answered from the new build").await;
        checks.check("answer it", reply.is_ok(), outcome(&reply));
        lab.put("new-comment", &reply.unwrap_or_default());
        lab.wait("done-old", 300).await;
    }
    lab.put("late-go", "1");
    for who in ["late", "back", "again"] {
        let snap = lab.wait(&format!("snap-{who}"), 400).await.unwrap_or_default();
        let held: Value = serde_json::from_str(&snap).unwrap_or_default();
        checks.check(&format!("{who}'s two polls hold the same votes"), held[0].is_array() && held[0] == held[1], snap.clone());
        checks.check(&format!("{who} holds the owner's votes"), without(&snap, &npubs["banned"]) == without(&json!([fv, tv]).to_string(), &npubs["banned"]), snap);
    }
    lab.put("over", "1");
    let gone = c.dissolve().await;
    checks.check("dissolve", gone.is_ok(), outcome(&gone));
}

async fn a(lab: Lab) {
    let mut checks = Checks::new(&lab, "a");
    let (bot, id) = join("a", &lab, &mut checks).await;
    let polls = polls(&lab).await;
    let p = until(WAIT, async || stored(&polls[0]).await).await;
    checks.check(
        "the post reads as its words, the note hidden",
        p.as_ref().is_some_and(|(m, p)| m.content == "I'm paying." && m.title.as_deref() == Some("Lunch?") && p.options.len() == 3),
        format!("{:?}", p.map(|(m, _)| (m.title, m.content))),
    );
    let _ = until(WAIT, async || stored(&polls[1]).await).await;
    lab.wait("voted-owner", 300).await;
    let v = (vote(&id.forum, &polls[0], 0b001).await, vote(&id.text, &polls[1], 0b001).await);
    checks.check("vote", v.0.is_ok() && v.1.is_ok(), format!("{v:?}"));
    lab.put("voted-a", "1");
    let (ok, v) = tally(&polls, 2).await;
    checks.check("both polls count two voters", ok, v.to_string());
    // Clients that let a vote change send a second: the newest counts, once.
    tokio::time::sleep(Duration::from_secs(2)).await;
    let changed = force_both(&id, &polls, 2).await;
    checks.check("a changed vote goes out", changed.is_ok(), outcome(&changed));
    tokio::time::sleep(Duration::from_secs(8)).await;
    bot.logout().await;
    lab.put("a-down", "1");
}

async fn away(lab: Lab) {
    let mut checks = Checks::new(&lab, "away");
    let (bot, _) = join("away", &lab, &mut checks).await;
    let polls = polls(&lab).await;
    let held = until(WAIT, async || stored(&polls[0]).await.and(stored(&polls[1]).await)).await;
    checks.check("holds both polls, no votes yet", held.is_some_and(|(_, p)| p.votes.is_empty()), "");
    bot.logout().await;
    lab.put("away-down", "1");
}

/// `who` started again on the same files once `after` happened; its counts end the same.
async fn returned(name: &str, who: &str, after: &str, lab: Lab) {
    let mut checks = Checks::new(&lab, name);
    lab.wait(after, 900).await.expect("its turn");
    let polls = polls(&lab).await;
    let (bot, _) = bot(&lab, who).await;
    let id = ids(&lab).await;
    let npub_a = lab.wait("joined-a", 10).await.unwrap_or_default();
    let caught_up = until(WAIT, async || {
        let _ = bot.channel(&id.forum).sync(500).await;
        let _ = bot.channel(&id.text).sync(500).await;
        let (f, t) = (stored(&polls[0]).await?.1, stored(&polls[1]).await?.1);
        let changed = |p: &Poll| p.votes.iter().any(|v| v.voter == npub_a && v.picks == 0b100);
        (changed(&f) && changed(&t)).then(|| votes(&f))
    })
    .await;
    checks.check("the votes are here, the changed one as changed", caught_up.is_some(), format!("{caught_up:?}"));
    if name == "back" {
        let v = (vote(&id.forum, &polls[0], 0b010).await, vote(&id.text, &polls[1], 0b010).await);
        checks.check("vote after being away", v.0.is_ok() && v.1.is_ok(), format!("{v:?}"));
        lab.put("back-voted", "1");
    }
    settle(name, &polls, &lab, &mut checks).await;
    for poll in &polls {
        let t = stored(poll).await.map(|(_, p)| {
            let voters: std::collections::HashSet<&str> = p.votes.iter().map(|v| v.voter.as_str()).collect();
            (p.tally(Some(&npub_a)), voters.len() as u32)
        });
        let once = t.as_ref().is_some_and(|(t, n)| t.mine == Some(0b100) && t.voters == *n && t.counts.iter().sum::<u32>() == *n);
        checks.check("the changed vote counts once, as changed", once, format!("{t:?}"));
    }
    lab.wait("over", 600).await;
    bot.logout().await;
}

async fn late(lab: Lab) {
    let mut checks = Checks::new(&lab, "late");
    lab.wait("late-go", 1500).await.expect("its turn");
    let (bot, id) = join("late", &lab, &mut checks).await;
    let polls = polls(&lab).await;
    let want = lab.wait("snap-owner", 10).await.unwrap_or_default();
    let _ = until(WAIT, async || {
        let _ = bot.channel(&id.forum).sync(500).await;
        let _ = bot.channel(&id.text).sync(500).await;
        let (f, t) = (stored(&polls[0]).await?.1, stored(&polls[1]).await?.1);
        (json!([votes(&f), votes(&t)]).to_string() == want).then_some(())
    })
    .await;
    settle("late", &polls, &lab, &mut checks).await;
    lab.wait("over", 600).await;
    bot.logout().await;
}

/// This copy's votes once the owner's are final, for the owner to compare.
async fn settle(name: &str, polls: &[String; 2], lab: &Lab, checks: &mut Checks) {
    let want = lab.wait("snap-owner", 900).await.unwrap_or_default();
    let mine = async || json!([stored(&polls[0]).await.map(|(_, p)| votes(&p)), stored(&polls[1]).await.map(|(_, p)| votes(&p))]).to_string();
    let banned = lab.wait("joined-banned", 10).await.unwrap_or_default();
    let want = without(&want, &banned);
    let same = until(WAIT, async || (without(&mine().await, &banned) == want).then_some(())).await;
    checks.check("the owner's counts", same.is_some(), mine().await);
    lab.put(&format!("snap-{name}"), &mine().await);
}

/// A member who loses their standing, then votes past the local checks.
async fn forced(who: &str, lab: Lab) {
    let mut checks = Checks::new(&lab, who);
    let (bot, id) = join(who, &lab, &mut checks).await;
    let polls = polls(&lab).await;
    let held = until(WAIT, async || stored(&polls[0]).await.and(stored(&polls[1]).await)).await;
    checks.check("holds both polls", held.is_some(), "");
    // Built while the keys are held: leaving or a ban drops them here.
    let sealed = crate::forum::seal(&id.forum, 1018, "", vec![s(&["e", &polls[0]]), s(&["response", &stored(&polls[0]).await.unwrap().1.options[0].id])]);
    let sealed_text = crate::forum::seal(&id.text, 1018, "", vec![s(&["e", &polls[1]]), s(&["response", &stored(&polls[1]).await.unwrap().1.options[0].id])]);
    let (Ok(sealed), Ok(sealed_text)) = (sealed, sealed_text) else { panic!("couldn't seal the votes") };
    lab.wait("moderated", 600).await;
    if who == "left" {
        let r = bot.community(&community_of(&id.text)).leave().await;
        checks.check("leave", r.is_ok(), outcome(&r));
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
    if who == "muted" {
        let no = until(30, async || Some(vote(&id.forum, &polls[0], 1).await).filter(|r| r.is_err())).await;
        let same = vote(&id.text, &polls[1], 1).await;
        checks.check("a timed-out member's own app refuses both", no.is_some() && same.is_err(), format!("{no:?} / {same:?}"));
    }
    let sent = (crate::forum::publish_wrap(sealed(now_ms())).await, crate::forum::publish_wrap(sealed_text(now_ms())).await);
    checks.check("the forced votes go out", sent.0.is_ok() && sent.1.is_ok(), format!("{sent:?} as {}", hex_of(bot.npub())));
    lab.put(&format!("forced-{who}"), "1");
    lab.wait("over", 900).await;
    bot.logout().await;
}

fn community_of(channel: &str) -> String {
    vector_core::db::community::community_id_for_channel(channel).ok().flatten().unwrap_or_default()
}

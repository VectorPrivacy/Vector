//! Live game invites between bots on real relays. `host` sends a Mini App to `friend` in a DM and
//! plays a first update, then invites `guest`, who holds no chat with `friend`. The guest must read
//! the host's update through the invite alone and play its own, which host and friend must then
//! read: guests write with full rights. Then the same through a Channel the guest isn't in, and
//! last a game the host played alone, hosted on its invite with the solo save seeded in, which
//! the host then makes Public for `friend` to join from the lobby alone.

use crate::{bot, Checks, Lab};
use std::sync::Arc;
use std::time::Duration;
use vector_sdk::vector_core::{self, xdc_state::app::{Opened, Solo}, xdc_state::host, xdc_state::invite};
use vector_sdk::*;

type Res<T> = std::result::Result<T, String>;

/// A tiny stand-in package: never opened, only shared.
const APP: &[u8] = b"PK\x05\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";

struct Quiet;
impl vector_core::sending::SendCallback for Quiet {}

pub async fn run(role: &str, lab: Lab) {
    match role {
        "host" => host(lab).await,
        "friend" => friend(lab).await,
        _ => guest(lab).await,
    }
}

/// A bot lists its inbox relays, as a Vector client does at login, so a DM's game log has a home.
async fn list_inbox() {
    if let Some(client) = vector_core::nostr_client() {
        let _ = vector_core::inbox_relays::publish_inbox_relays(&client).await;
    }
}

/// Pull `o` until an update whose payload is `want` arrives, up to `secs`.
async fn reads(o: &Opened, want: &str, secs: u64) -> Res<()> {
    let t = std::time::Instant::now();
    let mut last = String::from("nothing read");
    while t.elapsed().as_secs() < secs {
        match o.pull().await {
            Ok(_) => {}
            Err(e) => last = e,
        }
        let all = o.updates_after(0)?;
        if all.iter().any(|u| u.get("payload").and_then(|p| p.as_str()) == Some(want)) {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    Err(last)
}

async fn play(o: &Opened, payload: &str) -> Res<usize> {
    o.send(&serde_json::json!({ "payload": payload }))?;
    o.flush().await
}

async fn host(lab: Lab) {
    let mut checks = Checks::new(&lab, "host");
    let (bot, _seen) = bot(&lab, "host").await;
    list_inbox().await;
    lab.put("npub-host", bot.npub());
    let friend = lab.wait("npub-friend", 300).await.expect("friend's npub");
    let guest = lab.wait("npub-guest", 300).await.expect("guest's npub");

    let sent = bot.dm(friend.as_str()).send_bytes(APP.to_vec(), "snek.xdc", PostOptions::default()).await;
    checks.check("send the app to friend", sent.is_ok(), crate::outcome(&sent));
    let Ok(msg) = sent else { return };
    lab.put("app-msg", &msg);
    let opened = Opened::open(&friend, &msg).await;
    checks.check("open the instance", opened.is_ok(), crate::outcome(&opened));
    let Ok(o) = opened else { return };
    let played = play(&o, "host").await;
    checks.check("host plays", played.as_ref().is_ok_and(|n| *n > 0), crate::outcome(&played));
    let stale = Opened::open_at(&friend, "pending-1", Some(&o.topic)).await.map(|s| s.message_id);
    checks.check("a stale id finds the game by its topic", stale.as_deref() == Ok(msg.as_str()), crate::outcome(&stale));

    let invited = async {
        let (inv, file) = o.invite("Snek", None).await?;
        let me = vector_core::my_public_key().ok_or("no key")?;
        let to = { use vector_sdk::nostr::FromBech32; vector_sdk::nostr::PublicKey::from_bech32(&guest).map_err(|e| e.to_string())? };
        let rumor = invite::dm_rumor(me, &to, &inv, &file, None, crate::now_ms());
        let id = rumor.id.ok_or("no id")?.to_hex();
        vector_core::sending::send_rumor_dm(&guest, &id, rumor, &vector_core::sending::SendConfig::headless(), Arc::new(Quiet)).await.map(|_| ())
    }
    .await;
    checks.check("invite guest", invited.is_ok(), crate::outcome(&invited));
    lab.put("invited", "1");

    let r = reads(&o, "guest", 180).await;
    checks.check("host reads the guest's move", r.is_ok(), crate::outcome(&r));

    // A Channel game: the guest is no member, so the instance must open to guests.
    let channel = async {
        let c = bot.create_community("vector-lab invite", lab.community("invite")).await.map_err(|e| e.to_string())?;
        let ch = c.primary_channel().ok_or("no primary channel")?;
        let msg = ch.send_bytes(APP.to_vec(), "snek.xdc", PostOptions::default()).await.map_err(|e| e.to_string())?;
        let o = Opened::open(ch.id(), &msg).await?;
        play(&o, "host2").await?;
        let (inv, file) = o.invite("Snek", None).await?;
        let me = vector_core::my_public_key().ok_or("no key")?;
        let to = { use vector_sdk::nostr::FromBech32; vector_sdk::nostr::PublicKey::from_bech32(&guest).map_err(|e| e.to_string())? };
        let rumor = invite::dm_rumor(me, &to, &inv, &file, None, crate::now_ms());
        let id = rumor.id.ok_or("no id")?.to_hex();
        vector_core::sending::send_rumor_dm(&guest, &id, rumor, &vector_core::sending::SendConfig::headless(), Arc::new(Quiet)).await.map_err(|e| e.to_string())?;
        Ok::<_, String>(o)
    }
    .await;
    checks.check("invite guest to a Channel game", channel.is_ok(), crate::outcome(&channel));
    lab.put("invited2", "1");
    if let Ok(o) = channel {
        let r = reads(&o, "guest2", 180).await;
        checks.check("host reads the guest's Channel move", r.is_ok(), crate::outcome(&r));
    }

    let solo = async {
        let s = Solo::open("vector-lab-snek");
        s.send(&serde_json::json!({ "payload": "solo1" }))?;
        s.send(&serde_json::json!({ "payload": "solo2" }))?;
        let hosted = host::host_solo("vector-lab-snek", "Snek", None, APP).await?;
        let o = Opened::guest(&hosted.topic)?;
        if !o.is_app_sender {
            return Err("the host isn't the app's sender".to_string());
        }
        if o.flush().await? != 2 {
            return Err("the solo save didn't go out with the hosted game".to_string());
        }
        let (inv, file) = o.invite("Snek", None).await?;
        let me = vector_core::my_public_key().ok_or("no key")?;
        let to = { use vector_sdk::nostr::FromBech32; vector_sdk::nostr::PublicKey::from_bech32(&guest).map_err(|e| e.to_string())? };
        let rumor = invite::dm_rumor(me, &to, &inv, &file, None, crate::now_ms());
        let id = rumor.id.ok_or("no id")?.to_hex();
        vector_core::sending::send_rumor_dm(&guest, &id, rumor, &vector_core::sending::SendConfig::headless(), Arc::new(Quiet)).await.map_err(|e| e.to_string())?;
        lab.put("topic3", &hosted.topic);
        Ok::<_, String>(o)
    }
    .await;
    checks.check("host a solo game and invite guest", solo.is_ok(), crate::outcome(&solo));
    lab.put("invited3", "1");
    if let Ok(o) = solo {
        let r = reads(&o, "guest3", 180).await;
        checks.check("host reads the guest's move in the hosted game", r.is_ok(), crate::outcome(&r));
        let public = async {
            let (inv, file) = o.make_public("Snek", None).await?;
            let client = vector_core::nostr_client().ok_or("no client")?;
            vector_core::sign_and_send(&client, invite::lobby_event(&inv, &file, vector_core::clock::now_secs())?).await?;
            Ok::<_, String>(())
        }
        .await;
        checks.check("host makes the hosted game Public", public.is_ok(), crate::outcome(&public));
        lab.put("public", "1");
        if public.is_ok() {
            let r = reads(&o, "lobby", 180).await;
            checks.check("host reads the lobby joiner's move", r.is_ok(), crate::outcome(&r));
        }
    }
    lab.wait("done-friend", 240).await;
    lab.wait("done-guest", 240).await;
    bot.logout().await;
}

async fn friend(lab: Lab) {
    let mut checks = Checks::new(&lab, "friend");
    let (bot, _seen) = bot(&lab, "friend").await;
    list_inbox().await;
    lab.put("npub-friend", bot.npub());
    let host = lab.wait("npub-host", 300).await.expect("host's npub");
    let msg = lab.wait("app-msg", 300).await.expect("the app message");
    let t = std::time::Instant::now();
    let opened = loop {
        match Opened::open(&host, &msg).await {
            Ok(o) => break Ok(o),
            Err(e) if t.elapsed().as_secs() > 120 => break Err(e),
            Err(_) => tokio::time::sleep(Duration::from_secs(2)).await,
        }
    };
    checks.check("the app arrives", opened.is_ok(), crate::outcome(&opened));
    if let Ok(o) = opened {
        let r = reads(&o, "guest", 240).await;
        checks.check("friend reads the guest's move", r.is_ok(), crate::outcome(&r));
    }

    // A stranger to the hosted game: it joins from the host's lobby alone.
    lab.wait("public", 600).await;
    let joined = async {
        use vector_sdk::nostr::FromBech32;
        let pk = vector_sdk::nostr::PublicKey::from_bech32(&host).map_err(|e| e.to_string())?;
        let t = std::time::Instant::now();
        let inv = loop {
            if let Some(inv) = invite::fetch_lobby(&pk).await {
                break inv;
            }
            if t.elapsed().as_secs() > 60 {
                return Err("no lobby".to_string());
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        };
        if inv.file.is_none() {
            return Err("the lobby carries no app".to_string());
        }
        let topic = inv.topic.clone();
        let message_id = format!("lobby:{}", inv.id);
        invite::join(inv, "lobby", &message_id)?;
        let o = Opened::guest(&topic)?;
        reads(&o, "solo2", 120).await?;
        play(&o, "lobby").await
    }
    .await;
    checks.check("join the Public game from its lobby and play", joined.as_ref().is_ok_and(|n| *n > 0), crate::outcome(&joined));

    lab.put("done-friend", "1");
    lab.wait("done-guest", 240).await;
    bot.logout().await;
}

async fn guest(lab: Lab) {
    let mut checks = Checks::new(&lab, "guest");
    let (bot, _seen) = bot(&lab, "guest").await;
    list_inbox().await;
    lab.put("npub-guest", bot.npub());
    let host = lab.wait("npub-host", 300).await.expect("host's npub");
    lab.wait("invited", 300).await;
    let t = std::time::Instant::now();
    let card = loop {
        let found = bot.dm(host.as_str()).history(20).await.into_iter().find(|m| m.xdc_invite.is_some());
        if found.is_some() || t.elapsed().as_secs() > 120 {
            break found;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    };
    checks.check("the invite arrives", card.is_some(), if card.is_some() { "ok" } else { "no invite in the DM" });
    let Some(card) = card else {
        lab.put("done-guest", "1");
        return;
    };
    let inv = *card.xdc_invite.clone().unwrap();
    checks.check("no instance of its own", card.attachments.iter().all(|a| a.webxdc_topic.is_none()), "attachment carries no topic");
    let topic = inv.topic.clone();
    let joined = invite::join(inv, &host, &card.id);
    checks.check("join", joined.is_ok(), crate::outcome(&joined));
    let opened = Opened::guest(&topic);
    checks.check("open as a guest", opened.is_ok(), crate::outcome(&opened));
    if let Ok(o) = opened {
        let r = reads(&o, "host", 120).await;
        checks.check("guest reads the host's move", r.is_ok(), crate::outcome(&r));
        let played = play(&o, "guest").await;
        checks.check("guest plays", played.as_ref().is_ok_and(|n| *n > 0), crate::outcome(&played));
    }

    lab.wait("invited2", 300).await;
    let t = std::time::Instant::now();
    let card2 = loop {
        let found = bot.dm(host.as_str()).history(20).await.into_iter().find(|m| m.xdc_invite.as_ref().is_some_and(|i| i.topic != topic));
        if found.is_some() || t.elapsed().as_secs() > 120 {
            break found;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    };
    checks.check("the Channel invite arrives", card2.is_some(), if card2.is_some() { "ok" } else { "no second invite" });
    if let Some(card2) = card2 {
        let inv = *card2.xdc_invite.clone().unwrap();
        let topic2 = inv.topic.clone();
        let r = async {
            invite::join(inv, &host, &card2.id)?;
            let o = Opened::guest(&topic2)?;
            reads(&o, "host2", 120).await?;
            play(&o, "guest2").await
        }
        .await;
        checks.check("guest plays the Channel game", r.as_ref().is_ok_and(|n| *n > 0), crate::outcome(&r));
    }

    lab.wait("invited3", 300).await;
    let topic3 = lab.wait("topic3", 30).await.unwrap_or_default();
    let t = std::time::Instant::now();
    let card3 = loop {
        let found = bot.dm(host.as_str()).history(20).await.into_iter().find(|m| m.xdc_invite.as_ref().is_some_and(|i| i.topic == topic3));
        if found.is_some() || t.elapsed().as_secs() > 120 {
            break found;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    };
    checks.check("the hosted game's invite arrives", card3.is_some(), if card3.is_some() { "ok" } else { "no third invite" });
    if let Some(card3) = card3 {
        let inv = *card3.xdc_invite.clone().unwrap();
        let r = async {
            invite::join(inv, &host, &card3.id)?;
            let o = Opened::guest(&topic3)?;
            reads(&o, "solo2", 120).await?;
            reads(&o, "solo1", 5).await?;
            play(&o, "guest3").await
        }
        .await;
        checks.check("guest picks up the solo save and plays", r.as_ref().is_ok_and(|n| *n > 0), crate::outcome(&r));
    }
    lab.put("done-guest", "1");
    lab.wait("done-friend", 240).await;
    bot.logout().await;
}

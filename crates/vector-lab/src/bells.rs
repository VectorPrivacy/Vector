//! Closed phones ringing for a Community, through the real pusher over real relays. Three phones
//! register and their processes end. What the others then send, a ban, a demotion and the
//! pusher's death must leave each phone rung for exactly what its own settings ask for.
//!
//! Build with `VECTOR_PUSHER` as [`crate::push`] says and `VECTOR_PUSHER_RELAYS` naming the relays
//! run on, and `cargo build -p vector-pusher` beside it: the pusher is the debug build next to
//! this binary, which posts to this scenario instead of a push service.

use crate::{bot, push, Checks, Lab};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use vector_core::notify::{self, NotifyLevel};
use vector_core::community::bells;
use vector_sdk::*;

const PHONES: [&str; 3] = ["loud", "quiet", "banned"];

pub async fn run(role: &str, lab: Lab) {
    match role {
        "pusher" => pusher(lab).await,
        "owner" => owner(lab).await,
        "mod" => moderator(lab).await,
        "sender" => sender(lab).await,
        who => match who.strip_suffix("-open") {
            Some(phone) => open(phone, lab).await,
            None => phone(who, lab).await,
        },
    }
}

/// Keep every push as `rung/<n>`, and run the pusher, killing it when asked.
async fn pusher(lab: Lab) {
    let mut checks = Checks::new(&lab, "pusher");
    let key = lab.dir.join("pusher.key");
    std::fs::write(&key, push::PUSHER_SECRET).unwrap();
    let rung = lab.dir.join("rung");
    std::fs::create_dir_all(&rung).unwrap();
    let sink = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}/", sink.local_addr().unwrap());
    tokio::spawn(async move {
        for n in 0.. {
            let Ok((mut s, _)) = sink.accept().await else { return };
            let to = rung.join(format!("{n:06}"));
            tokio::spawn(async move {
                let (mut got, mut buf) = (Vec::new(), [0u8; 8192]);
                let body = loop {
                    let Ok(read @ 1..) = s.read(&mut buf).await else { return };
                    got.extend_from_slice(&buf[..read]);
                    let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
                    let head = String::from_utf8_lossy(&got[..end]).to_ascii_lowercase();
                    let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
                    if got.len() >= end + 4 + len {
                        break got[end + 4..].to_vec();
                    }
                };
                std::fs::write(to, body).unwrap();
                let _ = s.write_all(b"HTTP/1.1 201 Created\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
            });
        }
    });
    let start = || -> Child {
        let log = std::fs::File::options().create(true).append(true).open(lab.dir.join("vector-pusher.log")).unwrap();
        Command::new(std::env::current_exe().unwrap().with_file_name("vector-pusher"))
            .current_dir(&lab.dir)
            .env("PUSHER_KEY_FILE", &key)
            .env("PUSHER_RELAYS", push::relays().join(","))
            .env("PUSHER_TEST_SINK", &at)
            .env("PUSHER_REPORT_SECS", "5")
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .stdin(Stdio::null())
            .spawn()
            .expect("`cargo build -p vector-pusher` first")
    };
    let mut child = start();
    tokio::time::sleep(Duration::from_secs(2)).await;
    checks.check("running", matches!(child.try_wait(), Ok(None)), "");
    lab.put("pusher-up", "1");
    if lab.wait("kill-pusher", 900).await.is_some() {
        let _ = child.kill();
        let _ = child.wait();
        child = start();
        tokio::time::sleep(Duration::from_secs(3)).await;
        checks.check("back after being killed", matches!(child.try_wait(), Ok(None)), "");
        lab.put("pusher-back", "1");
    }
    lab.wait("done", 900).await;
    let _ = child.kill();
    let _ = child.wait();
}

/// What an app does once signed in, which a bot doesn't.
async fn as_an_app() {
    let client = vector_core::state::nostr_client().unwrap();
    vector_core::synced_prefs::hydrate_all(&client).await;
    bells::start(false);
}

struct Place {
    community: String,
    general: String,
    invite: String,
}

async fn place(lab: &Lab) -> Place {
    let v: Value = serde_json::from_str(&lab.wait("state.json", 300).await.expect("the owner's Community")).unwrap();
    let f = |k: &str| v[k].as_str().unwrap().to_string();
    Place { community: f("community"), general: f("general"), invite: f("invite") }
}

/// Say it, and what the phones should make of it.
async fn say(lab: &Lab, ch: &Channel, text: &str, rings: &[&str]) {
    let sent = ch.send(text).await;
    if let Err(e) = &sent {
        println!("[say] {text}: {e}");
    }
    let mut all: BTreeMap<String, Vec<String>> = lab.wait("expected", 1).await.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    for r in rings {
        all.entry(r.to_string()).or_default().push(text.to_string());
    }
    lab.put("expected", &serde_json::to_string(&all).unwrap());
    // One second apart, so that a phone's list has one order.
    tokio::time::sleep(Duration::from_millis(1500)).await;
}

async fn owner(lab: Lab) {
    let mut checks = Checks::new(&lab, "owner");
    lab.wait("pusher-up", 60).await.expect("the pusher");
    let (bot, _seen) = bot(&lab, "owner").await;
    as_an_app().await;
    let c = bot.create_community(&format!("vector-lab bells {}", crate::now_ms() / 1000), lab.community("bells")).await.expect("a Community");
    let general = c.primary_channel().expect("its first Channel");
    // One Channel alone is a group chat, which rings for every message by default.
    c.create_channel("other").await.expect("a Channel");
    let staff = c
        .create_role(RoleSpec::new("Staff").permissions(Permissions::BAN | Permissions::MANAGE_CHANNELS | Permissions::MENTION_EVERYONE))
        .await
        .expect("a Role");
    let invite = c.create_invite().await.expect("an invite");
    lab.put("state.json", &json!({ "community": c.id(), "general": general.id(), "invite": invite }).to_string());

    let deputy = lab.wait("npub-mod", 300).await.expect("the moderator joined");
    for _ in 0..240 {
        if c.members().await.iter().any(|m| m.npub() == deputy) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let made = c.member(&deputy).add_role(&staff).await;
    checks.check("make a moderator", made.is_ok(), crate::outcome(&made));
    lab.put("promoted", "1");
    lab.wait("staffed", 300).await.expect("the moderator settled in");
    for p in PHONES {
        lab.wait(&format!("closed-{p}"), 400).await.expect("a phone closed");
    }
    lab.put("all-closed", "1");

    lab.wait("ban-done", 400).await.expect("the ban");
    tokio::time::sleep(Duration::from_secs(5)).await;
    say(&lab, &general, "@everyone after the ban", &["loud", "quiet"]).await;
    let gone = c.member(&deputy).remove_role(&staff).await;
    checks.check("demote the moderator", gone.is_ok(), crate::outcome(&gone));
    tokio::time::sleep(Duration::from_secs(15)).await;
    say(&lab, &general, "@everyone after the demotion", &["loud", "quiet"]).await;
    lab.put("kill-pusher", "1");
    lab.wait("pusher-back", 60).await.expect("the pusher back");
    say(&lab, &general, "@everyone after the crash", &["loud", "quiet"]).await;
    tokio::time::sleep(Duration::from_secs(6)).await;
    lab.put("read", "1");
    for p in PHONES {
        lab.wait(&format!("read-{p}"), 200).await;
    }
    lab.put("done", "1");
    let gone = c.dissolve().await;
    checks.check("dissolve", gone.is_ok(), crate::outcome(&gone));
}

async fn moderator(lab: Lab) {
    let mut checks = Checks::new(&lab, "mod");
    let (bot, _seen) = bot(&lab, "mod").await;
    as_an_app().await;
    let p = place(&lab).await;
    let c = bot.join(&p.invite).await.expect("join");
    lab.put("npub-mod", bot.npub());
    let me = c.member(bot.npub());
    for _ in 0..480 {
        if me.can(Permissions::BAN) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    checks.check("may ban", me.can(Permissions::BAN), "");
    // The card, then the owner's or our own turn at naming who moderates.
    tokio::time::sleep(Duration::from_secs(20)).await;
    lab.put("staffed", "1");
    lab.wait("said", 600).await.expect("the messages");
    let who = lab.wait("npub-banned", 5).await.unwrap();
    let banned = c.member(&who).ban().await;
    checks.check("ban a closed phone", banned.is_ok(), crate::outcome(&banned));
    tokio::time::sleep(Duration::from_secs(15)).await;
    lab.put("ban-done", "1");
    lab.wait("done", 600).await;
}

async fn sender(lab: Lab) {
    let mut checks = Checks::new(&lab, "sender");
    let (bot, _seen) = bot(&lab, "sender").await;
    let p = place(&lab).await;
    let joined = bot.join(&p.invite).await;
    checks.check("join", joined.is_ok(), crate::outcome(&joined));
    lab.wait("all-closed", 600).await.expect("the phones");
    let ch = bot.channel(p.general);
    let at = async |who: &str| format!("@{}", lab.wait(&format!("npub-{who}"), 5).await.unwrap());
    say(&lab, &ch, "nothing special", &["loud"]).await;
    say(&lab, &ch, &format!("{} look", at("quiet").await), &["loud", "quiet"]).await;
    say(&lab, &ch, &format!("{} {} both", at("quiet").await, at("banned").await), &["loud", "quiet", "banned"]).await;
    // Not theirs to use.
    say(&lab, &ch, "@everyone from a member", &["loud"]).await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    lab.put("said", "1");
}

/// Register in a process of its own, so that nothing of the app is left once it closes.
async fn phone(who: &str, lab: Lab) {
    let mut checks = Checks::new(&lab, who);
    let (ua, auth) = push::subscription();
    lab.put(&format!("sub-{who}"), &json!({ "ua": push::b64(&ua.to_bytes()), "auth": push::b64(&auth) }).to_string());
    let exe = std::env::current_exe().unwrap();
    let ended = tokio::process::Command::new(exe).args(["--role", "bells", &format!("{who}-open")]).arg(&lab.dir).status().await;
    checks.check("closed", ended.is_ok_and(|s| s.success()), "its process ended");
    let up: Value = serde_json::from_str(&lab.wait(&format!("up-{who}"), 1).await.unwrap_or_default()).unwrap_or_default();
    checks.check("registered", up["ok"] == true, up["how"].to_string());
    lab.put(&format!("closed-{who}"), "1");

    lab.wait("read", 900).await.expect("everything was sent");
    // Opened again only to read what arrived, as the notification service does.
    let bot = VectorBot::builder().data_dir(lab.dir.join(who)).public().build().await.expect("open again");
    let mut heard = Vec::new();
    let mut unread = 0;
    let mut files: Vec<_> = std::fs::read_dir(lab.dir.join("rung")).unwrap().flatten().map(|f| f.path()).collect();
    files.sort();
    for f in files {
        let Ok(plain) = vector_push::webpush::decrypt(&ua, &auth, &std::fs::read(f).unwrap()) else { continue };
        match bells::ring::receive(&plain).await {
            bells::ring::Push::Heard(h) => heard.push((h.at_ms, h.text)),
            _ => unread += 1,
        }
    }
    heard.sort();
    let heard: Vec<String> = heard.into_iter().map(|(_, t)| t).collect();
    let all: BTreeMap<String, Vec<String>> = serde_json::from_str(&lab.wait("expected", 1).await.unwrap()).unwrap();
    let want = all.get(who).cloned().unwrap_or_default();
    checks.check("rang for exactly what it should have", heard == want && unread == 0, format!("heard {heard:?}, wanted {want:?}, unreadable {unread}"));
    bot.logout().await;
    lab.put(&format!("read-{who}"), "1");
}

async fn open(who: &str, lab: Lab) {
    let (bot, _seen) = bot(&lab, who).await;
    let sub: Value = serde_json::from_str(&lab.wait(&format!("sub-{who}"), 5).await.unwrap()).unwrap();
    let p = place(&lab).await;
    lab.wait("staffed", 300).await.expect("the moderator settled in");
    bot.join(&p.invite).await.expect("join");
    lab.put(&format!("npub-{who}"), bot.npub());
    if who == "loud" {
        notify::set_level(&p.general, Some(NotifyLevel::All)).unwrap();
    }
    let ua = push::ua_of(sub["ua"].as_str().unwrap());
    let auth = vector_push::unb64url(sub["auth"].as_str().unwrap()).unwrap();
    let adopted = vector_core::push::adopt(push::device(&ua, &auth)).await;
    as_an_app().await;
    let id = vector_core::community::CommunityId(vector_core::simd::hex::hex_to_bytes_32(&p.community));
    let mut last = Err("never tried".to_string());
    for _ in 0..20 {
        tokio::time::sleep(Duration::from_secs(2)).await;
        last = bells::phone::refresh(&id).await;
        if last.is_ok() {
            break;
        }
    }
    let ok = adopted.is_ok() && last.is_ok();
    lab.put(&format!("up-{who}"), &json!({ "ok": ok, "how": format!("adopt {}, register {}", crate::outcome(&adopted), crate::outcome(&last)) }).to_string());
    std::process::exit(0);
}

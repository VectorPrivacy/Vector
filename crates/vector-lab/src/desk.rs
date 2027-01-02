//! A phone quieted while its account is in use at a computer, through the real pusher over a
//! local relay. The phone sets up and closes; the computer is a second client of the same account;
//! the friend sends and counts what would have rung the phone. Every failure is broken on purpose.
//!
//! Build as [`crate::bells`] says, with `VECTOR_PUSHER_RELAYS=ws://127.0.0.1:7777` and Vector's
//! default relays pointed there. `LAB_OLD_PUSHER=<path>` runs a pusher without holding, which
//! must ring for everything.

use crate::{push, Checks, Lab, Seen};
use nostr_sdk::local_relay::LocalRelay;
use nostr_sdk::prelude::*;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use vector_push::{ticket, Notice, Ticket};
use vector_sdk::*;

/// How long the lab's pusher holds.
const WAIT: u64 = 12;
const PORT: u16 = 7777;

pub async fn run(role: &str, lab: Lab) {
    match role {
        "relay" => relay(lab).await,
        "pusher" => pusher(lab).await,
        "phone" => phone(lab).await,
        "computer" => computer(lab, "computer").await,
        "second" => computer(lab, "second").await,
        "third" => computer(lab, "third").await,
        _ => friend(lab).await,
    }
}

/// Wait to be told, unless the run ends first.
async fn turn(lab: &Lab, name: &str) -> bool {
    let until = Instant::now() + Duration::from_secs(900);
    while Instant::now() < until {
        if lab.dir.join(name).exists() {
            return true;
        }
        if lab.dir.join("done").exists() {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    false
}

async fn start_relay() -> LocalRelay {
    let relay = LocalRelay::builder().port(PORT).messages_per_minute(100_000).queries_per_minute(100_000).build();
    relay.run().await.expect("port 7777 free");
    relay
}

/// Serve the relay, and forget everything it holds when told to.
async fn relay(lab: Lab) {
    let mut relay = start_relay().await;
    lab.put("relay-up", "1");
    if turn(&lab, "wipe-relay").await {
        relay.shutdown();
        drop(relay);
        tokio::time::sleep(Duration::from_secs(2)).await;
        relay = start_relay().await;
        lab.put("relay-wiped", "1");
    }
    Checks::new(&lab, "relay").note("served", "");
    lab.wait("done", 900).await;
    relay.shutdown();
}

async fn pusher(lab: Lab) {
    let mut checks = Checks::new(&lab, "pusher");
    lab.wait("relay-up", 60).await.expect("the relay");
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
                std::fs::write(to.with_extension("tmp"), body).unwrap();
                std::fs::rename(to.with_extension("tmp"), to).unwrap();
                let _ = s.write_all(b"HTTP/1.1 201 Created\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
            });
        }
    });
    let binary = std::env::var_os("LAB_OLD_PUSHER").map_or_else(|| std::env::current_exe().unwrap().with_file_name("vector-pusher"), Into::into);
    let start = || -> Child {
        let log = std::fs::File::options().create(true).append(true).open(lab.dir.join("vector-pusher.log")).unwrap();
        Command::new(&binary)
            .current_dir(&lab.dir)
            .env("PUSHER_KEY_FILE", &key)
            .env("PUSHER_RELAYS", push::relays().join(","))
            .env("PUSHER_TEST_SINK", &at)
            .env("PUSHER_HELD_SECS", WAIT.to_string())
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
    if turn(&lab, "kill-pusher").await {
        // SIGKILL: nothing gets to tidy up.
        let _ = child.kill();
        let _ = child.wait();
        tokio::time::sleep(Duration::from_secs(2)).await;
        child = start();
        tokio::time::sleep(Duration::from_secs(2)).await;
        checks.check("back after being killed", matches!(child.try_wait(), Ok(None)), "");
        lab.put("pusher-back", "1");
    }
    lab.wait("done", 900).await;
    let _ = child.kill();
    let _ = child.wait();
}

async fn client(lab: &Lab, dir: &str, nsec: &str) -> (VectorBot, Seen) {
    let bot = VectorBot::builder().nsec(nsec).data_dir(lab.dir.join(dir)).public().build().await.expect("start");
    let seen = Seen::default();
    let gathered = seen.clone();
    let listener = bot.clone();
    tokio::spawn(async move {
        let _ = listener
            .run(move |_, event| {
                let gathered = gathered.clone();
                async move { gathered.0.lock().unwrap().push((crate::now_ms(), event)) }
            })
            .await;
    });
    let _ = seen.wait_for(120, |e| matches!(e, BotEvent::Ready { .. }).then_some(())).await;
    let _ = vector_core::inbox_relays::publish_inbox_relays(&vector_core::state::nostr_client().unwrap()).await;
    (bot, seen)
}

/// Turns push on, says hello so the friend gets a ticket, and closes. Opened again on `reopen`.
async fn phone(lab: Lab) {
    let mut checks = Checks::new(&lab, "phone");
    lab.wait("pusher-up", 60).await.expect("the pusher");
    let again = lab.dir.join("phone-closed").exists();
    let nsec = lab.wait("nsec", 60).await.expect("the account");
    let (bot, _seen) = client(&lab, "phone", &nsec).await;
    let friend = lab.wait("npub-friend", 300).await.expect("the friend");
    let (ua, auth) = push::subscription();
    let device = push::device(&ua, &auth);
    lab.put("sub", &serde_json::json!({ "ua": push::b64(&ua.to_bytes()), "auth": push::b64(&auth), "device": device }).to_string());
    let adopted = vector_core::push::adopt(device).await;
    checks.check("turn push on", adopted.is_ok(), crate::outcome(&adopted));
    let sent = bot.dm(friend.as_str()).send("desk lab: hello from the phone").await;
    checks.check("DM friend", sent.is_ok(), crate::outcome(&sent));
    assert!(!again);
    lab.wait("ticket-held", 200).await.expect("the friend holds a ticket");
    lab.put("phone-closed", "1");
    // Closed until the relay has forgotten, then opened as a phone is: its record goes out again.
    if turn(&lab, "reopen-phone").await {
        vector_core::push_desk::start(false);
        tokio::time::sleep(Duration::from_secs(8)).await;
        lab.put("phone-reopened", "1");
    }
    lab.wait("done", 900).await;
}

static IDLE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn probe() -> Option<f64> {
    Some(IDLE.load(std::sync::atomic::Ordering::Relaxed) as f64)
}

/// The same account at a computer, doing what the friend's cues say.
async fn computer(lab: Lab, name: &str) {
    let nsec = lab.wait("nsec", 60).await.expect("the account");
    if !turn(&lab, &format!("start-{name}")).await {
        Checks::new(&lab, name).note("not needed", "");
        return;
    }
    // "third" is the first computer opened again.
    let dir = if name == "third" { "computer" } else { name };
    let (_bot, seen) = client(&lab, dir, &nsec).await;
    let friend = lab.wait("npub-friend", 300).await.expect("the friend");
    vector_core::push_desk::set_input_probe(probe);
    vector_core::push_desk::start(true);
    Checks::new(&lab, name).note("signed in and held", "");
    lab.put(&format!("{name}-up"), "1");
    for n in 0.. {
        let Some(cue) = lab.wait(&format!("{name}-cue-{n}"), 900).await else { return };
        let (what, arg) = cue.split_once(' ').unwrap_or((cue.as_str(), ""));
        match what {
            // Read the message with this text, as a window in front of someone would.
            "read" => {
                let secs = seen
                    .wait_for(60, |e| match e {
                        BotEvent::Message(m) if !m.is_group && m.message.content == arg => Some(m.message.at / 1000),
                        _ => None,
                    })
                    .await
                    .expect("the computer received it");
                vector_core::read_sync::local_read(&friend, secs);
            }
            // The mouse was left this long ago.
            "idle" => IDLE.store(arg.parse().unwrap(), std::sync::atomic::Ordering::Relaxed),
            "away" => vector_core::presence::set_idle(true),
            "back" => vector_core::presence::set_idle(false),
            "crash" => std::process::exit(0),
            "quit" => {
                vector_core::presence::shutdown().await;
                std::process::exit(0);
            }
            _ => {}
        }
        lab.put(&format!("{name}-did-{n}"), "1");
    }
}

struct Friend {
    lab: Lab,
    checks: Checks,
    bot: VectorBot,
    phone: String,
    ua: p256::SecretKey,
    auth: Vec<u8>,
    seen_rings: usize,
    cues: std::collections::HashMap<&'static str, usize>,
}

struct Ring {
    text: String,
}

impl Friend {
    fn rings(&self) -> Vec<Ring> {
        let mut files: Vec<_> = std::fs::read_dir(self.lab.dir.join("rung")).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_none()).collect();
        files.sort();
        files
            .iter()
            .skip(self.seen_rings)
            .filter_map(|f| vector_push::webpush::decrypt(&self.ua, &self.auth, &std::fs::read(f).unwrap()).ok())
            .filter_map(|plain| serde_json::from_slice::<serde_json::Value>(&plain).ok())
            .map(|v| {
                let d = &v["notification"]["data"];
                Ring { text: d["x"].as_str().unwrap_or_default().into() }
            })
            .collect()
    }

    /// Forget what has rung so far.
    fn clear(&mut self) {
        self.seen_rings = std::fs::read_dir(self.lab.dir.join("rung")).unwrap().flatten().filter(|f| f.path().extension().is_none()).count();
    }

    async fn cue(&mut self, who: &'static str, cue: &str) {
        let n = self.cues.entry(who).or_default();
        let (at, did) = (format!("{who}-cue-{n}"), format!("{who}-did-{n}"));
        *n += 1;
        self.lab.put(&at, cue);
        if cue != "crash" && cue != "quit" {
            self.lab.wait(&did, 90).await.expect("the computer did it");
        }
    }

    async fn say(&mut self, text: &str) {
        let sent = self.bot.dm(self.phone.as_str()).send(text).await;
        if let Err(e) = sent {
            self.checks.check("send", false, e.to_string());
        }
    }

    /// Wait for the first ring, then a little for any more; how long the first took.
    async fn next(&mut self, within: u64) -> (Vec<String>, f64) {
        let t = Instant::now();
        while self.rings().is_empty() && t.elapsed().as_secs() < within {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let took = t.elapsed().as_secs_f64();
        tokio::time::sleep(Duration::from_secs(3)).await;
        let got = self.rings().into_iter().map(|r| r.text).collect();
        self.clear();
        (got, took)
    }

    /// Rings for exactly `want`, after at least `from` and under `to` seconds.
    async fn rang(&mut self, name: &str, want: &[&str], from: f64, to: f64) {
        let (mut got, took) = self.next(to as u64 + 5).await;
        got.sort();
        let ok = got == want && took >= from && took <= to;
        self.checks.check(name, ok, format!("rang {got:?} after {took:.1}s, wanted {want:?} between {from} and {to}s"));
    }

    async fn silent(&mut self, name: &str) {
        tokio::time::sleep(Duration::from_secs(WAIT + 7)).await;
        let got: Vec<String> = self.rings().into_iter().map(|r| r.text).collect();
        self.clear();
        self.checks.check(name, got.is_empty(), format!("rang {got:?}"));
    }

    fn tickets(&self) -> Vec<Ticket> {
        let held: std::collections::HashMap<String, Vec<Ticket>> =
            vector_core::db::settings::get_sql_setting("push_held".into()).ok().flatten().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        held.get(&self.phone).cloned().unwrap_or_default()
    }

    async fn publish(&self, event: &Event) {
        let c = vector_core::nostr_client_builder().build();
        for r in push::relays() {
            let _ = c.add_relay(r.as_str()).await;
        }
        c.connect().and_wait(Duration::from_secs(5)).await;
        let _ = c.send_event(event).await;
        c.shutdown().await;
    }

    /// A push request as an app without holding writes it: no seen tag, no urgency.
    async fn old_app_sends(&self, t: &Ticket, sealed: &str, kind: &str, text: &str, ttl: u32) {
        let now = Timestamp::now().as_secs();
        let notice = Notice { h: t.h.clone(), kind: kind.into(), msg: "f".repeat(64), ts: now * 1000, text: text.into() };
        let plain = notice.message(&t.origin, &t.mk).unwrap();
        let body = vector_push::webpush::encrypt(&vector_push::unb64url(&t.p256dh).unwrap(), &vector_push::unb64url(&t.auth).unwrap(), &plain).unwrap();
        let pusher = PublicKey::from_hex(&t.pusher).unwrap();
        self.publish(&vector_push::Request::new(sealed, &body, ttl).event(&pusher).unwrap()).await;
    }
}

async fn friend(lab: Lab) {
    let mut checks = Checks::new(&lab, "friend");
    let ours = Keys::parse(push::PUSHER_SECRET).unwrap().public_key().to_hex();
    if option_env!("VECTOR_PUSHER") != Some(ours.as_str()) {
        checks.check("built for the lab's pusher", false, format!("rebuild with VECTOR_PUSHER={ours}"));
        lab.put("done", "1");
        return;
    }
    let old_pusher = std::env::var_os("LAB_OLD_PUSHER").is_some();
    lab.wait("pusher-up", 60).await.expect("the pusher");
    let nsec = Keys::generate().secret_key().to_bech32().unwrap();
    lab.put("nsec", &nsec);
    let phone = Keys::parse(&nsec).unwrap().public_key().to_bech32().unwrap();
    let (bot, seen) = crate::bot(&lab, "friend").await;
    let _ = vector_core::inbox_relays::publish_inbox_relays(&vector_core::state::nostr_client().unwrap()).await;
    lab.put("npub-friend", bot.npub());
    seen.wait_for(120, |e| matches!(e, BotEvent::Message(m) if !m.is_group && m.author().as_deref() == Some(phone.as_str())).then_some(())).await.expect("the phone's hello");

    let sub: serde_json::Value = serde_json::from_str(&lab.wait("sub", 60).await.unwrap()).unwrap();
    let mut f = Friend {
        checks,
        bot,
        phone,
        ua: push::ua_of(sub["ua"].as_str().unwrap()),
        auth: vector_push::unb64url(sub["auth"].as_str().unwrap()).unwrap(),
        seen_rings: 0,
        cues: Default::default(),
        lab,
    };
    for _ in 0..90 {
        if !f.tickets().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    f.checks.check("holds the phone's ticket", !f.tickets().is_empty(), "");
    f.lab.put("ticket-held", "1");
    f.lab.wait("phone-closed", 60).await.expect("the phone closed");
    tokio::time::sleep(Duration::from_secs(8)).await;
    f.clear();

    f.say("a: no computer yet").await;
    f.rang("rings straight away with no computer", &["a: no computer yet"], 0.0, 7.0).await;

    f.lab.put("start-computer", "1");
    f.lab.wait("computer-up", 120).await.expect("the computer");
    tokio::time::sleep(Duration::from_secs(8)).await;

    f.say("b: read at the computer").await;
    f.cue("computer", "read b: read at the computer").await;
    if old_pusher {
        f.rang("a pusher without holding rings as before", &["b: read at the computer"], 0.0, 8.0).await;
        f.say("b2: unread").await;
        f.rang("and again", &["b2: unread"], 0.0, 8.0).await;
        f.cue("computer", "quit").await;
        f.lab.put("done", "1");
        return;
    }
    f.silent("read at the computer: the phone stays quiet").await;

    let w = WAIT as f64;
    f.cue("computer", "idle 600").await;
    f.say("c: window open, nobody there").await;
    f.cue("computer", "read c: window open, nobody there").await;
    f.rang("marked read with nobody there still rings", &["c: window open, nobody there"], w - 1.0, w + 8.0).await;

    for t in ["d1", "d2", "d3"] {
        f.say(t).await;
    }
    f.rang("three unread ring once, with the newest", &["d3"], w - 5.0, w + 8.0).await;

    f.cue("computer", "idle 0").await;
    f.say("e: read").await;
    f.cue("computer", "read e: read").await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    f.cue("computer", "idle 600").await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    f.say("f: after walking off").await;
    f.rang("only the unread one rings", &["f: after walking off"], w - 1.0, w + 8.0).await;

    f.say("g: then the computer goes idle").await;
    tokio::time::sleep(Duration::from_secs(5)).await;
    f.cue("computer", "away").await;
    f.rang("letting go rings at once", &["g: then the computer goes idle"], 0.0, 5.0).await;
    f.say("g2: while away").await;
    f.rang("and nothing waits while it is away", &["g2: while away"], 0.0, 7.0).await;
    f.cue("computer", "back").await;
    tokio::time::sleep(Duration::from_secs(5)).await;

    let t = f.tickets().remove(0);
    f.publish(&t.request(&Notice { h: String::new(), kind: "call".into(), msg: "call-1".into(), ts: 1, text: "call".into() }, 60).unwrap()).await;
    f.rang("a call rings while held", &["call"], 0.0, 4.0).await;
    let sealed = t.sealed.clone();
    f.old_app_sends(&t, &sealed, "call", "old call", 60).await;
    f.rang("an older app's call rings too", &["old call"], 0.0, 4.0).await;

    f.old_app_sends(&t, &sealed, "dm", "old unread", 600).await;
    f.rang("an older app's unread message rings after the wait", &["old unread"], w - 1.0, w + 6.0).await;

    let cap = vector_push::Capability {
        endpoint: sub["device"]["endpoint"].as_str().unwrap().into(),
        vapid: sub["device"]["vapid"].as_str().unwrap().into(),
        cap: "ab".repeat(16),
        ..Default::default()
    };
    let old_seal = ticket::seal(&PublicKey::from_hex(&t.pusher).unwrap(), &cap).unwrap();
    f.old_app_sends(&t, &old_seal, "dm", "old ticket", 600).await;
    f.rang("a ticket from before holding rings straight away", &["old ticket"], 0.0, 4.0).await;

    f.cue("computer", "idle 600").await;
    f.say("h: pusher killed while holding").await;
    tokio::time::sleep(Duration::from_secs(6)).await;
    f.checks.check("held at the moment of the kill", f.rings().is_empty(), "");
    f.lab.put("kill-pusher", "1");
    f.lab.wait("pusher-back", 60).await.expect("the pusher back");
    f.rang("a killed pusher still rings it", &["h: pusher killed while holding"], 0.0, w + 6.0).await;

    // Nobody tells the restarted pusher again: it remembers who was holding.
    f.say("h2: after the restart").await;
    f.rang("the hold survived the restart", &["h2: after the restart"], w - 1.0, w + 8.0).await;

    f.cue("computer", "crash").await;
    f.say("i: computer died").await;
    f.rang("a computer that dies only delays it", &["i: computer died"], w - 1.0, w + 8.0).await;

    // The relay forgets everything; the phone opens again and says its record anew.
    f.lab.put("wipe-relay", "1");
    f.lab.wait("relay-wiped", 60).await.expect("a fresh relay");
    tokio::time::sleep(Duration::from_secs(20)).await;
    let _ = vector_core::inbox_relays::publish_inbox_relays(&vector_core::state::nostr_client().unwrap()).await;
    f.lab.put("reopen-phone", "1");
    f.lab.wait("phone-reopened", 120).await.expect("the phone again");
    f.lab.put("start-second", "1");
    f.lab.wait("second-up", 120).await.expect("a new computer");
    tokio::time::sleep(Duration::from_secs(12)).await;
    f.clear();
    f.cue("second", "idle 600").await;
    f.say("j: a new computer, after a lost record").await;
    f.rang("a lost record repairs itself and a new computer holds", &["j: a new computer, after a lost record"], w - 1.0, w + 8.0).await;
    // The first computer died holding. Opened again and both closed, nothing waits.
    f.cue("second", "quit").await;
    f.say("k: computers closing").await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    f.lab.put("start-third", "1");
    f.lab.wait("third-up", 120).await.expect("the first computer again");
    f.cue("third", "idle 600").await;
    f.cue("third", "quit").await;
    f.rang("closing the computers lets go", &["k: computers closing"], 0.0, w - 2.0).await;
    f.say("l: all closed").await;
    f.rang("and nothing waits after", &["l: all closed"], 0.0, 7.0).await;
    f.lab.put("done", "1");
}

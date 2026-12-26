//! Live presence between bots on real relays. `a` grants `b` and `c`; both watch `a` and time
//! how long each of `a`'s changes takes to reach them. Then `a` blocks `b`: `b` must lose sight of
//! `a` while `c`, still granted, follows `a` onto its new key through the re-seed envelope. Last,
//! `a` quits cleanly and both must read it offline at once; with `--long`, `a` instead dies
//! without a word and both must read it offline within 12 minutes.

use crate::{bot, now_ms, Checks, Lab};
use std::time::Duration;
use vector_sdk::*;

/// A change seen within this long passes; the plan's target is well under a second.
const LIVE_MS: u64 = 2_000;
/// A settings change (status, status line) is held for the settle window before it goes out.
const SETTLED_MS: u64 = 3_000 + LIVE_MS;
/// The status line `a` sets: it travels sealed, inside presence.
const STATUS: &str = "brb, testing the lab";

pub async fn run(role: &str, lab: Lab) {
    match role {
        "a" => publisher(lab).await,
        who => viewer(who, lab).await,
    }
}

/// Wait up to `secs` for `f` to hold of `a`'s presence as `bot` sees it; when it did (unix ms).
async fn sees(bot: &VectorBot, a: &str, secs: u64, f: impl Fn(&PresenceView) -> bool) -> Option<u64> {
    let t = std::time::Instant::now();
    while t.elapsed().as_secs() < secs {
        if f(&bot.presence(a)) {
            return Some(now_ms());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    None
}

async fn publisher(lab: Lab) {
    let mut checks = Checks::new(&lab, "a");
    let (bot, _seen) = bot(&lab, "a").await;
    lab.put("npub-a", bot.npub());
    let b = lab.wait("npub-b", 300).await.expect("b's npub");
    let c = lab.wait("npub-c", 300).await.expect("c's npub");
    for (who, npub) in [("b", &b), ("c", &c)] {
        let sent = bot.dm(npub.as_str()).send("presence lab: hello").await;
        checks.check(&format!("DM {who}"), sent.is_ok(), crate::outcome(&sent));
        bot.grant_presence(npub);
    }
    lab.put("granted", &now_ms().to_string());

    // Each step: change, stamp, wait for both viewers to report.
    let steps: [(&str, Box<dyn Fn(&VectorBot)>); 3] = [
        ("dnd", Box::new(|b: &VectorBot| drop(b.set_presence(PresenceStatus::Dnd)))),
        (
            "playing",
            Box::new(|b: &VectorBot| {
                b.set_activity(Some(Activity::Playing {
                    name: "Chess".into(),
                    app: None,
                    store: None,
                    details: Some("Ranked match".into()),
                    state: Some("Round 3 of 5".into()),
                    start: Some(now_ms()),
                    end: None,
                    party: Some([2, 4]),
                    loc: None,
                    join: None,
                    steam: None,
                    sid: None,
                }))
            }),
        ),
        ("online", Box::new(|b: &VectorBot| drop(b.set_presence(PresenceStatus::Auto)))),
    ];
    lab.wait("seen-online-b", 300).await;
    lab.wait("seen-online-c", 300).await;
    for (name, step) in steps {
        // Past the per-slot publish gap, so each change goes out on its own.
        tokio::time::sleep(Duration::from_secs(5)).await;
        step(&bot);
        lab.put(&format!("at-{name}"), &now_ms().to_string());
        lab.wait(&format!("seen-{name}-b"), 60).await;
        lab.wait(&format!("seen-{name}-c"), 60).await;
    }
    tokio::time::sleep(Duration::from_secs(5)).await;
    let set = bot.set_status(STATUS).await;
    checks.check("set a status line", set.is_ok(), crate::outcome(&set));
    lab.put("at-status", &now_ms().to_string());
    lab.wait("seen-status-b", 60).await;
    lab.wait("seen-status-c", 60).await;

    let blocked = bot.block(&b).await;
    checks.check("block b", blocked.is_ok(), crate::outcome(&blocked));
    lab.put("at-block", &now_ms().to_string());
    lab.wait("seen-block-b", 200).await;
    lab.wait("seen-block-c", 200).await;

    if lab.opts.long {
        lab.put("at-crash", &now_ms().to_string());
        // No logout: the slots must lapse on their own.
        std::process::exit(0);
    }
    lab.put("at-quit", &now_ms().to_string());
    bot.logout().await;
    checks.note("quit", "logged out");
}

async fn viewer(who: &str, lab: Lab) {
    let mut checks = Checks::new(&lab, who);
    let (bot, _seen) = bot(&lab, who).await;
    lab.put(&format!("npub-{who}"), bot.npub());
    let a = lab.wait("npub-a", 300).await.expect("a's npub");
    bot.watch_presence(&[a.as_str()]);
    let granted: u64 = lab.wait("granted", 300).await.and_then(|s| s.parse().ok()).unwrap_or_else(now_ms);
    let online = sees(&bot, &a, 120, |v| v.st.is_some()).await;
    checks.check("a's grant arrives and a reads online", online.is_some(), format!("{} ms after the grant went out", online.map(|t| t.saturating_sub(granted)).unwrap_or(0)));
    lab.put(&format!("seen-online-{who}"), "1");

    type Probe = fn(&PresenceView) -> bool;
    let probes: [(&str, Probe, u64); 3] = [
        ("dnd", |v| v.st == Some(St::Dnd), SETTLED_MS),
        ("playing", |v| v.act.iter().any(|a| matches!(a, Activity::Playing { name, party: Some([2, 4]), .. } if name == "Chess")), LIVE_MS),
        ("online", |v| v.st == Some(St::Online), SETTLED_MS),
    ];
    for (name, probe, within) in probes {
        let at: u64 = lab.wait(&format!("at-{name}"), 120).await.and_then(|s| s.parse().ok()).unwrap_or_else(now_ms);
        let seen = sees(&bot, &a, 30, probe).await;
        let lag = seen.map(|t| t.saturating_sub(at));
        checks.check(&format!("{name} reaches {who} live"), lag.is_some_and(|l| l <= within), format!("{lag:?} ms"));
        lab.put(&format!("seen-{name}-{who}"), "1");
    }
    let at: u64 = lab.wait("at-status", 120).await.and_then(|s| s.parse().ok()).unwrap_or_else(now_ms);
    let seen = sees(&bot, &a, 30, |v| v.text.as_deref() == Some(STATUS)).await;
    let lag = seen.map(|t| t.saturating_sub(at));
    checks.check(&format!("the status line reaches {who} live"), lag.is_some_and(|l| l <= SETTLED_MS), format!("{lag:?} ms"));
    lab.put(&format!("seen-status-{who}"), "1");

    // The block: b loses a; c follows a onto its new key.
    let at: u64 = lab.wait("at-block", 200).await.and_then(|s| s.parse().ok()).unwrap_or_else(now_ms);
    if who == "b" {
        let gone = sees(&bot, &a, 180, |v| v.st.is_none()).await;
        checks.check("blocked b reads a offline after the re-seed", gone.is_some(), format!("{:?} ms after the block", gone.map(|t| t.saturating_sub(at))));
        // And stays so: a keeps publishing under a key b can't derive.
        tokio::time::sleep(Duration::from_secs(20)).await;
        checks.check("and a stays hidden from b", bot.presence(&a).st.is_none(), format!("{:?}", bot.presence(&a).st));
    } else {
        // Past the coalesce window and the grace, the old key's slot is gone: still online means
        // the envelope carried c across.
        tokio::time::sleep(Duration::from_secs(120)).await;
        let still = sees(&bot, &a, 30, |v| v.st.is_some()).await;
        checks.check("c follows a through the re-seed envelope", still.is_some(), format!("{:?}", bot.presence(&a).st));
    }
    lab.put(&format!("seen-block-{who}"), "1");

    if lab.opts.long {
        let at: u64 = lab.wait("at-crash", 120).await.and_then(|s| s.parse().ok()).unwrap_or_else(now_ms);
        if who == "c" {
            let gone = sees(&bot, &a, 13 * 60, |v| v.st.is_none()).await;
            checks.check("a crashed: offline within 12 minutes", gone.is_some(), format!("{:?} s", gone.map(|t| t.saturating_sub(at) / 1000)));
        }
    } else if who == "c" {
        let at: u64 = lab.wait("at-quit", 120).await.and_then(|s| s.parse().ok()).unwrap_or_else(now_ms);
        let gone = sees(&bot, &a, 30, |v| v.st.is_none()).await;
        let lag = gone.map(|t| t.saturating_sub(at));
        checks.check("a quit: offline at once", lag.is_some_and(|l| l < 5_000), format!("{lag:?} ms"));
    }
    bot.logout().await;
}

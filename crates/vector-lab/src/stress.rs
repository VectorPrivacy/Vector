//! Bot components under load. `bot` serves a Community and a DM to every member `m0..`; the
//! members tap one shared button together, watch an update storm, and push each limit: the
//! largest answer and form, the rate limits, auto and long deferrals, a dropped interaction.
//! Then `bot` goes offline (clicks time out) and `bot2` comes back on the same key and history:
//! the old buttons answer again. Every first-answer latency is gathered into one spread.

use crate::components::{describe, held, id32, last, list_inbox};
use crate::{bot, now_ms, Checks, Lab, Seen};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use vector_sdk::ui::*;
use vector_sdk::vector_core::{self, components::client::{self as ix_client, Answered, Route}, components::interaction};
use vector_sdk::*;

const STORM: usize = 40;
const LONG_DEFER_SECS: u64 = 20;

pub async fn run(role: &str, lab: Lab) {
    match role {
        "bot" => host(lab, false).await,
        "bot2" => host(lab, true).await,
        m => member(m, lab).await,
    }
}

fn members(lab: &Lab) -> Vec<String> {
    (0..lab.opts.bots).map(|i| format!("m{i}")).collect()
}

fn tap_ui(n: u32) -> Components {
    Components::new().embed(Embed::new().title("Tap race").description(format!("{n} taps"))).row([Button::primary("tap", "Tap").into()])
}

fn dm_ui() -> PostOptions {
    PostOptions::default()
        .row([
            Button::secondary("big", "Biggest answer").into(),
            Button::secondary("auto", "Auto defer").into(),
            Button::secondary("long", "Long defer").into(),
            Button::secondary("drop", "Dropped").into(),
            Button::secondary("form", "Biggest form").into(),
        ])
        .row([Button::primary("after", "After a restart").into()])
        .row([StringSelect::new("pick").option("A", "a").option("B", "b").into()])
}

/// Discord's ceiling for one message: ten embeds sharing 6,000 characters, five rows of five.
fn biggest() -> Components {
    let mut c = Components::new();
    for e in 0..10 {
        c = c.embed(Embed::new().title(format!("Embed {e} {}", "t".repeat(40))).description("d".repeat(540)).color(0x5865F2));
    }
    for r in 0..5 {
        c = c.row((0..5).map(|b| Button::secondary(format!("b{r}{b}"), format!("Button {r}{b} {}", "l".repeat(60))).into()));
    }
    c
}

fn biggest_form() -> Modal {
    (0..5).fold(Modal::new("bigform", "Five long answers"), |m, i| m.input(format!("Answer {i}"), TextInput::paragraph(format!("a{i}")).length(1, 4000)))
}

async fn answer(ix: Interaction, taps: Arc<AtomicU32>, last_tap: Arc<std::sync::Mutex<(u64, u32)>>) {
    let r = match ix.custom_id() {
        "tap" => {
            let n = taps.fetch_add(1, Ordering::SeqCst) + 1;
            let r = ix.update(&format!("{n} taps"), Some(tap_ui(n))).await;
            let mut l = last_tap.lock().unwrap();
            *l = (now_ms(), n);
            r
        }
        "big" => ix.ephemeral("The biggest a message gets", Some(biggest())).await,
        "auto" => {
            tokio::time::sleep(Duration::from_secs(3)).await;
            ix.ephemeral("auto", None).await
        }
        "long" => {
            let _ = ix.defer().await;
            tokio::time::sleep(Duration::from_secs(LONG_DEFER_SECS)).await;
            ix.ephemeral("long", None).await
        }
        "drop" => Ok(()),
        "form" => ix.modal(biggest_form()).await,
        "bigform" => {
            let chars: usize = (0..5).map(|i| ix.text(&format!("a{i}")).map_or(0, |t| t.chars().count())).sum();
            ix.ephemeral(&format!("{chars} characters"), None).await
        }
        "pick" => ix.ephemeral(&format!("picked {}", ix.values().join(",")), None).await,
        "after" => ix.ephemeral("still here", None).await,
        _ => ix.fail(None).await,
    };
    if let Err(e) = r {
        println!("answer {} failed: {e}", ix.custom_id());
    }
}

async fn host(lab: Lab, second: bool) {
    let mut checks = Checks::new(&lab, if second { "bot2" } else { "bot" });
    if second {
        lab.wait("bot-down", 1800).await;
        tokio::time::sleep(Duration::from_secs(20)).await;
    }
    let bot = VectorBot::builder().data_dir(lab.dir.join("bot")).public().build().await.expect("start the bot");
    bot.command("count", "Count, privately").string("q", "Anything", true).ephemeral()
        .autocomplete("q", |ctx| async move { (0..25).map(|i| (format!("{}{i}", ctx.typed), format!("{i}"))).collect() })
        .run(|ctx| async move {
            let _ = ctx.reply(format!("counted {}", ctx.str("q").unwrap_or_default())).await;
        });
    let taps = Arc::new(AtomicU32::new(0));
    let last_tap = Arc::new(std::sync::Mutex::new((0u64, 0u32)));
    let seen = Seen::default();
    let gathered = seen.clone();
    let (t2, l2) = (taps.clone(), last_tap.clone());
    let users = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let u2 = users.clone();
    let listener = bot.clone();
    tokio::spawn(async move {
        let _ = listener
            .run(move |_, event| {
                let (gathered, taps, last_tap, users) = (gathered.clone(), t2.clone(), l2.clone(), u2.clone());
                async move {
                    // An interaction kept anywhere is never dropped: tally it, don't hold it.
                    if let BotEvent::Interaction(ix) = event {
                        users.lock().unwrap().push(ix.user());
                        answer(ix, taps, last_tap).await;
                        return;
                    }
                    gathered.0.lock().unwrap().push((now_ms(), event));
                }
            })
            .await;
    });
    let _ = seen.wait_for(120, |e| matches!(e, BotEvent::Ready { .. }).then_some(())).await;
    list_inbox().await;
    let names = members(&lab);

    if second {
        lab.put("bot-up", "1");
        for m in &names {
            lab.wait(&format!("done-{m}"), 1200).await;
        }
        let mut lat: Vec<u64> = names
            .iter()
            .filter_map(|m| std::fs::read_to_string(lab.dir.join(format!("lat-{m}"))).ok())
            .flat_map(|s| serde_json::from_str::<Vec<u64>>(&s).unwrap_or_default())
            .collect();
        lat.sort_unstable();
        let q = |p: f64| lat.get(((lat.len() as f64 - 1.) * p).round() as usize).copied().unwrap_or(0);
        checks.note(
            "first answer latency, every member",
            format!("p50 {} ms, p95 {} ms, p99 {} ms, max {} ms over {} interactions", q(0.5), q(0.95), q(0.99), q(1.), lat.len()),
        );
        let state: Value = serde_json::from_str(&lab.wait("state.json", 10).await.unwrap_or_default()).unwrap_or_default();
        if let Some(id) = state["community"].as_str() {
            let gone = bot.community(id).dissolve().await;
            checks.check("dissolve", gone.is_ok(), crate::outcome(&gone));
        }
        bot.logout().await;
        return;
    }

    lab.put("npub-bot", bot.npub());
    let mut npubs = Vec::new();
    for m in &names {
        npubs.push(lab.wait(&format!("npub-{m}"), 600).await.expect("a member's npub"));
    }
    let community = async {
        let c = bot.create_community("vector-lab stress", lab.community("stress")).await.map_err(|e| e.to_string())?;
        let lobby = c.primary_channel().ok_or("no channel")?;
        let invite = c.create_invite().await.map_err(|e| e.to_string())?;
        Ok::<_, String>((c, lobby, invite))
    }
    .await;
    checks.check("a Community", community.is_ok(), crate::outcome(&community));
    let Ok((c, lobby, invite)) = community else { return };
    lab.put("state.json", &json!({ "invite": invite, "lobby": lobby.id(), "community": c.id() }).to_string());
    let t = Instant::now();
    loop {
        let joined = c.members().await.iter().filter(|m| npubs.contains(&m.npub().to_string())).count();
        if joined == npubs.len() || t.elapsed().as_secs() > 300 {
            checks.check("every member joined", joined == npubs.len(), format!("{joined} of {} in {:.0} s", npubs.len(), t.elapsed().as_secs_f32()));
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    for (m, npub) in names.iter().zip(&npubs) {
        match bot.dm(npub.as_str()).post("Limits", dm_ui()).await {
            Ok(id) => lab.put(&format!("dm-{m}"), &id),
            Err(e) => checks.check("post the DM", false, e.to_string()),
        }
    }
    let tap = lobby.post("", PostOptions::default().ui(tap_ui(0))).await;
    checks.check("post the tap race", tap.is_ok(), crate::outcome(&tap));
    let storm = lobby.post("storm 0", PostOptions::default().row([Button::secondary("noop", "Storm").into()])).await;
    let (Ok(tap), Ok(storm)) = (tap, storm) else { return };
    lab.put("tap-msg", &tap);
    lab.put("storm-msg", &storm);
    for m in &names {
        lab.wait(&format!("ready-{m}"), 600).await;
    }

    lab.put("go-tap", "1");
    for m in &names {
        lab.wait(&format!("tapped-{m}"), 120).await;
    }
    tokio::time::sleep(Duration::from_secs(3)).await;
    let n = taps.load(Ordering::SeqCst);
    checks.check("every tap reached the bot once", n as usize == names.len(), format!("{n} of {}", names.len()));
    lab.put("taps-final", &n.to_string());

    let t = Instant::now();
    let ui = Components::new().row([Button::secondary("noop", "Storm").into()]);
    let mut failed = 0;
    for k in 1..=STORM {
        if lobby.update(&storm, &format!("storm {k}"), Some(&ui)).await.is_err() {
            failed += 1;
        }
    }
    checks.check(
        "an update storm sends",
        failed == 0,
        format!("{STORM} updates in {} ms ({:.0} per second), {failed} failed", t.elapsed().as_millis(), STORM as f64 / t.elapsed().as_secs_f64()),
    );
    lab.put("storm-done", "1");

    for m in &names {
        lab.wait(&format!("phase1-{m}"), 900).await;
    }
    let users = users.lock().unwrap().clone();
    checks.check("every interaction is a member's", !users.is_empty() && users.iter().all(|u| npubs.contains(u)), format!("{} interactions", users.len()));
    bot.logout().await;
    lab.put("bot-down", "1");
}

/// Every answer up to the final one, the first's latency and the whole wait (ms).
async fn ask(bot: nostr::PublicKey, route: Route<'_>, ix: interaction::Interaction) -> (Vec<Answered>, u64, u64) {
    let t = Instant::now();
    let mut first = 0;
    let mut out = Vec::new();
    match ix_client::send(ix, bot, route).await {
        Ok(mut rx) => {
            while let Some(a) = rx.recv().await {
                if out.is_empty() {
                    first = t.elapsed().as_millis() as u64;
                }
                let fin = a.is_final();
                out.push(a);
                if fin {
                    break;
                }
            }
        }
        Err(e) => println!("send failed: {e}"),
    }
    (out, first, t.elapsed().as_millis() as u64)
}

/// How many of `n` sent together came back rate limited.
async fn burst(bot: nostr::PublicKey, route: Route<'_>, n: usize, make: impl Fn() -> interaction::Interaction) -> (usize, usize) {
    use interaction::{FailReason, Response as R};
    let mut waits = Vec::new();
    for _ in 0..n {
        if let Ok(rx) = ix_client::send(make(), bot, route).await {
            waits.push(rx);
        }
    }
    let (mut limited, mut answered) = (0, 0);
    for mut rx in waits {
        while let Some(a) = rx.recv().await {
            match &a {
                Answered::Answer(x) if matches!(x.response, R::Fail { reason: FailReason::RateLimited, .. }) => limited += 1,
                Answered::Answer(x) if a.is_final() && !matches!(x.response, R::Fail { .. }) => answered += 1,
                _ => {}
            }
            if a.is_final() {
                break;
            }
        }
    }
    (limited, answered)
}

async fn member(me: &str, lab: Lab) {
    use interaction::{FailReason, InteractionKind as K, Response as R};
    let mut checks = Checks::new(&lab, me);
    let (client, _seen) = bot(&lab, me).await;
    list_inbox().await;
    lab.put(&format!("npub-{me}"), client.npub());
    let bot_npub = lab.wait("npub-bot", 600).await.expect("the bot's npub");
    let bot_pk = { use vector_sdk::nostr::FromBech32; nostr::PublicKey::from_bech32(&bot_npub).expect("an npub") };
    let state: Value = serde_json::from_str(&lab.wait("state.json", 900).await.expect("the Community")).unwrap();
    let joined = client.join(state["invite"].as_str().unwrap()).await;
    checks.check("join by link", joined.is_ok(), crate::outcome(&joined));
    let lobby = state["lobby"].as_str().unwrap().to_string();
    let tap_msg = lab.wait("tap-msg", 600).await.unwrap_or_default();
    let storm_msg = lab.wait("storm-msg", 60).await.unwrap_or_default();
    let dm_msg = lab.wait(&format!("dm-{me}"), 60).await.unwrap_or_default();
    let held_tap = held(&tap_msg, 180, |m| m.components.is_some()).await;
    let held_dm = held(&dm_msg, 180, |m| m.components.is_some()).await;
    checks.check("the cards arrive", held_tap.is_some() && held_dm.is_some(), format!("tap {} dm {}", held_tap.is_some(), held_dm.is_some()));
    let community = vector_core::db::community::community_id_for_channel(&lobby)
        .ok()
        .flatten()
        .and_then(|cid| vector_core::db::community::load_community_v2(&vector_core::community::CommunityId(id32(&cid))).ok().flatten());
    let Some(c) = community else {
        checks.check("the Community is held", false, "not found");
        return;
    };
    let ch_route = Route::Community(&c);
    let in_ch = |custom_id: &str, msg: &str| {
        let mut ix = interaction::Interaction::new(K::Component, custom_id);
        ix.component_type = 2;
        ix.message_id = Some(id32(msg));
        (ix.community, ix.channel) = (Some(c.id().0), Some(id32(&lobby)));
        ix
    };
    let in_dm = |kind: K, custom_id: &str| {
        let mut ix = interaction::Interaction::new(kind, custom_id);
        ix.message_id = Some(id32(&dm_msg));
        ix.component_type = if kind == K::Component { 2 } else { 0 };
        ix
    };
    let mut lat = Vec::new();
    lab.put(&format!("ready-{me}"), "1");

    // Everyone taps the same button at once.
    lab.wait("go-tap", 900).await;
    let (a, first, _) = ask(bot_pk, ch_route, in_ch("tap", &tap_msg)).await;
    lat.push(first);
    checks.check("a tap in the race is acknowledged", matches!(last(&a), Some(R::Ack { .. })), format!("{} in {first} ms", describe(&a)));
    lab.put(&format!("tapped-{me}"), "1");
    let n = lab.wait("taps-final", 300).await.unwrap_or_default();
    let t = Instant::now();
    let settled = held(&tap_msg, 60, |m| m.content == format!("{n} taps")).await;
    let shown = vector_core::state::STATE.lock().await.find_message(&tap_msg).map(|(_, m)| m.content.clone());
    checks.check("the race settles on the final count", settled.is_some_and(|m| !m.edited), format!("shows {shown:?}, final {n}, after {} ms", t.elapsed().as_millis()));

    lab.wait("storm-done", 300).await;
    let t = Instant::now();
    let calm = held(&storm_msg, 60, |m| m.content == format!("storm {STORM}")).await;
    let shown = vector_core::state::STATE.lock().await.find_message(&storm_msg).map(|(_, m)| m.content.clone());
    checks.check("an update storm ends on its newest", calm.is_some(), format!("shows {shown:?} {} ms after the last", t.elapsed().as_millis()));

    // The biggest answer a message can be.
    let (a, first, _) = ask(bot_pk, Route::Dm, in_dm(K::Component, "big")).await;
    lat.push(first);
    let big = match last(&a) {
        Some(R::Ephemeral { components: Some(w), .. }) => Some(w.bytes().len()),
        _ => None,
    };
    let json = serde_json::to_string(&biggest().to_discord_json()).unwrap_or_default().len();
    checks.check("the biggest answer arrives whole", big.is_some(), format!("{big:?} bytes on the wire vs {json} of Discord JSON, {first} ms"));

    // Slow handlers: deferred for the bot at 2 s, and a deferral held for 20 s.
    let (a, first, all) = ask(bot_pk, Route::Dm, in_dm(K::Component, "auto")).await;
    checks.check(
        "a slow handler is deferred for it, then answers",
        matches!(a.first(), Some(Answered::Answer(x)) if matches!(x.response, R::Defer { .. })) && matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "auto"),
        format!("{} (deferred at {first} ms, answered at {all} ms)", describe(&a)),
    );
    let (a, _, all) = ask(bot_pk, Route::Dm, in_dm(K::Component, "long")).await;
    checks.check(
        "a long deferral still lands",
        matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "long"),
        format!("{} after {all} ms", describe(&a)),
    );
    let (a, first, _) = ask(bot_pk, Route::Dm, in_dm(K::Component, "drop")).await;
    checks.check(
        "a dropped interaction fails at once",
        matches!(last(&a), Some(R::Fail { reason: FailReason::Error, .. })) && first < 3_000,
        format!("{} in {first} ms", describe(&a)),
    );

    // The biggest form, filled to the brim.
    let (a, first, _) = ask(bot_pk, Route::Dm, in_dm(K::Component, "form")).await;
    lat.push(first);
    checks.check("the biggest form opens", matches!(last(&a), Some(R::Modal(m)) if &*m.custom_id == "bigform"), describe(&a));
    let mut submit = in_dm(K::ModalSubmit, "bigform");
    submit.fields = (0..5).map(|i| interaction::Field { custom_id: format!("a{i}").into(), value: interaction::FieldValue::Text("w".repeat(4000).into()) }).collect();
    let size = submit.encode().len();
    let (a, first, _) = ask(bot_pk, Route::Dm, submit).await;
    lat.push(first);
    checks.check(
        "its 20,000 characters arrive",
        matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "20000 characters"),
        format!("{} ({size} bytes before the wrap), {first} ms", describe(&a)),
    );

    // Limits: five interactions per five seconds, twenty suggestions.
    tokio::time::sleep(Duration::from_secs(6)).await;
    let (limited, answered) = burst(bot_pk, Route::Dm, 10, || {
        let mut ix = in_dm(K::Component, "pick");
        ix.component_type = 3;
        ix.values = vec!["a".into()];
        ix
    })
    .await;
    checks.check("ten clicks at once: five answered, five limited", limited == 5 && answered == 5, format!("{answered} answered, {limited} limited"));
    let (limited, answered) = burst(bot_pk, Route::Dm, 25, || {
        let mut ix = interaction::Interaction::new(K::Autocomplete, "count");
        ix.focused = Some(0);
        ix.fields = vec![interaction::Field { custom_id: "q".into(), value: interaction::FieldValue::Text("x".into()) }];
        ix
    })
    .await;
    checks.check("25 suggestion asks at once: twenty answered", limited == 5 && answered == 20, format!("{answered} answered, {limited} limited"));
    tokio::time::sleep(Duration::from_secs(6)).await;
    let mut cmd = interaction::Interaction::new(K::Command, "count");
    cmd.fields = vec![interaction::Field { custom_id: "q".into(), value: interaction::FieldValue::Text(me.into()) }];
    let (a, first, _) = ask(bot_pk, Route::Dm, cmd).await;
    lat.push(first);
    checks.check("a private command answers", matches!(last(&a), Some(R::Ephemeral { content, .. }) if content.ends_with(me)), describe(&a));
    lab.put(&format!("phase1-{me}"), "1");

    // The bot goes away, then comes back on the same key and history.
    lab.wait("bot-down", 900).await;
    let (a, _, all) = ask(bot_pk, Route::Dm, in_dm(K::Component, "after")).await;
    checks.check("a click while the bot is offline times out", matches!(a.as_slice(), [Answered::TimedOut]), format!("{} after {all} ms", describe(&a)));
    lab.wait("bot-up", 900).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    let (a, first, _) = ask(bot_pk, Route::Dm, in_dm(K::Component, "after")).await;
    lat.push(first);
    checks.check("an old button answers after a restart", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "still here"), format!("{} in {first} ms", describe(&a)));

    lab.put(&format!("lat-{me}"), &serde_json::to_string(&lat).unwrap());
    if let Ok(c) = joined {
        let _ = c.leave().await;
    }
    lab.put(&format!("done-{me}"), "1");
    client.logout().await;
}

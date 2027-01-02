//! Bot components end to end. `bot` posts an embed with buttons and a select to `member` in a DM
//! and in a Channel; `member` clicks, chooses and fills a form through private interactions, and
//! checks every answer: in-place updates (no edit mark), ephemeral answers and clicks on them,
//! modals, deferral, refusals for a missing component, bad values and a replay, and the rate limit.

use crate::{bot, now_ms, Checks, Lab, Seen};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use vector_sdk::ui::*;
use vector_sdk::vector_core::{self, components::client::{self as ix_client, Answered, Route}, components::interaction};
use vector_sdk::*;

pub async fn run(role: &str, lab: Lab) {
    match role {
        "bot" => host(lab).await,
        _ => member(lab).await,
    }
}

pub(crate) async fn list_inbox() {
    if let Some(client) = vector_core::nostr_client() {
        let _ = vector_core::inbox_relays::publish_inbox_relays(&client).await;
    }
}

const ACTIVITY: &str = "https://vectorapp.io/lab/activity.xdc";

fn release() -> PostOptions {
    PostOptions::default()
        .embed(Embed::new().title("Deploy?").description("main @ 3f2a, 14 commits").color(0x5865F2).field("Env", "prod", true).field("Owner", "lab", true))
        .row([
            Button::success("yes", "Ship it").into(),
            Button::danger("no", "Cancel").into(),
            Button::secondary("form", "Feedback").into(),
            Button::secondary("slow", "Slow").into(),
            Button::link("https://vectorapp.io", "Docs").into(),
        ])
        .row([StringSelect::new("pick").placeholder("Region").option("Europe", "eu").option("America", "us").into()])
        .row([Button::primary("survey:open", "Survey").into()])
}

/// The components that need a Components V2 layout: a menu and a collapsible.
fn newer() -> PostOptions {
    PostOptions::default().ui(
        Components::new()
            .push(Component::section([Component::text("Team settings")], Component::overflow([MenuGroup::new([
                MenuItem::new("team:theme", "Colours"),
                MenuItem::danger("team:wipe", "Wipe"),
            ])
            .label("Actions")])))
            .push(Component::collapsible([CollapsibleItem::new("More", [Component::row([Button::secondary("team:more", "Details").into()])])])),
    )
}

async fn answer(ix: Interaction) {
    let r = match ix.custom_id() {
        "yes" => {
            let done = Components::new().embed(Embed::new().title("Deployed").color(0x3BA55C)).row([Button::success("yes", "Shipped").disabled(true).into()]);
            ix.update("Shipped", Some(done)).await
        }
        "no" => ix.ephemeral("Cancelled. Undo?", Some(Components::new().row([Button::primary("undo", "Undo").into()]))).await,
        "undo" => ix.update("Undone", None).await,
        "form" => {
            let form = Modal::new("fb", "Feedback")
                .input("Your name", TextInput::short("name").length(1, 40))
                .input("Notes", TextInput::paragraph("notes").optional());
            ix.modal(form).await
        }
        "fb" => ix.reply(&format!("Thanks, {}", ix.text("name").unwrap_or("?")), PostOptions::default()).await.map(|_| ()),
        "pick" => ix.ephemeral(&format!("Region {}", ix.values().join(",")), None).await,
        "team:theme" => {
            let form = Modal::new("team", "Team")
                .input("Accent", Component::color_picker("accent", Some(0x5865F2), true))
                .input("Banner", Component::color_picker("banner", None, false));
            ix.modal(form).await
        }
        "team" => ix.ephemeral(&format!("Accent {:06X}, banner {:?}", ix.color("accent").unwrap_or(0), ix.color("banner")), None).await,
        "team:wipe" | "team:more" => ix.ephemeral(ix.custom_id(), None).await,
        "upload" => {
            let got: Vec<String> = ix.files("doc").iter().map(|f| format!("{} {}", f.name, f.size)).collect();
            ix.ephemeral(&format!("Got {}", got.join(", ")), None).await
        }
        "survey" => ix.ephemeral(&format!("Survey from {}, on the message: {}", ix.text("name").unwrap_or("?"), ix.message().is_some()), None).await,
        "slow" => {
            tokio::time::sleep(Duration::from_secs(3)).await;
            ix.ephemeral("Slow done", None).await
        }
        "vote" => ix.update("1 vote", Some(Components::new().row([Button::primary("vote", "Voted").disabled(true).into()]))).await,
        _ => Ok(()),
    };
    if let Err(e) = r {
        println!("answer {} failed: {e}", ix.custom_id());
    }
}

async fn host(lab: Lab) {
    let mut checks = Checks::new(&lab, "bot");
    let bot = VectorBot::builder().data_dir(lab.dir.join("bot")).public().build().await.expect("start the bot");
    let seen = Seen::default();
    let gathered = seen.clone();
    bot.static_modal("survey:open", Modal::new("survey", "Survey").input("Name", TextInput::short("name")));
    bot.static_modal("upload:open", Modal::new("upload", "Upload").input("Notes", Component::file_upload("doc", 1, 2, &[".txt"])));
    bot.message_command("Count words", |ix| async move {
        let words = ix.message().map_or(0, |m| m.content.split_whitespace().count());
        let _ = ix.ephemeral(&format!("{words} words"), None).await;
    });
    bot.user_command("Wave", |ix| async move {
        let _ = ix.ephemeral(&format!("Waved at {}", ix.target_user().unwrap_or_default()), None).await;
    });
    bot.command("fruit", "Pick a fruit")
        .string("name", "Which one", true)
        .autocomplete("name", |ctx| async move {
            ["apple", "banana", "blueberry", "cherry"].iter().filter(|f| f.starts_with(&ctx.typed)).map(|f| (f.to_uppercase(), f.to_string())).collect()
        })
        .run(|ctx| async move {
            let _ = ctx.reply(format!("You picked {}", ctx.str("name").unwrap_or("?"))).await;
        });
    bot.activity(ACTIVITY);
    bot.command("play", "Open the activity").ephemeral().run(|ctx| async move {
        if let Some(ix) = ctx.interaction() {
            let _ = ix.launch_activity().await;
        }
    });
    bot.command("secret", "Answer privately").int("n", "A number", true).ephemeral().run(|ctx| async move {
        let n = ctx.int("n").unwrap_or_default();
        let _ = ctx.reply(format!("Secret {n}, private: {}", ctx.is_private())).await;
    });
    bot.command_group("team", "Teams", 0);
    bot.command("team roles add", "Give a role").string("role", "Which", true).ephemeral().run(|ctx| async move {
        let _ = ctx.reply(format!("Added {}", ctx.str("role").unwrap_or("?"))).await;
    });
    bot.command("report", "File a report").attachment("log", "The log", true).file_types("log", &[".txt"]).run(|ctx| async move {
        let got = ctx.attachment("log").map_or_else(|| "nothing".into(), |f| format!("{} {}", f.name, f.size));
        let _ = ctx.reply(got).await;
    });
    bot.command("digest", "Three answers").ephemeral().run(|ctx| async move {
        let _ = ctx.reply("one").await;
        tokio::time::sleep(Duration::from_secs(2)).await;
        let _ = ctx.reply("two").await;
        if let Some(ix) = ctx.interaction() {
            let _ = ix.follow_up("three", None).await;
        }
    });
    bot.command("purge", "Clear the Channel")
        .default_member_permissions(vector_core::community::roles::Permissions::BAN)
        .ephemeral()
        .run(|ctx| async move {
            let _ = ctx.reply("purged").await;
        });
    let listener = bot.clone();
    tokio::spawn(async move {
        let _ = listener
            .run(move |_, event| {
                let gathered = gathered.clone();
                async move {
                    if let BotEvent::Interaction(ix) = &event {
                        answer(ix.clone()).await;
                    }
                    gathered.0.lock().unwrap().push((now_ms(), event));
                }
            })
            .await;
    });
    let _ = seen.wait_for(120, |e| matches!(e, BotEvent::Ready { .. }).then_some(())).await;
    list_inbox().await;
    lab.put("npub-bot", bot.npub());
    let member = lab.wait("npub-member", 300).await.expect("member's npub");

    let sent = bot.dm(member.as_str()).post("Release 0.6", release()).await;
    checks.check("post components in a DM", sent.is_ok(), crate::outcome(&sent));
    let extra = bot.dm(member.as_str()).post("", newer()).await;
    checks.check("post a menu and a collapsible in a DM", extra.is_ok(), crate::outcome(&extra));
    if let Ok(id) = &extra {
        lab.put("dm-newer", id);
    }
    if let Ok(id) = &sent {
        lab.put("dm-msg", id);
    }

    let community = async {
        let c = bot.create_community("vector-lab components", lab.community("components")).await.map_err(|e| e.to_string())?;
        let lobby = c.primary_channel().ok_or("no channel")?;
        let invite = c.create_invite().await.map_err(|e| e.to_string())?;
        Ok::<_, String>((c, lobby, invite))
    }
    .await;
    checks.check("a Community", community.is_ok(), crate::outcome(&community));
    let Ok((c, lobby, invite)) = community else { return };
    lab.put("state.json", &json!({ "invite": invite, "lobby": lobby.id() }).to_string());
    let _ = lab.wait("joined-member", 300).await;
    let t = Instant::now();
    while !c.members().await.iter().any(|m| m.npub() == member) && t.elapsed().as_secs() < 120 {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    let posted = lobby
        .post("Vote on the release", PostOptions::default().row([Button::primary("vote", "Vote").into(), Button::secondary("survey:open", "Survey").into()]))
        .await;
    checks.check("post components in a Channel", posted.is_ok(), crate::outcome(&posted));
    if let Ok(id) = &posted {
        lab.put("ch-msg", id);
    }

    lab.wait("done-member", 600).await;
    let users: Vec<String> = seen.all().into_iter().filter_map(|(_, e)| match e {
        BotEvent::Interaction(ix) => Some(ix.user()),
        _ => None,
    }).collect();
    checks.check("every interaction is the member's", !users.is_empty() && users.iter().all(|u| *u == member), format!("{} interactions", users.len()));
    let gone = c.dissolve().await;
    checks.check("dissolve", gone.is_ok(), crate::outcome(&gone));
    bot.logout().await;
}

/// The message `id` once it is held here, waiting up to `secs`.
pub(crate) async fn held(id: &str, secs: u64, ok: impl Fn(&Message) -> bool) -> Option<Message> {
    let t = Instant::now();
    loop {
        let m = vector_core::state::STATE.lock().await.find_message(id).map(|(_, m)| m);
        if let Some(m) = m.filter(|m| ok(m)) {
            return Some(m);
        }
        if t.elapsed().as_secs() > secs {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

pub(crate) fn id32(hex: &str) -> [u8; 32] {
    vector_core::simd::hex::hex_to_bytes_32(hex)
}

pub(crate) struct Clicks<'a> {
    pub bot: nostr::PublicKey,
    pub route: Route<'a>,
    pub community: Option<([u8; 32], [u8; 32])>,
}

impl Clicks<'_> {
    pub fn on(&self, kind: interaction::InteractionKind, custom_id: &str, message: Option<&str>) -> interaction::Interaction {
        let mut ix = interaction::Interaction::new(kind, custom_id);
        ix.message_id = message.map(id32);
        if let Some((c, ch)) = self.community {
            (ix.community, ix.channel) = (Some(c), Some(ch));
        }
        ix
    }

    /// Every answer up to the final one, and how long the first took (ms).
    pub async fn send(&self, ix: interaction::Interaction) -> (Vec<Answered>, u64) {
        let t = Instant::now();
        let mut first = 0;
        let mut out = Vec::new();
        match ix_client::send(ix, self.bot, self.route).await {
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
        tokio::time::sleep(Duration::from_millis(1_200)).await;
        (out, first)
    }
}

pub(crate) fn last(a: &[Answered]) -> Option<&interaction::Response> {
    match a.last() {
        Some(Answered::Answer(x)) => Some(&x.response),
        _ => None,
    }
}

pub(crate) fn describe(a: &[Answered]) -> String {
    a.iter()
        .map(|x| match x {
            Answered::Answer(x) => format!("{:?}", x.response),
            Answered::TimedOut => "timed out".into(),
        })
        .collect::<Vec<_>>()
        .join(" then ")
}

async fn member(lab: Lab) {
    use interaction::{FailReason, InteractionKind as K, Response as R};
    let mut checks = Checks::new(&lab, "member");
    let (bot, seen) = bot(&lab, "member").await;
    list_inbox().await;
    lab.put("npub-member", bot.npub());
    let bot_npub = lab.wait("npub-bot", 300).await.expect("the bot's npub");
    let bot_pk = { use vector_sdk::nostr::FromBech32; nostr::PublicKey::from_bech32(&bot_npub).expect("an npub") };
    let msg = lab.wait("dm-msg", 300).await.expect("the bot's DM");

    let got = held(&msg, 120, |m| m.components.is_some()).await;
    let tree = got.as_ref().and_then(|m| m.components.as_ref()).map(|w| w.tree());
    checks.check(
        "the DM carries the embed, six buttons and a select",
        tree.as_ref().is_some_and(|t| t.embeds.first().and_then(|e| e.title.as_deref()) == Some("Deploy?") && t.interactive().len() == 6),
        format!("{:?}", tree.as_ref().map(|t| t.interactive().len())),
    );
    if let Some(w) = got.as_ref().and_then(|m| m.components.as_ref()) {
        let json = serde_json::to_string(&w.tree().to_discord_json()).unwrap_or_default();
        checks.note("wire size", format!("{} bytes as the tag vs {} bytes of Discord JSON", w.tag_value().len(), json.len()));
    }

    let dm = Clicks { bot: bot_pk, route: Route::Dm, community: None };
    let mut lat = Vec::new();

    // A select's choice, then the same interaction again: a replay gets nothing.
    let mut pick = dm.on(K::Component, "pick", Some(&msg));
    pick.component_type = 3;
    pick.values = vec!["eu".into()];
    let (a, ms) = dm.send(pick.clone()).await;
    lat.push(ms);
    checks.check("choose in a select: an ephemeral answer", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "Region eu"), describe(&a));
    let (a, _) = dm.send(pick).await;
    checks.check("a replayed interaction is dropped", matches!(a.as_slice(), [Answered::TimedOut]), describe(&a));

    let mut bad = dm.on(K::Component, "pick", Some(&msg));
    bad.component_type = 3;
    bad.values = vec!["mars".into()];
    let (a, _) = dm.send(bad).await;
    checks.check("a value the select doesn't offer is refused", matches!(last(&a), Some(R::Fail { reason: FailReason::Invalid, .. })), describe(&a));

    let mut ghost = dm.on(K::Component, "nope", Some(&msg));
    ghost.component_type = 2;
    let (a, _) = dm.send(ghost).await;
    checks.check("a component the message lacks is refused", matches!(last(&a), Some(R::Fail { reason: FailReason::Gone, .. })), describe(&a));

    // An ephemeral answer with a button, and a click on that button.
    let mut no = dm.on(K::Component, "no", Some(&msg));
    no.component_type = 2;
    let (a, ms) = dm.send(no).await;
    lat.push(ms);
    let eph = match a.last() {
        Some(Answered::Answer(x)) if matches!(&x.response, R::Ephemeral { components: Some(_), .. }) => Some(x.id),
        _ => None,
    };
    checks.check("an ephemeral answer with a button", eph.is_some(), describe(&a));
    if let Some(id) = eph {
        let mut undo = dm.on(K::Component, "undo", Some(&id.to_hex()));
        undo.component_type = 2;
        undo.ephemeral_source = true;
        let (a, ms) = dm.send(undo).await;
        lat.push(ms);
        checks.check("a click on it replaces it", matches!(last(&a), Some(R::Ephemeral { content, replace: true, .. }) if &**content == "Undone"), describe(&a));
    }

    // A menu item, a button inside a collapsible, and a form with colours.
    let newer_msg = lab.wait("dm-newer", 300).await.expect("the bot's second DM");
    let got = held(&newer_msg, 120, |m| m.components.is_some()).await;
    checks.check("the menu and collapsible arrive", got.is_some_and(|m| m.components.is_some_and(|w| w.tree().interactive().len() == 3)), "three controls");
    let mut wipe = dm.on(K::Component, "team:wipe", Some(&newer_msg));
    wipe.component_type = 26;
    let (a, ms) = dm.send(wipe).await;
    lat.push(ms);
    checks.check("a menu item answers", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "team:wipe"), describe(&a));
    let mut more = dm.on(K::Component, "team:more", Some(&newer_msg));
    more.component_type = 2;
    let (a, _) = dm.send(more).await;
    checks.check("a button inside a collapsible answers", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "team:more"), describe(&a));
    tokio::time::sleep(Duration::from_secs(5)).await;
    let mut theme = dm.on(K::Component, "team:theme", Some(&newer_msg));
    theme.component_type = 26;
    let (a, _) = dm.send(theme).await;
    checks.check("a menu item opens a form with colour pickers", matches!(last(&a), Some(R::Modal(m)) if &*m.custom_id == "team"), describe(&a));
    let mut colours = dm.on(K::ModalSubmit, "team", None);
    colours.fields = vec![interaction::Field { custom_id: "accent".into(), value: interaction::FieldValue::Color(0x57F287) }];
    let (a, _) = dm.send(colours).await;
    checks.check("the colour reaches the bot", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "Accent 57F287, banner None"), describe(&a));
    tokio::time::sleep(Duration::from_secs(5)).await;

    // A form, then its answers.
    let mut form = dm.on(K::Component, "form", Some(&msg));
    form.component_type = 2;
    let (a, ms) = dm.send(form).await;
    lat.push(ms);
    checks.check("a button opens a modal", matches!(last(&a), Some(R::Modal(m)) if &*m.custom_id == "fb"), describe(&a));
    let mut submit = dm.on(K::ModalSubmit, "fb", None);
    submit.fields = vec![interaction::Field { custom_id: "name".into(), value: interaction::FieldValue::Text("Lab".into()) }];
    let (a, ms) = dm.send(submit).await;
    lat.push(ms);
    checks.check("submitting it is acknowledged", matches!(last(&a), Some(R::Ack { .. })), describe(&a));
    let thanks = seen.wait_for(60, |e| matches!(e, BotEvent::Message(m) if m.message.content == "Thanks, Lab").then_some(())).await.is_some();
    checks.check("the bot's public reply arrives", thanks, "Thanks, Lab");

    let mut slow = dm.on(K::Component, "slow", Some(&msg));
    slow.component_type = 2;
    let (a, _) = dm.send(slow).await;
    checks.check(
        "a slow answer is deferred first",
        matches!(a.as_slice(), [Answered::Answer(d), Answered::Answer(f)] if matches!(d.response, R::Defer { .. }) && matches!(&f.response, R::Ephemeral { content, .. } if &**content == "Slow done")),
        describe(&a),
    );

    // The update: in place, no edit mark, the new tree.
    let mut yes = dm.on(K::Component, "yes", Some(&msg));
    yes.component_type = 2;
    let (a, ms) = dm.send(yes.clone()).await;
    lat.push(ms);
    checks.check("a click is acknowledged", matches!(last(&a), Some(R::Ack { .. })), describe(&a));
    let updated = held(&msg, 60, |m| m.content == "Shipped").await;
    checks.check(
        "the message updates in place, unmarked",
        updated.as_ref().is_some_and(|m| !m.edited && m.components.as_ref().map(|w| w.tree()).is_some_and(|t| t.embeds[0].title.as_deref() == Some("Deployed"))),
        format!("{:?}", updated.as_ref().map(|m| (m.edited, m.updated_at))),
    );
    yes.request_id[0] ^= 1;
    let (a, _) = dm.send(yes).await;
    checks.check("a disabled button is refused", matches!(last(&a), Some(R::Fail { reason: FailReason::Gone, .. })), describe(&a));

    // Six at once: the sixth is over the limit.
    let burst = futures_like(&dm, &msg).await;
    checks.check("over five in five seconds is rate limited", burst >= 1, format!("{burst} refused"));
    tokio::time::sleep(Duration::from_secs(6)).await;

    // A private command: only the member sees it run and the answer.
    let command = |n: &str| {
        let mut ix = dm.on(K::Command, "secret", None);
        ix.fields = vec![interaction::Field { custom_id: "n".into(), value: interaction::FieldValue::Text(n.into()) }];
        ix
    };
    let (a, ms) = dm.send(command("7")).await;
    lat.push(ms);
    checks.check("a private command answers privately", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "Secret 7, private: true"), describe(&a));
    let (a, _) = dm.send(command("seven")).await;
    checks.check(
        "a private command's bad argument is refused with its usage",
        matches!(last(&a), Some(R::Fail { text: Some(t), .. }) if t.contains("usage: /secret")),
        describe(&a),
    );

    // Suggestions as the member types an argument.
    let mut typing = dm.on(K::Autocomplete, "fruit", None);
    typing.focused = Some(0);
    typing.fields = vec![interaction::Field { custom_id: "name".into(), value: interaction::FieldValue::Text("b".into()) }];
    let (a, ms) = dm.send(typing).await;
    checks.check(
        "an argument's suggestions arrive as the member types",
        matches!(last(&a), Some(R::Autocomplete(c)) if c.len() == 2 && &*c[0].value == "banana" && &*c[0].name == "BANANA"),
        format!("{} in {ms} ms", describe(&a)),
    );

    // Menu commands: on a message, and on a member.
    let mut count = dm.on(K::Command, "Count words", Some(&msg));
    count.component_type = 3;
    let (a, _) = dm.send(count).await;
    checks.check("a message's menu command gets the message", matches!(last(&a), Some(R::Ephemeral { content, .. }) if content.ends_with(" words") && &**content != "0 words"), describe(&a));
    let mut wave = dm.on(K::Command, "Wave", None);
    wave.component_type = 2;
    wave.values = vec![nostr::PublicKey::parse(&bot.npub()).map(|p| p.to_hex()).unwrap_or_default().into()];
    let (a, _) = dm.send(wave).await;
    checks.check("a member's menu command gets the member", matches!(last(&a), Some(R::Ephemeral { content, .. }) if content.ends_with(bot.npub())), describe(&a));
    tokio::time::sleep(Duration::from_secs(5)).await;

    // A form in the manifest: a client holding it opens the form at once; one without it gets it
    // from the bot.
    let manifest = vector_core::bot_interface::fetch_manifest(&bot_pk, &[]).await;
    checks.check(
        "the manifest carries the form",
        manifest.as_ref().and_then(|m| m.modal_on("survey:open")).is_some_and(|f| &*f.custom_id == "survey"),
        format!("{:?}", manifest.as_ref().map(|m| m.modals.len())),
    );
    checks.check("the manifest names the activity", manifest.as_ref().and_then(|m| m.activity.as_deref()) == Some(ACTIVITY), format!("{:?}", manifest.as_ref().map(|m| &m.activity)));
    let (a, _) = dm.send(dm.on(K::Command, "play", None)).await;
    checks.check("a command launches the activity", matches!(last(&a), Some(R::Launch)), describe(&a));
    // A form's files: the bot gets their names, sizes and keys; one of a type it doesn't take is refused.
    let blob = format!("https://blossom.example/{}", "ab".repeat(32));
    let file = |name: &str| {
        let fresh = || vector_sdk::nostr::Keys::generate().public_key().to_bytes();
        let nonce: [u8; 16] = fresh()[..16].try_into().expect("16 of 32 bytes");
        interaction::FileRef { url: blob.as_str().into(), key: fresh(), nonce, size: 5, name: name.into(), mime: "text/plain".into() }
    };
    let upload = |files: Vec<interaction::FileRef>| {
        let mut ix = dm.on(K::ModalSubmit, "upload", None);
        ix.fields = vec![interaction::Field { custom_id: "doc".into(), value: interaction::FieldValue::Files(files) }];
        ix
    };
    let (a, _) = dm.send(upload(vec![file("notes.txt")])).await;
    checks.check("a form's files reach the bot", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "Got notes.txt 5"), describe(&a));
    let (a, _) = dm.send(upload(vec![file("notes.exe")])).await;
    checks.check("a file of a type the form doesn't take is refused", matches!(last(&a), Some(R::Fail { reason: FailReason::Invalid, .. })), describe(&a));
    // Subcommands, an attachment option, and follow-ups.
    checks.check(
        "the manifest nests subcommands and marks attachments",
        manifest.as_ref().is_some_and(|m| m.command("team roles add").is_some() && m.command("team").is_none() && m.command("report").is_some_and(|c| c.ephemeral && c.args[0].attachment)),
        format!("{:?}", manifest.as_ref().map(|m| m.commands.len())),
    );
    tokio::time::sleep(Duration::from_secs(5)).await;
    let mut add = dm.on(K::Command, "team roles add", None);
    add.fields = vec![interaction::Field { custom_id: "role".into(), value: interaction::FieldValue::Text("mod".into()) }];
    let (a, _) = dm.send(add).await;
    checks.check("a subcommand in a group runs", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "Added mod"), describe(&a));
    let attach = |name: &str| {
        let mut ix = dm.on(K::Command, "report", None);
        ix.fields = vec![interaction::Field { custom_id: "log".into(), value: interaction::FieldValue::Files(vec![file(name)]) }];
        ix
    };
    let (a, _) = dm.send(attach("crash.txt")).await;
    checks.check("an attachment option reaches the bot", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "crash.txt 5"), describe(&a));
    let (a, _) = dm.send(attach("crash.exe")).await;
    checks.check("an attachment of another type is refused", matches!(last(&a), Some(R::Fail { text: Some(t), .. }) if t.contains("log: required")), describe(&a));
    let followed = match ix_client::send(dm.on(K::Command, "digest", None), bot_pk, Route::Dm).await {
        Ok(mut rx) => {
            let mut got = Vec::new();
            while got.len() < 3 {
                match tokio::time::timeout(Duration::from_secs(20), rx.recv()).await {
                    Ok(Some(Answered::Answer(x))) => {
                        if let R::Ephemeral { content, .. } = x.response {
                            got.push(content.to_string());
                        }
                    }
                    _ => break,
                }
            }
            got
        }
        Err(e) => vec![e],
    };
    checks.check("follow-ups arrive after the answer", followed == ["one", "two", "three"], followed.join(", "));
    tokio::time::sleep(Duration::from_secs(5)).await;

    let mut survey = dm.on(K::ModalSubmit, "survey", Some(&msg));
    survey.fields = vec![interaction::Field { custom_id: "name".into(), value: interaction::FieldValue::Text("Kit".into()) }];
    let (a, _) = dm.send(survey).await;
    checks.check(
        "the form's answers are checked against the manifest",
        matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "Survey from Kit, on the message: true"),
        describe(&a),
    );

    // The same in a Channel.
    let state: Value = serde_json::from_str(&lab.wait("state.json", 300).await.expect("the Community")).unwrap();
    let joined = bot.join(state["invite"].as_str().unwrap()).await;
    checks.check("join by link", joined.is_ok(), crate::outcome(&joined));
    lab.put("joined-member", bot.npub());
    let lobby = state["lobby"].as_str().unwrap().to_string();
    let ch_msg = lab.wait("ch-msg", 300).await.unwrap_or_default();
    let got = held(&ch_msg, 120, |m| m.components.is_some()).await;
    checks.check("the Channel message carries its button", got.is_some(), "held");
    let community = vector_core::db::community::community_id_for_channel(&lobby)
        .ok()
        .flatten()
        .and_then(|cid| vector_core::db::community::load_community_v2(&vector_core::community::CommunityId(id32(&cid))).ok().flatten());
    if let Some(c) = community {
        let ch = Clicks { bot: bot_pk, route: Route::Community(&c), community: Some((c.id().0, id32(&lobby))) };
        let mut open = ch.on(K::Component, "survey:open", Some(&ch_msg));
        open.component_type = 2;
        let (a, _) = ch.send(open).await;
        checks.check("a client without the manifest still gets the form", matches!(last(&a), Some(R::Modal(m)) if &*m.custom_id == "survey"), describe(&a));
        let mut vote = ch.on(K::Component, "vote", Some(&ch_msg));
        vote.component_type = 2;
        let (a, ms) = ch.send(vote).await;
        lat.push(ms);
        checks.check("a Channel click is acknowledged", matches!(last(&a), Some(R::Ack { .. })), describe(&a));
        let updated = held(&ch_msg, 60, |m| m.content == "1 vote").await;
        checks.check("the Channel message updates in place, unmarked", updated.is_some_and(|m| !m.edited), "1 vote");
        let (a, _) = ch.send(ch.on(K::Command, "purge", None)).await;
        checks.check("a command needing a permission refuses a member without it", matches!(last(&a), Some(R::Fail { text: Some(t), .. }) if t.contains("permission")), describe(&a));
        let (a, _) = dm.send(dm.on(K::Command, "purge", None)).await;
        checks.check("a DM asks for no permission", matches!(last(&a), Some(R::Ephemeral { content, .. }) if &**content == "purged"), describe(&a));
    } else {
        checks.check("the Community is held", false, "not found");
    }

    lat.sort_unstable();
    checks.note("first answer latency", format!("median {} ms, max {} ms over {} clicks", lat.get(lat.len() / 2).copied().unwrap_or(0), lat.last().copied().unwrap_or(0), lat.len()));
    lab.put("done-member", "1");
    if let Ok(c) = joined {
        let _ = c.leave().await;
    }
    bot.logout().await;
}

/// Six clicks sent together; how many came back rate limited.
async fn futures_like(dm: &Clicks<'_>, msg: &str) -> usize {
    use interaction::{FailReason, InteractionKind as K, Response as R};
    let mut waits = Vec::new();
    for _ in 0..6 {
        let mut ix = dm.on(K::Component, "pick", Some(msg));
        ix.component_type = 3;
        ix.values = vec!["us".into()];
        if let Ok(rx) = ix_client::send(ix, dm.bot, dm.route).await {
            waits.push(rx);
        }
    }
    let mut limited = 0;
    for mut rx in waits {
        while let Some(a) = rx.recv().await {
            if matches!(&a, Answered::Answer(x) if matches!(x.response, R::Fail { reason: FailReason::RateLimited, .. })) {
                limited += 1;
            }
            if a.is_final() {
                break;
            }
        }
    }
    limited
}

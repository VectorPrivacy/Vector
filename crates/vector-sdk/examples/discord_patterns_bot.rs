//! Four everyday Discord bot patterns, ported: a confirm dialog, a paged list, a role picker
//! and a settings form. `docs/bots-from-discord.md` walks through each beside its discord.py form.
//!
//! - `/settings` opens a form (radio group, checkboxes, a checkbox, a text box) filled with
//!   what you saved last; only you see it.
//! - `/forget` asks before it wipes your settings.
//! - `/list` posts a list with Back and Next buttons that page it in place.
//! - `/roles`, in a Community, lets you pick from its Roles that grant no permissions. The bot
//!   needs Manage Roles and to rank above them.
//!
//! Run with:
//! ```sh
//! VECTOR_NSEC=nsec1... cargo run -p vector_sdk --example discord_patterns_bot
//! ```

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use vector_sdk::ui::{Button, ChoiceOption, Component, Components, Embed, Interaction, Modal, SelectOption, StringSelect, TextInput};
use vector_sdk::{BotEvent, PostOptions, VectorBot};

#[derive(Clone)]
struct Settings {
    theme: String,
    pings: Vec<String>,
    tips: bool,
    nickname: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: "dark".into(), pings: vec!["news".into()], tips: true, nickname: String::new() }
    }
}

type Store = Arc<Mutex<HashMap<String, Settings>>>;

const PAGE: usize = 5;
const FRUIT: [&str; 23] = [
    "Apple", "Apricot", "Banana", "Blackberry", "Blueberry", "Cherry", "Coconut", "Date", "Fig", "Grape", "Guava", "Kiwi",
    "Lemon", "Lime", "Lychee", "Mango", "Melon", "Nectarine", "Orange", "Papaya", "Peach", "Pear", "Plum",
];

/// One page of the list. The page number rides in the buttons' ids, so the bot keeps no state
/// and a page still turns after a restart.
fn page(n: usize) -> Components {
    let last = FRUIT.len().div_ceil(PAGE) - 1;
    let n = n.min(last);
    let lines: Vec<String> = FRUIT.iter().enumerate().skip(n * PAGE).take(PAGE).map(|(i, f)| format!("{}. {f}", i + 1)).collect();
    Components::new()
        .embed(Embed::new().title("Fruit").description(lines.join("\n")).footer(format!("Page {} of {}", n + 1, last + 1), None).color(0x5865F2))
        .row([
            Button::secondary(format!("list:{}", n.saturating_sub(1)), "← Back").disabled(n == 0).into(),
            Button::secondary(format!("list:{}", n + 1), "Next →").disabled(n == last).into(),
        ])
}

fn settings_form(s: &Settings) -> Modal {
    let choice = |label: &str, value: &str, on: bool| ChoiceOption::new(label, value).selected(on);
    Modal::new("settings:form", "Settings")
        .input("Theme", Component::radio("theme", [choice("Dark", "dark", s.theme == "dark"), choice("Light", "light", s.theme == "light")], true))
        .input(
            "Ping me for",
            Component::checkboxes(
                "pings",
                [("News", "news"), ("Polls", "polls"), ("Events", "events")].map(|(label, p)| choice(label, p, s.pings.iter().any(|x| x == p))),
                0,
                3,
            ),
        )
        .input("Show tips", Component::checkbox("tips", s.tips))
        .input("What should I call you?", TextInput::short("nickname").value(s.nickname.clone()).length(0, 32).optional())
}

fn summary(s: &Settings) -> String {
    let name = if s.nickname.is_empty() { "friend" } else { &s.nickname };
    let pings = if s.pings.is_empty() { "nothing".to_string() } else { s.pings.join(", ") };
    format!("Saved, {name}: {} theme, pings for {pings}, tips {}.", s.theme, if s.tips { "on" } else { "off" })
}

async fn answer(bot: &VectorBot, store: &Store, ix: &Interaction) -> vector_sdk::Result<()> {
    let id = ix.custom_id();
    if let Some(n) = id.strip_prefix("list:") {
        return ix.update("", Some(page(n.parse().unwrap_or(0)))).await;
    }
    match id {
        "settings:form" => {
            let s = Settings {
                theme: ix.picked("theme").first().unwrap_or(&"dark").to_string(),
                pings: ix.picked("pings").iter().map(|p| p.to_string()).collect(),
                tips: ix.checked("tips"),
                nickname: ix.text("nickname").unwrap_or_default().trim().to_string(),
            };
            let text = summary(&s);
            store.lock().unwrap().insert(ix.user(), s);
            ix.ephemeral(&text, None).await
        }
        "forget:yes" => {
            store.lock().unwrap().remove(&ix.user());
            ix.update("Forgotten. `/settings` starts you afresh.", None).await
        }
        "forget:no" => ix.update("Kept everything as it was.", None).await,
        "roles:pick" => {
            let Some(community) = ix.community_id().map(|c| bot.community(c)) else { return ix.fail(None).await };
            let member = community.member(ix.user());
            let offered: Vec<String> = pickable(&community).into_iter().map(|r| r.role_id).collect();
            let picked = ix.values();
            for role_id in &offered {
                let role = community.role(role_id.clone());
                let has = member.has_role(&role)?;
                let wants = picked.contains(&role_id.as_str());
                if wants && !has {
                    member.add_role(&role).await?;
                } else if has && !wants {
                    member.remove_role(&role).await?;
                }
            }
            ix.update(&format!("Done: you hold {} of these Roles.", picked.len()), None).await
        }
        _ => ix.fail(Some("That button isn't mine any more.")).await,
    }
}

/// Roles anyone may take: those that grant no permissions.
fn pickable(community: &vector_sdk::Community) -> Vec<vector_sdk::RoleInfo> {
    community.roles().unwrap_or_default().into_iter().filter(|r| r.permissions.0 == 0).take(25).collect()
}

#[tokio::main]
async fn main() -> vector_sdk::Result<()> {
    let nsec = std::env::var("VECTOR_NSEC").expect("set VECTOR_NSEC to your bot's nsec");
    let bot = VectorBot::builder().nsec(nsec).build().await?;
    let _ = bot.update_profile("Patterns Bot", "", "", "Discord's everyday bot patterns, on Vector").await;
    println!("Patterns bot online as {}", bot.npub());
    let store: Store = Arc::default();

    let saved = store.clone();
    bot.command("settings", "Your settings, in a form").ephemeral().run(move |ctx| {
        let saved = saved.clone();
        async move {
            let Some(ix) = ctx.interaction() else { return };
            let current = saved.lock().unwrap().get(&ix.user()).cloned().unwrap_or_default();
            let _ = ix.modal(settings_form(&current)).await;
        }
    });

    bot.command("forget", "Wipe your settings").ephemeral().run(|ctx| async move {
        let ask = Components::new().row([Button::danger("forget:yes", "Wipe them").into(), Button::secondary("forget:no", "Keep them").into()]);
        if let Some(ix) = ctx.interaction() {
            let _ = ix.ephemeral("Wipe your settings? This can't be undone.", Some(ask)).await;
        }
    });

    bot.command("list", "A list you can page through").run(|ctx| async move {
        let _ = ctx.msg.channel().post("", PostOptions::default().ui(page(0))).await;
    });

    let roles_bot = bot.clone();
    bot.command("roles", "Pick your Roles").ephemeral().run(move |ctx| {
        let bot = roles_bot.clone();
        async move {
            let Some(ix) = ctx.interaction() else { return };
            let Some(community) = ix.community_id().map(|c| bot.community(c)) else {
                let _ = ix.ephemeral("Roles live in Communities: run this in one.", None).await;
                return;
            };
            let roles = pickable(&community);
            if roles.is_empty() {
                let _ = ix.ephemeral("This Community has no Roles to pick yet.", None).await;
                return;
            }
            let member = community.member(ix.user());
            let mut menu = StringSelect::new("roles:pick").placeholder("Your Roles").range(0, roles.len() as u8);
            for r in &roles {
                let held = member.has_role(&community.role(r.role_id.clone())).unwrap_or(false);
                menu = menu.push(SelectOption::new(r.name.clone(), r.role_id.clone()).selected(held));
            }
            let _ = ix.ephemeral("Pick the Roles you want:", Some(Components::new().row([menu.into()]))).await;
        }
    });

    bot.run(move |bot, event| {
        let store = store.clone();
        async move {
            if let BotEvent::Interaction(ix) = event {
                if let Err(e) = answer(&bot, &store, &ix).await {
                    eprintln!("answer failed: {e}");
                }
            }
        }
    })
    .await
}

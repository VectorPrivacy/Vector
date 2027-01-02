//! A tour of every component API, for testing a client by hand. Send it `tour` in a DM, or in a
//! Channel it is in, or run `/tour`: it posts a menu of buttons, each exercising one thing. Also
//! `/secret` (private command), `/city` (autocomplete), Apps › Count words on a message and
//! Apps › Wave on a member. With `VECTOR_ACTIVITY` set to an `https` link to an `.xdc`, `/play`
//! launches it.
//!
//! Run with:
//! ```sh
//! VECTOR_NSEC=nsec1... cargo run -p vector_sdk --example components_tour_bot
//! ```

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use vector_sdk::ui::{Button, ChoiceOption, Component, Components, Embed, Emoji, EntitySelect, Interaction, Modal, Spacing, StringSelect, TextInput};
use vector_sdk::{BotEvent, PostOptions, VectorBot};

const IMAGE: &str = "https://placehold.co/600x300/png";

fn menu() -> Components {
    Components::new()
        .embed(Embed::new().title("Component tour").description("Each button tests one thing. Everything answers only you unless it says otherwise.").color(0x5865F2))
        .row([
            Button::primary("tour:v2", "Layout (V2)").into(),
            Button::primary("tour:selects", "Every select").into(),
            Button::primary("tour:formA", "Form: text and choices").into(),
            Button::primary("tour:formB", "Form: checkbox and file").into(),
            Button::primary("tour:counter", "Public counter").into(),
        ])
        .row([
            Button::secondary("tour:progress", "Progress (update storm)").into(),
            Button::secondary("tour:slow", "Slow, 3 s").into(),
            Button::secondary("tour:long", "Deferred, 20 s").into(),
            Button::secondary("tour:eph", "Private + button").into(),
            Button::secondary("tour:big", "Biggest message").into(),
        ])
        .row([
            Button::danger("tour:fail", "Refuse").into(),
            Button::danger("tour:drop", "Never answer").into(),
            Button::success("tour:static", "Instant form").emoji(Emoji::unicode("⚡")).into(),
            Button::link("https://vectorapp.io", "Link").into(),
        ])
}

fn layout() -> Components {
    Components::new()
        .push(Component::container(
            [
                Component::section([Component::text("## Components V2\nText, a section with a thumbnail, a gallery and a separator.")], Component::thumbnail(IMAGE)),
                Component::separator(true, Spacing::Large),
                Component::gallery([IMAGE, IMAGE]),
                Component::text("-# small print under the gallery"),
                Component::row([Button::secondary("tour:v2:again", "Again").into()]),
            ],
            Some(0x57F287),
        ))
}

fn selects() -> Components {
    Components::new()
        .row([StringSelect::new("sel:string").placeholder("A string select (pick 1-3)").range(1, 3).option("One", "1").option("Two", "2").option("Three", "3").into()])
        .row([EntitySelect::users("sel:users").placeholder("Members").range(0, 3).into()])
        .row([EntitySelect::roles("sel:roles").placeholder("Roles").range(0, 3).into()])
        .row([EntitySelect::channels("sel:channels").placeholder("Channels").range(0, 3).into()])
}

fn counter(n: u32) -> Components {
    Components::new().embed(Embed::new().title("Counter").description(format!("{n}"))).row([Button::primary("tour:counter:+", "+1").into(), Button::secondary("tour:counter:0", "Reset").into()])
}

fn progress(step: u32) -> Components {
    let bar = format!("{}{}", "█".repeat(step as usize), "░".repeat(10 - step as usize));
    Components::new().embed(Embed::new().title("Working").description(format!("{bar} {}%", step * 10)).color(0xFEE75C))
}

fn form_a() -> Modal {
    let o = |l: &str, v: &str| ChoiceOption::new(l, v);
    Modal::new("formA", "Text and choices")
        .input("Short", TextInput::short("short").placeholder("one line").length(1, 40))
        .input("Long", TextInput::paragraph("long").optional())
        .input("A select", StringSelect::new("select").option("Red", "red").option("Blue", "blue"))
        .input("A radio group", Component::radio("radio", [o("Yes", "y"), o("No", "n")], true))
        .input("Checkboxes", Component::checkboxes("boxes", [o("A", "a"), o("B", "b"), o("C", "c")], 0, 2))
}

fn form_b() -> Modal {
    Modal::new("formB", "Checkbox and file")
        .input("Subscribe", Component::checkbox("sub", true))
        .input("Any pictures", Component::file_upload("pics", 0, 3, &["image/*"]))
}

async fn answer(bot: &VectorBot, hits: &Arc<AtomicU32>, ix: Interaction) -> vector_sdk::Result<()> {
    match ix.custom_id() {
        "tour:v2" | "tour:v2:again" => ix.ephemeral("", Some(layout())).await,
        "tour:selects" => ix.ephemeral("Pick in each:", Some(selects())).await,
        "tour:formA" => ix.modal(form_a()).await,
        "tour:formB" => ix.modal(form_b()).await,
        "tour:counter" => ix.reply("", PostOptions::default().ui(counter(0))).await.map(|_| ()),
        "tour:counter:+" => {
            let n = hits.fetch_add(1, Ordering::SeqCst) + 1;
            ix.update("", Some(counter(n))).await
        }
        "tour:counter:0" => {
            hits.store(0, Ordering::SeqCst);
            ix.update("", Some(counter(0))).await
        }
        "tour:progress" => {
            let id = ix.reply("", PostOptions::default().ui(progress(0))).await?;
            let channel = ix.channel();
            for step in 1..=10 {
                tokio::time::sleep(Duration::from_millis(400)).await;
                channel.update(&id, "", Some(&progress(step))).await?;
            }
            channel.update(&id, "Done", None).await
        }
        "tour:slow" => {
            tokio::time::sleep(Duration::from_secs(3)).await;
            ix.ephemeral("That took 3 seconds. Vector showed it working after 2.", None).await
        }
        "tour:long" => {
            ix.defer().await?;
            tokio::time::sleep(Duration::from_secs(20)).await;
            ix.ephemeral("That took 20 seconds, deferred.", None).await
        }
        "tour:eph" => ix.ephemeral("Only you see this.", Some(Components::new().row([Button::primary("tour:eph:more", "Replace me").into()]))).await,
        "tour:eph:more" => ix.update("Replaced, still only yours.", None).await,
        "tour:big" => {
            let mut c = Components::new();
            for e in 0..10 {
                c = c.embed(Embed::new().title(format!("Embed {e}")).description("d".repeat(540)).color(0x5865F2));
            }
            for r in 0..5 {
                c = c.row((0..5).map(|b| Button::secondary(format!("tour:big:{r}{b}"), format!("{r}.{b}")).into()));
            }
            ix.ephemeral("The most a message holds.", Some(c)).await
        }
        id if id.starts_with("tour:big:") => ix.ephemeral(&format!("Button {}", &id[9..]), None).await,
        "tour:fail" => ix.fail(Some("Refused on purpose.")).await,
        "tour:drop" => Ok(()),
        "tour:static" | "tour:static:form" => ix.modal(Modal::new("tour:static:form", "Instant").input("Anything", TextInput::short("x").optional())).await,
        "formA" => {
            let text = format!(
                "short: {}\nlong: {} chars\nselect: {:?}\nradio: {:?}\nboxes: {:?}",
                ix.text("short").unwrap_or("-"),
                ix.text("long").map_or(0, |t| t.chars().count()),
                ix.picked("select"),
                ix.picked("radio"),
                ix.picked("boxes")
            );
            ix.ephemeral(&text, None).await
        }
        "formB" => {
            let mut text = format!("subscribed: {}", ix.checked("sub"));
            for f in ix.files("pics") {
                match bot.download_file(f).await {
                    Ok(bytes) => text.push_str(&format!("\n{}: {} bytes, decrypted", f.name, bytes.len())),
                    Err(e) => text.push_str(&format!("\n{}: {e}", f.name)),
                }
            }
            ix.ephemeral(&text, None).await
        }
        "sel:string" | "sel:users" | "sel:roles" | "sel:channels" => ix.ephemeral(&format!("{}: {}", ix.custom_id(), ix.values().join(", ")), None).await,
        _ => ix.fail(Some("That button isn't mine any more.")).await,
    }
}

#[tokio::main]
async fn main() -> vector_sdk::Result<()> {
    let nsec = std::env::var("VECTOR_NSEC").expect("set VECTOR_NSEC to your bot's nsec");
    let bot = VectorBot::builder().nsec(nsec).build().await?;
    let _ = bot.update_profile("Tour Bot", "", "", "Tests every component API").await;
    println!("Tour bot online as {}", bot.npub());

    bot.static_modal("tour:static", Modal::new("tour:static:form", "Instant").input("Anything", TextInput::short("x").optional()));
    bot.command("tour", "Post the component tour").run(|ctx| async move {
        let _ = ctx.msg.channel().post("", PostOptions::default().ui(menu())).await;
    });
    bot.command("secret", "A private answer").int("n", "A number", true).ephemeral().run(|ctx| async move {
        let _ = ctx.reply(format!("Secret {}, private: {}", ctx.int("n").unwrap_or_default(), ctx.is_private())).await;
    });
    bot.command("city", "Autocomplete")
        .string("name", "Start typing", true)
        .autocomplete("name", |ctx| async move {
            let typed = ctx.typed.to_lowercase();
            ["Amsterdam", "Berlin", "Lisbon", "London", "Tokyo"].iter().filter(|c| c.to_lowercase().starts_with(&typed)).map(|c| (c.to_string(), c.to_string())).collect()
        })
        .run(|ctx| async move {
            let _ = ctx.reply(format!("Hello from {}!", ctx.str("name").unwrap_or("somewhere"))).await;
        });
    bot.message_command("Count words", |ix| async move {
        let words = ix.message().map_or(0, |m| m.content.split_whitespace().count());
        let _ = ix.ephemeral(&format!("{words} word{}.", if words == 1 { "" } else { "s" }), None).await;
    });
    bot.user_command("Wave", |ix| async move {
        let _ = ix.ephemeral(&format!("You waved at {}.", ix.target_user().unwrap_or_default()), None).await;
    });
    if let Ok(url) = std::env::var("VECTOR_ACTIVITY") {
        bot.activity(&url);
        bot.command("play", "Open the Mini App").ephemeral().run(|ctx| async move {
            if let Some(ix) = ctx.interaction() {
                let _ = ix.launch_activity().await;
            }
        });
    }

    let hits = Arc::new(AtomicU32::new(0));
    bot.run(move |bot, event| {
        let hits = hits.clone();
        async move {
            match event {
                BotEvent::Message(msg) if !msg.is_mine() && msg.text().trim() == "tour" => {
                    let _ = msg.channel().post("", PostOptions::default().ui(menu())).await;
                }
                BotEvent::Interaction(ix) => {
                    if let Err(e) = answer(&bot, &hits, ix).await {
                        eprintln!("answer failed: {e}");
                    }
                }
                _ => {}
            }
        }
    })
    .await
}

//! A poll with buttons, a region picker and a feedback form: Discord's components on Vector.
//! Send it "poll" in a DM or a Channel it's in; `/tally` shows the votes to you alone,
//! `/city` suggests as you type, and Apps › Count words on any message counts its words.
//! With `VECTOR_ACTIVITY` set to an `https` link to an `.xdc`, `/play` launches it as the bot's
//! activity.
//!
//! Run with:
//! ```sh
//! VECTOR_NSEC=nsec1... cargo run -p vector_sdk --example buttons_bot
//! ```

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use vector_sdk::ui::{Button, Component, Components, Embed, Modal, StringSelect, TextInput};
use vector_sdk::{BotEvent, PostOptions, VectorBot};

fn poll(yes: u32, no: u32) -> Components {
    Components::new()
        .embed(Embed::new().title("Ship v0.6 today?").description(format!("Yes {yes} · No {no}")).color(0x5865F2))
        .row([Button::success("poll:yes", "Yes").into(), Button::danger("poll:no", "No").into(), Button::secondary("feedback", "Feedback").into()])
        .row([StringSelect::new("region").placeholder("Your region").option("Europe", "eu").option("America", "us").option("Asia", "asia").into()])
}

#[tokio::main]
async fn main() -> vector_sdk::Result<()> {
    let nsec = std::env::var("VECTOR_NSEC").expect("set VECTOR_NSEC to your bot's nsec");
    let bot = VectorBot::builder().nsec(nsec).build().await?;
    let _ = bot.update_profile("Buttons Bot", "", "", "Discord-style buttons, menus and forms on Vector").await;
    println!("Buttons bot online as {}", bot.npub());
    let votes = Arc::new((AtomicU32::new(0), AtomicU32::new(0)));

    // Private: in Vector, nobody else sees `/tally` run or its answer.
    let tally = votes.clone();
    bot.command("tally", "See the votes so far, privately").ephemeral().run(move |ctx| {
        let tally = tally.clone();
        async move {
            let (yes, no) = (tally.0.load(Ordering::Relaxed), tally.1.load(Ordering::Relaxed));
            let card = Components::new().embed(Embed::new().title("Votes so far").description(format!("Yes {yes} · No {no}")).color(0x5865F2));
            let _ = match ctx.interaction() {
                Some(ix) => ix.ephemeral("", Some(card)).await,
                None => ctx.reply(format!("Yes {yes} · No {no}")).await.map(|_| ()),
            };
        }
    });

    // Opens straight from the manifest: no round trip to the bot, so no wait even on a slow relay.
    bot.static_modal(
        "feedback",
        Modal::new("feedback:form", "Feedback")
            .input("What should we fix first?", TextInput::paragraph("text").length(1, 1000))
            .input("A screenshot, if it helps", Component::file_upload("shot", 0, 1, &["image/*"])),
    );

    bot.command("city", "Name your nearest city")
        .string("name", "Start typing", true)
        .autocomplete("name", |ctx| async move {
            let typed = ctx.typed.to_lowercase();
            ["Amsterdam", "Berlin", "Buenos Aires", "London", "Lisbon", "Tokyo"]
                .iter()
                .filter(|c| c.to_lowercase().starts_with(&typed))
                .map(|c| (c.to_string(), c.to_string()))
                .collect()
        })
        .run(|ctx| async move {
            let _ = ctx.reply(format!("Hello from {}!", ctx.str("name").unwrap_or("somewhere"))).await;
        });

    if let Ok(url) = std::env::var("VECTOR_ACTIVITY") {
        bot.activity(&url);
        bot.command("play", "Open the bot's Mini App").ephemeral().run(|ctx| async move {
            if let Some(ix) = ctx.interaction() {
                let _ = ix.launch_activity().await;
            }
        });
    }

    bot.message_command("Count words", |ix| async move {
        let words = ix.message().map_or(0, |m| m.content.split_whitespace().count());
        let _ = ix.ephemeral(&format!("That message has {words} word{}.", if words == 1 { "" } else { "s" }), None).await;
    });

    bot.run(move |bot, event| {
        let votes = votes.clone();
        async move {
            match event {
                BotEvent::Message(msg) if !msg.is_mine() && msg.text().trim() == "poll" => {
                    let _ = msg.channel().post("", PostOptions::default().ui(poll(0, 0))).await;
                }
                BotEvent::Interaction(ix) => {
                    let done = match ix.custom_id() {
                        "poll:yes" | "poll:no" => {
                            let slot = if ix.custom_id() == "poll:yes" { &votes.0 } else { &votes.1 };
                            slot.fetch_add(1, Ordering::Relaxed);
                            let (yes, no) = (votes.0.load(Ordering::Relaxed), votes.1.load(Ordering::Relaxed));
                            ix.update("", Some(poll(yes, no))).await
                        }
                        "region" => ix.ephemeral(&format!("Noted: {}", ix.values().join(", ")), None).await,
                        "feedback:form" => {
                            let mut thanks = format!("Thanks! You said: {}", ix.text("text").unwrap_or_default());
                            for shot in ix.files("shot") {
                                match bot.download_file(shot).await {
                                    Ok(bytes) => thanks.push_str(&format!("\nGot {} ({} bytes).", shot.name, bytes.len())),
                                    Err(e) => thanks.push_str(&format!("\nCouldn't fetch {}: {e}", shot.name)),
                                }
                            }
                            ix.ephemeral(&thanks, None).await
                        }
                        _ => ix.fail(Some("That button isn't mine any more.")).await,
                    };
                    if let Err(e) = done {
                        eprintln!("answer failed: {e}");
                    }
                }
                _ => {}
            }
        }
    })
    .await
}

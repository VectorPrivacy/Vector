//! A poll with buttons, a region picker and a feedback form: Discord's components on Vector.
//! Send it "poll" in a DM or a Channel it's in; `/tally` shows the votes to you alone.
//!
//! Run with:
//! ```sh
//! VECTOR_NSEC=nsec1... cargo run -p vector_sdk --example buttons_bot
//! ```

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use vector_sdk::ui::{Button, Components, Embed, Modal, StringSelect, TextInput};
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

    bot.run(move |_bot, event| {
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
                        "feedback" => {
                            let form = Modal::new("feedback:form", "Feedback")
                                .input("What should we fix first?", TextInput::paragraph("text").length(1, 1000));
                            ix.modal(form).await
                        }
                        "feedback:form" => ix.ephemeral(&format!("Thanks! You said: {}", ix.text("text").unwrap_or_default()), None).await,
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

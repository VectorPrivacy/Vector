//! A DM's shared pins: one side pins, the other sees it, and either side unpins.

use crate::{bot, Checks, Lab};
use std::time::Duration;
use vector_sdk::BotEvent;

pub async fn run(role: &str, lab: Lab) {
    let mut checks = Checks::new(&lab, role);
    let (bot, seen) = bot(&lab, role).await;
    lab.put(&format!("npub-{role}"), &bot.npub());
    let peer_role = if role == "a" { "b" } else { "a" };
    let peer = lab.wait(&format!("npub-{peer_role}"), 300).await.expect("the other's npub");
    let pins = || vector_core::dm_pins::pinned(&peer).into_iter().map(|p| p.id).collect::<Vec<_>>();
    let became = |want: Vec<String>| {
        let peer = peer.clone();
        async move {
            for _ in 0..600 {
                if vector_core::dm_pins::pinned(&peer).iter().map(|p| &p.id).eq(want.iter()) {
                    return true;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            false
        }
    };

    if role == "a" {
        let sent = bot.core().send_dm(&peer, "pin me").await;
        checks.check("sends", sent.is_ok(), crate::outcome(&sent));
        let id = lab.wait("pinned", 120).await.expect("the other pins it");
        checks.check("their pin arrives", became(vec![id.clone()]).await, format!("{:?}", pins()));
        let off = vector_core::dm_pins::set(&peer, &id, false).await;
        checks.check("unpins it", off.is_ok() && pins().is_empty(), crate::outcome(&off));
    } else {
        let id = seen
            .wait_for(90, |e| match e {
                BotEvent::Message(m) if m.message.content == "pin me" => Some(m.message.id.clone()),
                _ => None,
            })
            .await
            .expect("their message");
        let on = vector_core::dm_pins::set(&peer, &id, true).await;
        checks.check("pins theirs", on.is_ok() && pins() == [id.clone()], crate::outcome(&on));
        lab.put("pinned", &id);
        checks.check("their unpin arrives", became(Vec::new()).await, format!("{:?}", pins()));
    }
    let lines = vector_core::db::events::get_system_events_for_chat(&peer).unwrap_or_default();
    checks.check("one line per change", lines.len() == 2, format!("{} lines", lines.len()));
    tokio::time::sleep(Duration::from_secs(5)).await;
}

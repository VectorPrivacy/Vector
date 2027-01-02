//! A DM's shared Self-Destruct Timer: one side sets it, the other's messages carry it, and
//! either side turns it off.

use crate::{bot, Checks, Lab};
use std::time::Duration;
use vector_sdk::BotEvent;

pub async fn run(role: &str, lab: Lab) {
    let mut checks = Checks::new(&lab, role);
    let (bot, seen) = bot(&lab, role).await;
    lab.put(&format!("npub-{role}"), &bot.npub());
    let peer_role = if role == "a" { "b" } else { "a" };
    let peer = lab.wait(&format!("npub-{peer_role}"), 300).await.expect("the other's npub");
    let timer = || vector_core::self_destruct::chat_duration_secs(&peer);
    let became = |want: Option<u64>| {
        let peer = peer.clone();
        async move {
            for _ in 0..600 {
                if vector_core::self_destruct::chat_duration_secs(&peer) == want {
                    return true;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            false
        }
    };
    let message = |text: &'static str| {
        seen.wait_for(90, move |e| match e {
            BotEvent::Message(m) if m.message.content == text => Some(m.message.expiration),
            _ => None,
        })
    };

    if role == "a" {
        let set = vector_core::dm_shared::set_timer(&peer, Some(120)).await;
        checks.check("sets the timer", set.is_ok(), crate::outcome(&set));
        let theirs = message("under the timer").await;
        let left = theirs.flatten().map(|e| e.saturating_sub(vector_core::clock::now_secs()));
        checks.check("their message carries it", left.is_some_and(|s| (60..=125).contains(&s)), format!("{left:?}s left"));
        checks.check("they turn it off and we follow", became(None).await, format!("{:?}", timer()));
        let after = message("after off").await;
        checks.check("then nothing expires", after == Some(None), format!("{after:?}"));
    } else {
        checks.check("their timer arrives", became(Some(120)).await, format!("{:?}", timer()));
        let sent = bot.core().send_dm(&peer, "under the timer").await;
        checks.check("answers", sent.is_ok(), crate::outcome(&sent));
        tokio::time::sleep(Duration::from_secs(3)).await;
        let off = vector_core::dm_shared::set_timer(&peer, None).await;
        checks.check("turns it off", off.is_ok(), crate::outcome(&off));
        let sent = bot.core().send_dm(&peer, "after off").await;
        checks.check("answers again", sent.is_ok(), crate::outcome(&sent));
    }
    let lines = vector_core::db::events::get_system_events_for_chat(&peer).unwrap_or_default();
    checks.check("one line per change", lines.len() == 2, format!("{} lines", lines.len()));
    tokio::time::sleep(Duration::from_secs(5)).await;
}

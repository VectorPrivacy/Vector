//! A member's side of interactions: send one to a bot, privately, and hear its answers.

use futures_util::StreamExt;
use nostr_sdk::prelude::*;

use super::interaction::{self, Answer, Interaction, Response, ACK_TIMEOUT_MS, DEFER_WINDOW_SECS, KIND_WRAP};
use crate::community::v2::community::CommunityV2;

/// Where the bot hears this member.
#[derive(Clone, Copy)]
pub enum Route<'a> {
    Dm,
    Community(&'a CommunityV2),
}

/// What became of one interaction, as it happens.
#[derive(Clone, Debug, PartialEq)]
pub enum Answered {
    Answer(Answer),
    /// No answer in time: the interaction failed.
    TimedOut,
}

impl Answered {
    /// Only a deferral leaves more to come.
    pub fn is_final(&self) -> bool {
        !matches!(self, Answered::Answer(Answer { response: Response::Defer { .. }, .. }))
    }
}

/// Send `ix` to `bot` and stream its answers: everything up to a final one, or [`Answered::TimedOut`].
/// Nothing is stored, on relays or here.
pub async fn send(ix: Interaction, bot: PublicKey, route: Route<'_>) -> Result<tokio::sync::mpsc::Receiver<Answered>, String> {
    let client = crate::state::nostr_client().ok_or("not connected")?;
    let reply = ix.reply_keys()?;
    let (urls, wrap, targets) = match route {
        Route::Dm => {
            let targets = crate::inbox_relays::resolve_gift_wrap_targets(&client, &bot).await;
            if let Some(why) = targets.refused.clone().or_else(|| targets.unknown.clone()) {
                return Err(why);
            }
            let urls: Vec<RelayUrl> = targets.resolved.iter().map(|(u, _)| u.clone()).collect();
            (urls, interaction::send_wrap(&ix, &bot, None).await?, Some(targets))
        }
        Route::Community(c) => {
            let keys = crate::community::v2::derive::interaction_group_key(&c.community_root, c.id(), &bot.to_bytes(), c.root_epoch).keys().clone();
            let urls = c.relays.iter().filter_map(|r| RelayUrl::parse(r).ok()).collect();
            crate::community::v2::streamauth::register([keys.clone()]);
            (urls, interaction::send_wrap(&ix, &bot, Some(&keys)).await?, None)
        }
    };
    if urls.is_empty() {
        return Err("the bot has no relay this network reaches".into());
    }
    crate::community::v2::streamauth::register([reply.clone()]);
    let window = std::time::Duration::from_secs(DEFER_WINDOW_SECS);
    let filter = Filter::new().kind(Kind::Custom(KIND_WRAP)).author(reply.public_key()).limit(0);
    let listen: std::collections::HashMap<RelayUrl, Vec<Filter>> = urls.iter().map(|u| (u.clone(), vec![filter.clone()])).collect();
    // Listening before the send: an answer is never stored, so one that beats the REQ is lost.
    let stream = client.stream_events(listen).policy(ReqExitPolicy::WaitDurationAfterEOSE(window)).timeout(window).await;
    let finish = |client: Client, targets: Option<crate::inbox_relays::GiftWrapTargets>, reply: PublicKey| async move {
        crate::community::v2::streamauth::forget(&reply);
        if let Some(t) = targets {
            crate::inbox_relays::teardown_gift_wrap_targets(&client, &t).await;
        }
    };
    let mut stream = match stream {
        Ok(s) => s,
        Err(e) => {
            finish(client, targets, reply.public_key()).await;
            return Err(e.to_string());
        }
    };
    let sent = match &targets {
        Some(t) => crate::inbox_relays::publish_gift_wrap_to_targets(&client, t, &wrap).await.map_err(|e| e.to_string()),
        None => crate::inbox_relays::send_event_first_ok(&client, urls, &wrap).await.map_err(|e| e.to_string()),
    };
    if !sent.as_ref().is_ok_and(|o| !o.success.is_empty()) {
        drop(stream);
        finish(client, targets, reply.public_key()).await;
        return Err(sent.err().unwrap_or_else(|| "no relay took the interaction".into()));
    }

    let (tx, rx) = tokio::sync::mpsc::channel(4);
    crate::db::spawn_bound(async move {
        let mut deadline = crate::rt::time::Instant::now() + std::time::Duration::from_millis(ACK_TIMEOUT_MS);
        loop {
            let next = match crate::rt::time::timeout_at(deadline, stream.next()).await {
                Ok(Some((_, Ok(event)))) => event,
                Ok(Some((_, Err(_)))) => continue,
                Ok(None) | Err(_) => {
                    let _ = tx.send(Answered::TimedOut).await;
                    break;
                }
            };
            let Ok(answer) = interaction::open_response(&next, &reply) else { continue };
            if answer.bot != bot || answer.request_id != ix.request_id {
                continue;
            }
            let answered = Answered::Answer(answer);
            let done = answered.is_final();
            if !done {
                deadline = crate::rt::time::Instant::now() + window;
            }
            if tx.send(answered).await.is_err() || done {
                break;
            }
        }
        drop(stream);
        finish(client, targets, reply.public_key()).await;
    });
    Ok(rx)
}

/// [`send`] about a message in `chat`, a DM's npub or a Channel's id: the route, Community and
/// Channel come from the chat.
pub async fn send_in(chat: &str, mut ix: Interaction, bot: PublicKey) -> Result<tokio::sync::mpsc::Receiver<Answered>, String> {
    if chat.starts_with("npub1") {
        return send(ix, bot, Route::Dm).await;
    }
    let channel = crate::simd::hex::hex_to_bytes_32(chat);
    let community = crate::db::community::community_id_for_channel(chat)?
        .and_then(|id| crate::db::community::load_community_v2(&crate::community::CommunityId(crate::simd::hex::hex_to_bytes_32(&id))).ok().flatten())
        .ok_or("no such Channel")?;
    (ix.community, ix.channel) = (Some(community.id().0), Some(channel));
    send(ix, bot, Route::Community(&community)).await
}

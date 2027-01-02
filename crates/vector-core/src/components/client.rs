//! A member's side of interactions: send one to a bot, privately, and hear its answers.

use futures_util::StreamExt;
use nostr_sdk::prelude::*;

use super::interaction::{self, Answer, Interaction, InteractionKind, Response, ACK_TIMEOUT_MS, DEFER_WINDOW_SECS, KIND_WRAP};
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

/// Answers heard for one interaction: its own and Discord's five follow-ups, with room to spare.
const MAX_ANSWERS: usize = 16;

/// Interactions still heard for a bot's follow-ups: each holds a subscription, so the oldest
/// gives way past this many.
pub const MAX_FOLLOWING: usize = 8;

#[derive(Default)]
struct Following(std::collections::VecDeque<tokio::sync::oneshot::Sender<()>>);

/// Takes a follow-up slot; the returned channel closes when a newer interaction needs it.
fn follow_slot() -> tokio::sync::oneshot::Receiver<()> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let slots = crate::db::current_session().scoped::<Following, std::sync::Mutex<Following>>();
    let mut slots = slots.lock().unwrap_or_else(|e| e.into_inner());
    slots.0.retain(|s| !s.is_closed());
    while slots.0.len() >= MAX_FOLLOWING {
        slots.0.pop_front();
    }
    slots.0.push_back(tx);
    rx
}

/// Send `ix` to `bot` and stream its answers: everything up to a final one, or [`Answered::TimedOut`].
/// After a reply or an acknowledgement the bot's private follow-ups keep arriving, until the
/// receiver is dropped or the window closes. Nothing is stored, on relays or here.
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
        // Set once the answer is in: closed by a newer interaction taking the slot.
        let mut following: Option<tokio::sync::oneshot::Receiver<()>> = None;
        // Each relay delivers its own copy of an answer.
        let mut heard = Vec::new();
        loop {
            let next = tokio::select! {
                next = crate::rt::time::timeout_at(deadline, stream.next()) => next,
                _ = tx.closed() => break,
                _ = async { match following.as_mut() { Some(f) => { let _ = f.await; } None => std::future::pending().await } } => break,
            };
            let next = match next {
                Ok(Some((_, Ok(event)))) => event,
                Ok(Some((_, Err(_)))) => continue,
                Ok(None) | Err(_) => {
                    if following.is_none() {
                        let _ = tx.send(Answered::TimedOut).await;
                    }
                    break;
                }
            };
            let Ok(answer) = interaction::open_response(&next, &reply) else { continue };
            if answer.bot != bot || answer.request_id != ix.request_id || heard.contains(&answer.id) || heard.len() >= MAX_ANSWERS {
                continue;
            }
            // Past the answer, only further private messages mean anything.
            if following.is_some() && !matches!(answer.response, Response::Ephemeral { .. }) {
                continue;
            }
            heard.push(answer.id);
            let followable = ix.kind != InteractionKind::Autocomplete && matches!(answer.response, Response::Ack { .. } | Response::Ephemeral { .. });
            let answered = Answered::Answer(answer);
            let done = answered.is_final();
            if !done || followable {
                deadline = crate::rt::time::Instant::now() + window;
            }
            if followable && following.is_none() {
                following = Some(follow_slot());
            }
            if tx.send(answered).await.is_err() || (done && following.is_none()) {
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

/// Encrypts a file for a form and puts it on this account's Blossom servers: only the bot the
/// form goes to gets its key.
pub async fn upload_file(name: &str, bytes: Vec<u8>) -> Result<interaction::FileRef, String> {
    use std::sync::Arc;
    if bytes.len() as u64 > crate::components::MAX_FORM_FILE_BYTES {
        return Err(format!("{name} is over {}", crate::crypto::format_bytes(crate::components::MAX_FORM_FILE_BYTES)));
    }
    let extension = std::path::Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let mime = crate::crypto::mime_from_extension(&extension);
    let (key, nonce): ([u8; 32], [u8; 16]) = (rand::random(), rand::random());
    let params = crate::crypto::EncryptionParams { key: crate::simd::hex::bytes_to_hex_string(&key), nonce: crate::simd::hex::bytes_to_hex_string(&nonce) };
    let size = bytes.len() as u64;
    let sealed = crate::crypto::encrypt_data(&bytes, &params)?;
    let signer = crate::signer::active_signer().map_err(|e| e.to_string())?;
    let servers = crate::blossom_servers::compute_enabled_servers();
    if servers.is_empty() {
        return Err("No Blossom servers configured".into());
    }
    let quiet: crate::blossom::ProgressCallback = Arc::new(|_, _| Ok(()));
    let accepted = crate::blossom::upload_blob_with_progress_and_failover(
        signer,
        servers,
        Arc::new(sealed),
        Some(mime),
        true,
        quiet,
        Some(3),
        Some(std::time::Duration::from_secs(2)),
        None,
    )
    .await?;
    Ok(interaction::FileRef { url: accepted.url.into(), key, nonce, size, name: name.into(), mime: mime.into() })
}

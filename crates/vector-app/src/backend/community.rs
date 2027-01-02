//! Concord Communities: summaries, rosters, channel history and sends, and the catch-up that
//! pages every held channel behind the live subscription.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::stream::{self, StreamExt};
use nostr_sdk::prelude::*;
use serde_json::{Value, json};
use vector_core::community::transport::LiveTransport;
use vector_core::community::v2::community::CommunityV2;
use vector_core::community::v2::realtime;
use vector_core::community::v2::volley::{self, PaintTarget};
use vector_core::community::{ChannelId, CommunityId};
use vector_core::sending::SendCallback;
use vector_core::simd::hex::bytes_to_hex_32;
use vector_core::{Message, STATE, VectorCore, db};

use super::messaging::Callback;

fn id32(hex: &str) -> Result<[u8; 32], String> {
    if hex.len() != 64 {
        return Err(format!("invalid id: {hex}")); // i18n-exempt: developer error
    }
    Ok(vector_core::simd::hex::hex_to_bytes_32(hex))
}

fn is_held(community_id: &str) -> bool {
    id32(community_id)
        .is_ok_and(|b| db::community::community_held(&CommunityId(b)).unwrap_or(false))
}

fn load(community_id: &str) -> Result<CommunityV2, String> {
    db::community::load_community_v2(&CommunityId(id32(community_id)?))?
        .ok_or_else(|| crate::t::community_not_found().to_string())
}

/// `list_communities`' shape, which `data::Community` reads.
pub fn summarize(c: &CommunityV2) -> Value {
    let me = vector_core::my_public_key();
    let mine = VectorCore::my_channel_permissions(c);
    let owner = c.owner().ok();
    let roster = db::community::get_community_roles(&bytes_to_hex_32(&c.identity.community_id.0)).unwrap_or_default();
    let owner_hex = owner.map(|o| o.to_hex());
    json!({
        "community_id": bytes_to_hex_32(&c.identity.community_id.0),
        "name": c.name,
        "description": c.description.clone().unwrap_or_default(),
        "is_owner": matches!((me, owner), (Some(m), Some(o)) if m == o),
        "has_icon": c.icon.is_some(),
        "channels": c.layout().1.into_iter().map(|(ch, cat)| json!({
            "channel_id": bytes_to_hex_32(&ch.id.0),
            "name": ch.name,
            "private": ch.private,
            "readable": !ch.private || ch.key.is_some(),
            "category_id": cat.map(|k| bytes_to_hex_32(&k.id)),
            "topic": ch.topic(),
            "view": ch.view().as_str(),
            "my_permissions": mine.get(&ch.id.0).map(|p| p.to_string()),
            "restricted": ch.restricted(),
            "can_post": vector_core::community::v2::service::can_post(c, &ch.id),
            "locked": ch.locked(),
            "public_until": ch.public_until(),
            "timer": c.channel_timer(&ch.id),
            "own_timer": ch.own_timer(),
            "forum": ch.forum_settings(),
            "manage_threads": me.is_some_and(|m| vector_core::community::forum::manages_threads(&roster, owner_hex.as_deref(), &m.to_hex(), &bytes_to_hex_32(&ch.id.0), ch.private)),
            "can_comment": me.is_some_and(|m| vector_core::community::forum::may_comment(&roster, owner_hex.as_deref(), &m.to_hex(), &bytes_to_hex_32(&ch.id.0), ch.private)),
        })).collect::<Vec<_>>(),
        "categories": VectorCore::categories_json(c),
        "primary_channel": c.primary_channel().map(|ch| bytes_to_hex_32(&ch.id.0)),
        "owner_npub": owner.and_then(|pk| pk.to_bech32().ok()),
        "dissolved": c.dissolved,
        "relays": c.relays,
        "voice_relays": c.voice_relays(),
        "system_channel": c.system_lines_target().map(|ch| bytes_to_hex_32(&ch.id.0)),
        "landing_channel": c.landing_channel().map(|ch| bytes_to_hex_32(&ch.id.0)),
    })
}

pub fn list() -> Vec<Value> {
    try_list().unwrap_or_default()
}

pub fn try_list() -> Result<Vec<Value>, String> {
    Ok(db::community::list_community_ids()?
        .iter()
        .filter_map(|id| db::community::load_community_v2(id).ok().flatten())
        .map(|c| summarize(&c))
        .collect())
}

/// The roster as npubs, and which of them hold the admin role.
pub async fn members(community_id: String) -> (Vec<String>, Vec<String>) {
    let (members, admins, _) = roster_only(community_id).await;
    (members, admins)
}

/// The roster panel's read: counted members, admins, and who posts outside the Guestbook
/// (npub → `no_join` | `departed`), shown but never counted.
pub async fn roster(
    community_id: String,
) -> (Vec<String>, Vec<String>, std::collections::HashMap<String, String>, Option<Value>) {
    let (members, admins, unlisted) = roster_only(community_id.clone()).await;
    let graph = is_held(&community_id).then(|| VectorCore.community_role_graph(&community_id).ok()).flatten();
    (members, admins, unlisted, graph)
}

/// [`roster`] without the role graph.
pub async fn roster_only(community_id: String) -> (Vec<String>, Vec<String>, std::collections::HashMap<String, String>) {
    let mut members = Vec::new();
    let mut unlisted = std::collections::HashMap::new();
    for m in VectorCore.get_community_members(&community_id).await {
        let Some(npub) = m.get("npub").and_then(Value::as_str) else { continue };
        match m.get("unlisted").and_then(Value::as_str) {
            Some(why) => {
                unlisted.insert(npub.to_string(), why.to_string());
            }
            None => members.push(npub.to_string()),
        }
    }
    let admins = if is_held(&community_id) {
        VectorCore
            .community_roles(&community_id)
            .ok()
            .and_then(|r| r.get("admins").cloned())
            .and_then(|a| serde_json::from_value::<Vec<String>>(a).ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    (members, admins, unlisted)
}

/// A channel's newest page, or the page before `before_ms`; whether its start is reached.
pub async fn sync_channel(channel_id: String, before_ms: Option<u64>) -> Result<bool, String> {
    use vector_core::community::cache;
    let is_older = before_ms.is_some();
    let Some(_claim) = cache::claim_page_fetch(&channel_id, is_older) else {
        // Not "more remains" at once: a caller paging on would spin while the holder runs.
        vector_core::rt::time::sleep(Duration::from_millis(300)).await;
        return Ok(false);
    };
    let community_id =
        db::community::community_id_for_channel(&channel_id)?.ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
    if !is_held(&community_id) {
        return Ok(true);
    }
    const LIMIT: usize = 50;
    let before = before_ms.map(|m| m / 1000);
    let count =
        db::scoped(VectorCore.sync_community_channel_page(&channel_id, LIMIT, before, None))
            .await
            .map(|(c, _)| c)
            .unwrap_or_default();
    if is_older {
        back_off_unanswered(&channel_id, count.unreachable).await;
    }
    Ok(if is_older {
        vector_core::community::reached_history_start(&channel_id, before, &count)
    } else {
        count.new_messages < LIMIT
    })
}

struct UnansweredOlder;

/// The timeline asks for an older page again as soon as one comes back unfinished, so one no relay
/// answered is held back: 1 s, doubling to 8 s.
async fn back_off_unanswered(channel_id: &str, unanswered: bool) {
    let wait = {
        let misses = db::current_session().scoped::<UnansweredOlder, std::sync::Mutex<std::collections::HashMap<String, u32>>>();
        let mut misses = misses.lock().unwrap_or_else(|e| e.into_inner());
        if !unanswered {
            misses.remove(channel_id);
            return;
        }
        let n = misses.entry(channel_id.to_string()).or_insert(0);
        let wait = Duration::from_secs(1 << (*n).min(3));
        *n += 1;
        wait
    };
    vector_core::rt::time::sleep(wait).await;
}

/// The channel just opened: its newest page alone first, ahead of every background walk, so the
/// reader sees the latest messages before the deeper catch-up behind it; then that catch-up.
pub async fn sync_focused(channel_id: String) -> Result<bool, String> {
    set_focus(&channel_id);
    let community_id =
        db::community::community_id_for_channel(&channel_id)?.ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
    if !is_held(&community_id) {
        return Ok(true);
    }
    {
        let _first = vector_core::community::cache::foreground();
        use vector_core::boot_probe::{dials, foreground_phases};
        let (asked, dialled, before) = (web_time::Instant::now(), dials(), foreground_phases());
        let _ = vector_core::community::cache::in_foreground(db::scoped(VectorCore.sync_community_channel_head(&channel_id, 50))).await;
        let after = foreground_phases();
        vector_core::boot_probe::note_focused(asked.elapsed(), dials() - dialled, (after.0 - before.0, after.1 - before.1, after.2 - before.2));
    }
    sync_channel(channel_id, None).await
}

struct Focus;

fn focus() -> std::sync::Arc<std::sync::Mutex<Option<String>>> {
    db::current_session().scoped::<Focus, std::sync::Mutex<Option<String>>>()
}

/// The last channel on screen, kept across logins: most often the first one opened after the
/// next login, so that login's sweep dials and reads it first.
const LAST_FOCUS: &str = "community_last_focus";

/// The channel on screen, which a sweep reads before the rest.
fn set_focus(channel_id: &str) {
    let was = focus().lock().unwrap_or_else(|e| e.into_inner()).replace(channel_id.to_string());
    if was.as_deref() != Some(channel_id) {
        let _ = db::settings::set_sql_setting(LAST_FOCUS.into(), channel_id.to_string());
    }
}

/// The channel on screen, or before anything is opened this session, the last one before it.
fn focus_or_last() -> Option<String> {
    let now = focus().lock().unwrap_or_else(|e| e.into_inner()).clone();
    now.or_else(|| db::settings::get_sql_setting(LAST_FOCUS.into()).ok().flatten())
}

/// Background walks of `channels`, a few at a time, each after any foreground fetch and the
/// channel on screen first.
async fn walk_channels(mut channels: Vec<String>) {
    let on_screen = focus_or_last();
    if let Some(at) = on_screen.and_then(|f| channels.iter().position(|c| *c == f)) {
        let ch = channels.remove(at);
        channels.insert(0, ch);
    }
    stream::iter(channels)
        .map(|cid| async move {
            vector_core::community::cache::after_foreground().await;
            if !db::session_stopped() {
                let _ = sync_channel(cid, None).await;
            }
        })
        .buffer_unordered(WINDOW)
        .collect::<Vec<()>>()
        .await;
}

/// `fill_community_gap`: the hole a scroll up from `before_ms` is about to cross, filled from the
/// relays first, or the database read below it would step straight across. 0 when there is none.
pub async fn fill_gap(channel_id: String, before_ms: u64) -> usize {
    let Some(_claim) = vector_core::community::cache::claim_page_fetch(&channel_id, true) else {
        return 0;
    };
    db::scoped(async move { VectorCore.fill_community_gap(&channel_id, before_ms).await.unwrap_or(0) }).await
}

/// One relay page of a channel's history older than `before_ms`, for a walk back to a point:
/// whether it reached the start, how many messages were new here, and the oldest it reached (ms).
pub async fn walk_channel(channel_id: String, before_ms: u64) -> Result<(bool, usize, Option<u64>), String> {
    use vector_core::community::cache;
    let Some(_claim) = cache::claim_page_fetch(&channel_id, true) else {
        return Ok((false, 0, None));
    };
    let community_id =
        db::community::community_id_for_channel(&channel_id)?.ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
    if !is_held(&community_id) {
        return Ok((true, 0, None));
    }
    const LIMIT: usize = 50;
    let before = Some(before_ms / 1000);
    let count = db::scoped(VectorCore.sync_community_channel_page(&channel_id, LIMIT, before, None))
        .await
        .map(|(c, _)| c)
        .unwrap_or_default();
    let start = vector_core::community::reached_history_start(&channel_id, before, &count);
    Ok((start, count.new_messages, count.next_before.map(|s| s * 1000)))
}

/// What a send in a Forum is: a new post, or a comment on one.
#[derive(Clone, Debug, PartialEq)]
pub enum Thread {
    Post { title: String, tags: Vec<String>, poll: Option<vector_core::polls::Poll> },
    Comment { post: String },
}

impl Thread {
    /// What `m` was sent as, for a send again.
    pub fn of(m: &Message) -> Option<Thread> {
        match (&m.title, &m.thread) {
            (Some(title), _) => Some(Thread::Post {
                title: title.clone(),
                tags: m.forum_tags.clone(),
                poll: m.poll.as_deref().map(|p| vector_core::polls::Poll { votes: Vec::new(), ..p.clone() }),
            }),
            (None, Some(post)) => Some(Thread::Comment { post: post.clone() }),
            _ => None,
        }
    }

    /// A comment answers its parent, or the post itself when the composer quotes nothing.
    fn parent<'a>(&self, reply: Option<&'a str>) -> Option<&'a str> {
        match self {
            Thread::Comment { post } => reply.filter(|r| *r != post),
            Thread::Post { .. } => None,
        }
    }

    /// The pending bubble's forum fields.
    pub fn dress(&self, m: &mut Message) {
        match self {
            Thread::Post { title, tags, poll } => {
                m.poll = poll.clone().map(Box::new);
                m.title = Some(title.split_whitespace().collect::<Vec<_>>().join(" "));
                m.forum_tags = tags.clone();
                m.replied_to.clear();
            }
            Thread::Comment { post } => {
                m.thread = Some(post.clone());
                if m.replied_to.is_empty() {
                    m.replied_to = post.clone();
                }
            }
        }
    }

    /// Sends `rumor`'s words as a post or comment; the bubble's id is a local one.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn publish(
        &self,
        community: &CommunityV2,
        ch: &ChannelId,
        content: &str,
        reply: Option<&str>,
        emoji: &[(&str, &str)],
        extra_tags: Vec<Tag>,
        ms: u64,
    ) -> Result<String, vector_core::community::v2::service::Unsent> {
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        match self {
            Thread::Post { title, tags, poll } => {
                let (noted, poll_tags) = poll.as_ref().map(|p| p.on_post(content, &crate::t::poll_post_note())).unzip();
                let content = noted.as_deref().unwrap_or(content);
                let extra_tags = extra_tags.into_iter().chain(poll_tags.into_iter().flatten()).collect();
                vector_core::community::v2::service::try_send_post_at(&transport, community, ch, title, content, tags, emoji, extra_tags, ms).await
            }
            Thread::Comment { post } => {
                let parent = self.parent(reply);
                vector_core::community::v2::service::try_send_comment_at(&transport, community, ch, post, parent, content, emoji, extra_tags, ms).await
            }
        }
    }
}

/// A bubble id for a send whose rumor the service builds.
pub(super) fn pending_id() -> String {
    // device-clock: a local id, never compared with a time.
    let nanos = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    format!("pending-{nanos}")
}

/// The optimistic bubble carries the real id: the rumor is built before it shows. A post or
/// comment's bubble carries a local one, which its echo replaces.
pub async fn send(channel_id: String, content: String, replied_to: String, bot: Option<String>, thread: Option<Thread>) -> Result<(), String> {
    db::scoped(async move {
        let reply = (!replied_to.is_empty()).then_some(replied_to);
        let community_id = db::community::community_id_for_channel(&channel_id)?
            .ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
        let (content, role_mentions) =
            vector_core::community::mentions::resolve_in(&community_id, &content);
        let (content, text_spans) = vector_core::text_spans::extract_own(&content);
        let mut extra_tags: Vec<Tag> = vector_core::text_spans::to_nostr_tags(&text_spans)
            .into_iter()
            .collect();
        extra_tags.extend(vector_core::community::mentions::to_tags(&role_mentions));
        // Names the chosen bot, so only it runs a command two bots share.
        let bot = bot.as_deref().and_then(|b| PublicKey::parse(b).ok());
        extra_tags.extend(bot.map(|pk| vector_core::bot_interface::bot_tag(&pk)));
        let addressed_bots: Vec<String> = bot.and_then(|pk| pk.to_bech32().ok()).into_iter().collect();

        let author = vector_core::my_public_key().ok_or("Public key not set")?; // i18n-exempt: developer error
        let community = load(&community_id)?;
        let ch = ChannelId(id32(&channel_id)?);
        let channel = community
            .channel(&ch)
            .ok_or_else(|| crate::t::community_channel_not_found().to_string())?;
        let (_, epoch) = community.channel_secret(channel);
        let ms = vector_core::clock::now_ms();

        let emoji_tags = vector_core::emoji_packs::resolve_outbound_emoji_tags(&content);
        let emoji_pairs: Vec<(&str, &str)> = emoji_tags
            .iter()
            .map(|t| (t.shortcode.as_str(), t.url.as_str()))
            .collect();
        let reply_owned = match reply.as_deref() {
            Some(parent) => {
                let author_hex = STATE
                    .lock()
                    .await
                    .find_message(parent)
                    .and_then(|(_, m)| m.npub.as_deref().and_then(|n| PublicKey::parse(n).ok()))
                    .map(|pk| pk.to_hex())
                    .unwrap_or_default();
                Some((parent.to_string(), author_hex))
            }
            None => None,
        };
        let reply_ref = reply_owned
            .as_ref()
            .map(|(id, a)| (id.as_str(), a.as_str()));
        let expiry = vector_core::self_destruct::resolve_channel_send_expiry(&community, &ch, &channel_id);
        if let Some(exp) = expiry {
            extra_tags.push(Tag::expiration(Timestamp::from_secs(exp)));
        }
        if let Some(thread) = thread {
            let message_id = pending_id();
            let mut pending = Message {
                id: message_id.clone(),
                content: content.clone(),
                at: ms,
                pending: true,
                mine: true,
                npub: author.to_bech32().ok(),
                replied_to: reply.clone().unwrap_or_default(),
                emoji_tags: emoji_tags.clone(),
                text_spans,
                role_mentions,
                expiration: expiry,
                ..Default::default()
            };
            thread.dress(&mut pending);
            let _ = db::events::populate_reply_context(&mut pending).await;
            STATE.lock().await.add_message_to_chat(&channel_id, &pending);
            Callback.on_pending(&channel_id, &pending);
            vector_core::sending::keep_pending(&Callback, &channel_id, &pending).await;
            let sent = thread.publish(&community, &ch, &content, reply.as_deref(), &emoji_pairs, extra_tags, ms).await;
            return settle_send(&channel_id, &message_id, sent).await;
        }
        let rumor = vector_core::community::v2::chat::build_message_rumor(
            author,
            &ch,
            epoch,
            &content,
            reply_ref,
            &emoji_pairs,
            extra_tags.clone(),
            ms,
        );
        let rumor = vector_core::community::v2::service::outbound_rumor(&community, &ch, rumor);
        let message_id = rumor.id.ok_or("inner rumor has no id")?.to_hex(); // i18n-exempt: developer error

        let mut pending = Message {
            id: message_id.clone(),
            content: content.clone(),
            at: ms,
            pending: true,
            mine: true,
            npub: author.to_bech32().ok(),
            replied_to: reply.clone().unwrap_or_default(),
            emoji_tags: emoji_tags.clone(),
            text_spans,
            role_mentions,
            addressed_bots,
            expiration: expiry,
            ..Default::default()
        };
        let _ = db::events::populate_reply_context(&mut pending).await;
        STATE
            .lock()
            .await
            .add_message_to_chat(&channel_id, &pending);
        Callback.on_pending(&channel_id, &pending);
        vector_core::sending::keep_pending(&Callback, &channel_id, &pending).await;

        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        let sent = vector_core::community::v2::service::try_send_chat_message_at(
            &transport,
            &community,
            &ch,
            &content,
            reply_ref,
            &emoji_pairs,
            extra_tags,
            ms,
        )
        .await;
        settle_send(&channel_id, &message_id, sent).await
    })
    .await
}

/// Post a poll: `question` over at least two of `labels`, open for `days` (0 = no end).
pub async fn send_poll(channel_id: String, question: String, labels: Vec<String>, multi: bool, days: u32) -> Result<(), String> {
    db::scoped(async move {
        let poll = vector_core::polls::Poll::compose(&labels, multi, crate::pollcompose::ends_at(days)).ok_or_else(|| crate::t::poll_needs_two().to_string())?;
        let community_id = db::community::community_id_for_channel(&channel_id)?
            .ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
        let author = vector_core::my_public_key().ok_or("Public key not set")?; // i18n-exempt: developer error
        let community = load(&community_id)?;
        let ch = ChannelId(id32(&channel_id)?);
        let channel = community
            .channel(&ch)
            .ok_or_else(|| crate::t::community_channel_not_found().to_string())?;
        let (_, epoch) = community.channel_secret(channel);
        let ms = vector_core::clock::now_ms();
        let mut extra_tags = poll.wire_tags(&question);
        let expiry = vector_core::self_destruct::resolve_channel_send_expiry(&community, &ch, &channel_id);
        if let Some(exp) = expiry {
            extra_tags.push(Tag::expiration(Timestamp::from_secs(exp)));
        }
        let rumor = vector_core::community::v2::chat::build_poll_rumor(author, &ch, epoch, &question, extra_tags.clone(), ms);
        let rumor = vector_core::community::v2::service::outbound_rumor(&community, &ch, rumor);
        let message_id = rumor.id.ok_or("inner rumor has no id")?.to_hex(); // i18n-exempt: developer error
        let pending = Message {
            id: message_id.clone(),
            content: question.clone(),
            at: ms,
            pending: true,
            mine: true,
            npub: author.to_bech32().ok(),
            expiration: expiry,
            poll: Some(Box::new(poll)),
            ..Default::default()
        };
        STATE.lock().await.add_message_to_chat(&channel_id, &pending);
        Callback.on_pending(&channel_id, &pending);
        vector_core::sending::keep_pending(&Callback, &channel_id, &pending).await;

        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        let sent = vector_core::community::v2::service::try_send_poll_at(&transport, &community, &ch, &question, extra_tags, ms).await;
        settle_send(&channel_id, &message_id, sent).await
    })
    .await
}

/// Post a game invite in a Channel: the app file as `imeta` plus the invite.
pub async fn send_game_invite(
    channel_id: String,
    inv: vector_core::xdc_state::invite::Invite,
    file: vector_core::xdc_state::invite::InviteFile,
) -> Result<(), String> {
    let community_id = db::community::community_id_for_channel(&channel_id)?
        .ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
    let author = vector_core::my_public_key().ok_or("Public key not set")?; // i18n-exempt: developer error
    let community = load(&community_id)?;
    let ch = ChannelId(id32(&channel_id)?);
    let channel = community
        .channel(&ch)
        .ok_or_else(|| crate::t::community_channel_not_found().to_string())?;
    let (_, epoch) = community.channel_secret(channel);
    let ms = vector_core::clock::now_ms();
    let mut tags = vector_core::xdc_state::invite::channel_tags(&inv, &file);
    let expiry = vector_core::self_destruct::resolve_channel_send_expiry(&community, &ch, &channel_id);
    if let Some(exp) = expiry {
        tags.push(Tag::expiration(Timestamp::from_secs(exp)));
    }
    let rumor = vector_core::community::v2::chat::build_message_rumor(author, &ch, epoch, "", None, &[], tags.clone(), ms);
    let rumor = vector_core::community::v2::service::outbound_rumor(&community, &ch, rumor);
    let message_id = rumor.id.ok_or("inner rumor has no id")?.to_hex(); // i18n-exempt: developer error
    let pending = Message {
        id: message_id.clone(),
        at: ms,
        pending: true,
        mine: true,
        npub: author.to_bech32().ok(),
        expiration: expiry,
        attachments: vec![file.to_attachment()],
        xdc_invite: Some(Box::new(inv)),
        ..Default::default()
    };
    STATE.lock().await.add_message_to_chat(&channel_id, &pending);
    Callback.on_pending(&channel_id, &pending);
    vector_core::sending::keep_pending(&Callback, &channel_id, &pending).await;
    let transport = LiveTransport::with_timeout(Duration::from_secs(12));
    let sent = vector_core::community::v2::service::try_send_chat_message_at(&transport, &community, &ch, "", None, &[], tags, ms).await;
    settle_send(&channel_id, &message_id, sent).await
}

/// A send's pending row becomes the sent message, or the failed one it left behind.
async fn settle_send(channel_id: &str, message_id: &str, sent: Result<String, vector_core::community::v2::service::Unsent>) -> Result<(), String> {
    match sent {
        Ok(sent_id) => {
            let row = {
                let mut state = STATE.lock().await;
                if sent_id != message_id {
                    state.remove_message(message_id);
                    state.find_message(&sent_id).map(|(_, m)| m)
                } else {
                    state.update_message(message_id, |m| m.set_pending(false)).map(|(_, m)| m)
                }
            };
            if let Some(msg) = row {
                // Settled first: a Forum's list is read again as this lands, and must not find both rows.
                vector_core::sending::settle_pending(&Callback, channel_id, message_id, Some(&msg)).await;
                Callback.on_sent(channel_id, message_id, &msg);
            } else {
                vector_core::sending::settle_pending(&Callback, channel_id, message_id, None).await;
            }
            Ok(())
        }
        Err(unsent) => {
            if let Some(msg) = vector_core::community::v2::service::mark_unsent(channel_id, message_id, &unsent).await {
                vector_core::sending::settle_pending(&Callback, channel_id, message_id, Some(&msg)).await;
                Callback.on_failed(channel_id, message_id, &msg);
            }
            Err(unsent.error)
        }
    }
}

/// Vote once on the poll `poll_id`: `picks` has bit `i` set for its option `i`.
pub async fn vote(channel_id: String, poll_id: String, picks: u32) -> Result<(), String> {
    db::scoped(async move {
        let community_id = db::community::community_id_for_channel(&channel_id)?
            .ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
        let community = load(&community_id)?;
        let ch = ChannelId(id32(&channel_id)?);
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        vector_core::community::v2::service::send_poll_vote(&transport, &community, &ch, &poll_id, picks).await?;
        if let Some((_, msg)) = STATE.lock().await.find_message(&poll_id) {
            vector_core::traits::emit_message_replaced(&channel_id, &poll_id, &msg);
        }
        Ok(())
    })
    .await
}

pub enum Control<'a> {
    /// An emoji, and its picture when it is a custom one.
    React(&'a str, Option<&'a str>),
    Edit(&'a str),
    Delete,
}

/// Reactions, edits and deletes. The service's echo is silent, so the UI hears it here.
pub async fn control(channel_id: &str, target: &str, op: Control<'_>) -> Result<(), String> {
    match op {
        Control::React(emoji, url) => {
            vector_core::badges::check_new_reaction_allowance(target, emoji).await?;
            VectorCore
                .send_community_reaction(channel_id, target, emoji, url)
                .await
                .map_err(|e| e.to_string())?;
        }
        Control::Edit(content) => {
            VectorCore
                .edit_community_message(channel_id, target, content)
                .await
                .map_err(|e| e.to_string())?;
        }
        Control::Delete => {
            VectorCore
                .delete_community_message_in(channel_id, target)
                .await
                .map_err(|e| e.to_string())?;
            vector_core::emit_event(
                "message_removed",
                &json!({ "id": target, "chat_id": channel_id, "reason": "deleted" }),
            );
            return Ok(());
        }
    }
    if let Some((_, msg)) = STATE.lock().await.find_message(target) {
        vector_core::traits::emit_message_replaced(channel_id, target, &msg);
    }
    Ok(())
}

// ── Catch-up ────────────────────────────────────────────────────────────────

/// Channels paged at once.
const WINDOW: usize = 6;
/// The paint asks from a little before each channel's newest held message.
const SINCE_SLACK_SECS: u64 = 3600;

static IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static RERUN: AtomicBool = AtomicBool::new(false);

/// Sweep every held channel, or queue one more behind a sweep already going: a relay that came
/// up mid-run may hold what that run never asked it for.
pub fn request() {
    if IN_FLIGHT.swap(true, Ordering::SeqCst) {
        RERUN.store(true, Ordering::SeqCst);
        return;
    }
    db::spawn_bound(run());
}

#[cfg(not(target_family = "wasm"))]
fn rerun() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
    Box::pin(run())
}

#[cfg(target_family = "wasm")]
fn rerun() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()>>> {
    Box::pin(run())
}

/// Relays back since the last pass, and whether one is ours (it also holds the Community List).
struct Reconnected;
struct Resyncing;

/// A burst of reconnects becomes one catch-up, scoped to the Communities on those relays. One
/// that lands mid-pass queues for the next.
pub fn reconnected(relay: String, ours: bool) {
    let session = db::current_session();
    let pending = session.scoped::<Reconnected, std::sync::Mutex<(Vec<String>, bool)>>();
    {
        let mut p = pending.lock().unwrap_or_else(|e| e.into_inner());
        if !p.0.contains(&relay) {
            p.0.push(relay);
        }
        p.1 |= ours;
    }
    let busy = session.scoped::<Resyncing, AtomicBool>();
    if busy.swap(true, Ordering::AcqRel) {
        return;
    }
    db::spawn_bound(async move {
        loop {
            vector_core::rt::time::sleep(Duration::from_millis(1500)).await;
            let (relays, ours) = {
                let mut p = pending.lock().unwrap_or_else(|e| e.into_inner());
                (std::mem::take(&mut p.0), std::mem::take(&mut p.1))
            };
            if !relays.is_empty() && !db::session_stopped() {
                // The pool re-sends the DM sub on reconnect, not this targeted one.
                if let Some(client) = vector_core::state::nostr_client() {
                    realtime::refresh_subscription(&client).await;
                }
                resync(relays, ours).await;
            }
            busy.store(false, Ordering::Release);
            let queued = !pending.lock().unwrap_or_else(|e| e.into_inner()).0.is_empty();
            if !queued || db::session_stopped() || busy.swap(true, Ordering::AcqRel) {
                break;
            }
        }
    });
}

/// Only the gap: each channel's latest page is floored at its newest cursor.
async fn resync(relays: Vec<String>, ours: bool) {
    use vector_core::inbox_relays::normalize_relay_url;
    let back: std::collections::HashSet<String> = relays.iter().map(|r| normalize_relay_url(r)).collect();
    let uses = |list: &[String]| list.iter().any(|r| back.contains(&normalize_relay_url(r)));
    let mut channels: Vec<String> = Vec::new();
    for id in db::community::list_community_ids().unwrap_or_default() {
        let Ok(Some(c)) = db::community::load_community_v2(&id) else {
            continue;
        };
        if !uses(&c.relays) {
            continue;
        }
        // Its control, guestbook and rekeys may have moved in the gap too.
        realtime::enqueue_follow(c.id());
        channels.extend(c.channels.iter().map(|ch| bytes_to_hex_32(&ch.id.0)));
    }
    if ours {
        db::spawn_bound(ingest_list());
    }
    walk_channels(channels).await;
}

async fn run() {
    RERUN.store(false, Ordering::SeqCst);
    sweep().await;
    IN_FLIGHT.store(false, Ordering::SeqCst);
    if RERUN.swap(false, Ordering::SeqCst) && !db::session_stopped() {
        IN_FLIGHT.store(true, Ordering::SeqCst);
        db::spawn_bound(rerun());
    }
}

async fn sweep() {
    db::spawn_bound(ingest_list());
    let _ = db::community::purge_expired_pending_invites();
    let Ok(ids) = db::community::list_community_ids() else {
        return;
    };
    let last = db::events::get_all_chats_last_messages()
        .await
        .unwrap_or_default();
    let activity = |cid: &str| {
        last.get(cid)
            .and_then(|v| v.first().map(|m| m.at))
            .unwrap_or(0)
    };

    let session = db::current_session();
    let mut held: Vec<CommunityId> = Vec::new();
    let mut targets: Vec<(PaintTarget, u64)> = Vec::new();
    for id in ids {
        let Ok(Some(c)) = db::community::load_community_v2(&id) else {
            continue;
        };
        VectorCore.register_v2_chats(&c, &session).await;
        if c.dissolved {
            continue;
        }
        held.push(CommunityId(id.0));
        for ch in &c.channels {
            let hex = bytes_to_hex_32(&ch.id.0);
            let at = activity(&hex);
            let since = (at > 0).then(|| {
                (at / 1000)
                    .saturating_sub(SINCE_SLACK_SECS)
                    .max(vector_core::history_gaps::proven(&hex, c.channel_secret(ch).1 .0).unwrap_or(0))
            });
            targets.push((
                PaintTarget {
                    community_id: CommunityId(id.0),
                    channel_hex: hex,
                    since,
                },
                at,
            ));
        }
    }
    super::emit("communities_changed", ());
    let on_screen = focus_or_last();
    targets.sort_by_key(|t| (on_screen.as_deref() != Some(t.0.channel_hex.as_str()), std::cmp::Reverse(t.1)));
    let channels: Vec<String> = targets.iter().map(|(t, _)| t.channel_hex.clone()).collect();
    vector_core::community::cache::after_foreground().await;
    volley::paint_all(targets.into_iter().map(|(t, _)| t).collect()).await;
    for id in &held {
        realtime::enqueue_follow(id);
    }
    walk_channels(channels).await;
    if let Some(client) = vector_core::state::nostr_client() {
        realtime::force_refresh_subscription(&client).await;
    }
}

/// Memberships joined or left on another device.
async fn ingest_list() {
    use vector_core::community::v2::service as v2;
    let Some(client) = vector_core::state::nostr_client() else {
        return;
    };
    let bootstrap: Vec<String> = client
        .relays()
        .await
        .keys()
        .map(|r| r.to_string())
        .collect();
    let transport = LiveTransport::with_timeout(Duration::from_secs(12));
    let Ok(outcome) = v2::sync_community_list(&transport, &bootstrap).await else {
        return;
    };
    let session = db::current_session();
    for c in outcome.joined.iter().chain(&outcome.keyed) {
        VectorCore.register_v2_chats(c, &session).await;
        realtime::enqueue_follow(c.id());
    }
    if !outcome.joined.is_empty() || !outcome.removed.is_empty() || !outcome.keyed.is_empty() {
        super::emit("communities_changed", ());
    }
    realtime::refresh_subscription(&client).await;
}

// ── Lifecycle and layout ────────────────────────────────────────────────────

fn channel_ids(community_id: &str) -> Vec<String> {
    load(community_id)
        .map(|c| {
            c.channels
                .iter()
                .map(|ch| bytes_to_hex_32(&ch.id.0))
                .collect()
        })
        .unwrap_or_default()
}

async fn reregister(community_id: &str) {
    if let Ok(c) = load(community_id) {
        VectorCore
            .register_v2_chats(&c, &db::current_session())
            .await;
    }
    super::emit("communities_changed", ());
}

/// A new channel with another's settings and permission rules, under its own name.
pub async fn duplicate_channel(community_id: String, channel_id: String, name: String) -> Result<String, String> {
    db::scoped_result(async move {
        let id = VectorCore
            .duplicate_channel(&community_id, &channel_id, name.trim())
            .await
            .map_err(|e| e.to_string());
        super::emit("communities_changed", ());
        id
    })
    .await
}

/// The new channel's id.
pub async fn create_channel(
    community_id: String,
    name: String,
    private: bool,
    category_id: Option<String>,
    voice: bool,
) -> Result<String, String> {
    db::scoped_result(async move {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(crate::t::community_channel_needs_name().into());
        }
        let community = load(&community_id)?;
        let transport = LiveTransport::with_timeout(Duration::from_secs(20));
        let category = category_id.as_deref().map(id32).transpose()?;
        let channel_id = vector_core::community::v2::service::create_channel_in(
            &transport, &community, &name, private, category,
        )
        .await?;
        let hex = bytes_to_hex_32(&channel_id.0);
        if voice {
            VectorCore
                .edit_channel_details(&community_id, &hex, &name, None, "voice")
                .await
                .map_err(|e| e.to_string())?;
        }
        reregister(&community_id).await;
        Ok(hex)
    })
    .await
}

pub async fn create_category(community_id: String, name: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .create_category(&community_id, name.trim())
            .await
            .map_err(|e| e.to_string())?;
        reregister(&community_id).await;
        Ok(())
    })
    .await
}

async fn teardown_local(id: &str, channels: &[String], relays: &[String]) {
    let _ = db::community::delete_community_retain_keys(id);
    if let Some(client) = vector_core::state::nostr_client() {
        realtime::refresh_subscription(&client).await;
    }
    STATE
        .lock()
        .await
        .chats
        .retain(|c| !channels.contains(&c.id));
    for ch in channels {
        let _ = db::chats::delete_chat(ch);
    }
    vector_core::community::transport::prune_unneeded_community_relays(relays).await;
}

/// Leave as a member, or dissolve it as its owner.
pub async fn leave_or_delete(community_id: String, owner: bool) -> Result<(), String> {
    db::scoped(async move {
        let channels = channel_ids(&community_id);
        let relays = load(&community_id).map(|c| c.relays).unwrap_or_default();
        if owner {
            if is_held(&community_id)
                && !db::community::get_community_dissolved(&community_id).unwrap_or(false)
            {
                VectorCore
                    .dissolve_community(&community_id)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        } else {
            VectorCore
                .leave_community_now(&community_id)
                .await
                .map_err(|e| e.to_string())?;
        }
        teardown_local(&community_id, &channels, &relays).await;
        super::rail::forget(community_id.clone()).await;
        super::emit("communities_changed", ());
        Ok(())
    })
    .await
}

/// Every channel read to its newest message, muted ones too: unmuting one later shows only
/// what arrived since.
pub async fn mark_read(community_id: String) {
    for ch in channel_ids(&community_id) {
        super::messaging::mark_caught_up(ch.clone()).await;
        STATE.lock().await.unread_clear(&ch);
    }
    vector_core::emit_event("unread_counts_stale", &json!({ "chats": [] }));
}

/// A new single-channel Community on the account's relays: its id and its channel's.
pub async fn create_community(name: String) -> Result<(String, String), String> {
    db::scoped_result(async move {
        let relays: Vec<String> = vector_core::state::active_trusted_relays()
            .await
            .iter()
            .map(|s| s.to_string())
            .collect();
        if relays.is_empty() {
            return Err(crate::t::community_no_relays().into());
        }
        let session = db::current_session();
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        let community = vector_core::community::v2::service::create_community_on_roles_v2(
            &transport,
            name.trim(),
            relays,
            None,
        )
        .await?;
        let channel_id = community
            .channels
            .first()
            .map(|ch| bytes_to_hex_32(&ch.id.0))
            .ok_or("created community has no channel")?; // i18n-exempt: developer error
        VectorCore.register_v2_chats(&community, &session).await;
        if let Some(client) = vector_core::state::nostr_client() {
            realtime::refresh_subscription(&client).await;
        }
        super::emit("communities_changed", ());
        Ok((bytes_to_hex_32(&community.id().0), channel_id))
    })
    .await
}

/// A shareable link anyone can join by.
pub async fn create_public_invite(
    community_id: String,
    label: Option<String>,
) -> Result<String, String> {
    db::scoped(async move {
        VectorCore
            .create_public_invite(&community_id, None, label)
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

pub struct InviteLinks {
    pub mine: Vec<db::community::PublicInviteRecord>,
    /// Anyone's link keeps the Community joinable, not only ours.
    pub public: bool,
    /// Other creators and how many live links each holds.
    pub others: Vec<(String, usize)>,
}

pub async fn invite_links(community_id: String) -> InviteLinks {
    db::scoped(async move {
        let mine = db::community::list_public_invites(&community_id).unwrap_or_default();
        let public = db::community::get_community_invite_registry(&community_id)
            .map(|r| !r.is_empty())
            .unwrap_or(!mine.is_empty());
        let me = vector_core::my_public_key().map(|k| k.to_hex());
        let others = db::community::get_invite_link_sets(&community_id)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.locators.is_empty() && Some(&s.creator_hex) != me.as_ref())
            .filter_map(|s| {
                Some((
                    PublicKey::from_hex(&s.creator_hex).ok()?.to_bech32().ok()?,
                    s.locators.len(),
                ))
            })
            .collect();
        InviteLinks {
            mine,
            public,
            others,
        }
    })
    .await
}

/// Whether this account's links changed on its other devices.
pub async fn sync_invites(community_id: String) -> bool {
    db::scoped(async move { VectorCore.sync_public_invites(&community_id).await.unwrap_or(false) }).await
}

pub async fn revoke_invite(community_id: String, token: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .revoke_public_invite(&community_id, &token)
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

/// Who can't be invited: the banned (as npubs).
pub fn banned(community_id: &str) -> Vec<String> {
    VectorCore
        .get_community_banned(community_id)
        .into_iter()
        .map(|h| {
            PublicKey::from_hex(&h)
                .ok()
                .and_then(|pk| pk.to_bech32().ok())
                .unwrap_or(h)
        })
        .collect()
}

pub async fn invite(community_id: String, npub: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .invite_to_community(&community_id, &npub)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
    .await
}

/// Invites parked for consent, newest first.
pub async fn pending_invites() -> Vec<crate::data::RawInvite> {
    db::scoped(async move {
        db::community::list_pending_invites()
            .unwrap_or_default()
            .into_iter()
            .map(|i| crate::data::RawInvite {
                community_id: i.community_id,
                bundle_json: i.bundle_json,
                inviter_npub: i.inviter_npub,
                received_at: i.received_at,
                sent_at: i.sent_at,
                ends_at: i.ends_at,
            })
            .collect()
    })
    .await
}

/// Deletes invites past their end; the list already hides them.
pub async fn purge_expired_invites() {
    db::scoped(async move {
        let _ = db::community::purge_expired_pending_invites();
    })
    .await
}

pub async fn accept_invite(community_id: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .accept_pending_invite(&community_id)
            .await
            .map_err(|e| e.to_string())?;
        super::emit("communities_changed", ());
        Ok(())
    })
    .await
}

pub async fn decline_invite(community_id: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .decline_community_invite(&community_id)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
    .await
}

#[derive(Clone, Debug)]
pub struct InvitePreview {
    pub community_id: String,
    pub name: String,
    pub description: String,
    /// The logo as a local file, when it has one that loads.
    pub icon: Option<String>,
}

/// What an invite link leads to, read off its bundle (or our copy, once joined).
pub async fn preview_invite(url: String) -> Result<InvitePreview, String> {
    db::scoped(async move {
        vector_core::community::v2::invite::parse_invite_link(&url).map_err(|e| e.to_string())?;
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        let bundle =
            vector_core::community::v2::service::fetch_public_bundle_for_preview(&transport, &url).await?;
        let community_id = bundle.community_id.clone();
        let logo = |c: &CommunityV2| c.icon.as_ref().map(|i| i.to_community_image());
        if let Ok(local) = load(&community_id) {
            let icon = match logo(&local) {
                Some(img) => super::images::community_image(&img, false).await.ok(),
                None => None,
            };
            return Ok(InvitePreview {
                community_id,
                name: crate::kit::one_line(&local.name).into_owned(),
                description: local.description.clone().unwrap_or_default(),
                icon,
            });
        }
        let folded =
            vector_core::community::v2::service::preview_bundle(&transport, &bundle).await?;
        let icon = match logo(&folded) {
            Some(img) => super::images::community_image(&img, false).await.ok(),
            None => None,
        };
        Ok(InvitePreview {
            community_id,
            name: crate::kit::one_line(&folded.name).into_owned(),
            description: folded.description.clone().unwrap_or_default(),
            icon,
        })
    })
    .await
}

/// Joins by link: the Community's id.
pub async fn join_by_link(url: String) -> Result<String, String> {
    db::scoped(async move {
        let joined = VectorCore
            .join_community(&url)
            .await
            .map_err(|e| e.to_string())?;
        let id = joined
            .get("community_id")
            .or_else(|| joined.get("id"))
            .and_then(Value::as_str)
            .ok_or("join returned no community id")? // i18n-exempt: developer error
            .to_string();
        if let Ok(c) = load(&id) {
            VectorCore
                .register_v2_chats(&c, &db::current_session())
                .await;
        }
        super::emit("communities_changed", ());
        Ok(id)
    })
    .await
}

/// What this account may do here: `get_community_capabilities`' flags.
pub fn capabilities(community_id: &str) -> std::collections::HashSet<String> {
    VectorCore
        .community_capabilities(community_id)
        .ok()
        .and_then(|v| v.as_object().cloned())
        .map(|o| {
            o.into_iter()
                .filter(|(_, v)| v.as_bool() == Some(true))
                .map(|(k, _)| k)
                .collect()
        })
        .unwrap_or_default()
}

pub async fn edit_metadata(
    community_id: String,
    name: Option<String>,
    description: Option<String>,
) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .edit_community_metadata(&community_id, name.as_deref(), description.as_deref())
            .await
            .map_err(|e| e.to_string())?;
        super::emit("communities_changed", ());
        Ok(())
    })
    .await
}

pub async fn set_voice_relays(
    community_id: String,
    relays: Vec<String>,
) -> Result<Vec<String>, String> {
    db::scoped(async move {
        VectorCore
            .set_voice_relays(&community_id, &relays)
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

/// Send a community's Join/Leave lines to a chat channel, or `None` to turn them off.
pub async fn set_system_channel(community_id: String, channel_id: Option<String>) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .set_system_channel(&community_id, channel_id.as_deref())
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

/// Choose the channel new members open first, or `None` for the default.
pub async fn set_landing_channel(community_id: String, channel_id: Option<String>) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .set_landing_channel(&community_id, channel_id.as_deref())
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

/// Whether each new relay can hold the Community, and what would make the move worse.
pub async fn check_relays(
    community_id: String,
    relays: Vec<String>,
) -> Result<Vec<vector_core::community::v2::service::RelayCheck>, String> {
    db::scoped(async move {
        VectorCore
            .check_community_relays(&community_id, &relays)
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

/// Hand the Community and its history to `relays`, then announce it: the moved list and its gaps.
pub async fn move_relays(
    community_id: String,
    relays: Vec<String>,
) -> Result<(Vec<String>, Vec<String>), String> {
    db::scoped(async move {
        let moved = VectorCore
            .move_community_relays(&community_id, &relays)
            .await
            .map_err(|e| e.to_string())?;
        super::emit("communities_changed", ());
        Ok((moved.relays, moved.warnings))
    })
    .await
}

/// Call off the relay move running for the Community. `false` once it was announced.
pub fn cancel_relay_move(community_id: &str) -> bool {
    VectorCore.cancel_community_relay_move(community_id)
}

pub async fn set_banned(
    community_id: String,
    npubs: Vec<String>,
    banned: bool,
) -> Result<(), String> {
    db::scoped(async move {
        let refs: Vec<&str> = npubs.iter().map(String::as_str).collect();
        VectorCore
            .set_members_banned(&community_id, &refs, banned)
            .await
            .map_err(|e| e.to_string())?;
        if banned {
            VectorCore::invalidate_raid_report(&community_id);
        }
        // A ban hides messages retroactively, which the incremental unread cache can't derive.
        for ch in load(&community_id)
            .ok()
            .map(|c| {
                c.channels
                    .iter()
                    .map(|ch| bytes_to_hex_32(&ch.id.0))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
        {
            let count = db::events::unread_count_for_chat(&ch).await.unwrap_or(0);
            let mut state = STATE.lock().await;
            if state.unread_seeded {
                state.unread_set(&ch, count);
            }
        }
        if db::session_is_live() {
            if let Some(client) = vector_core::state::nostr_client() {
                realtime::refresh_subscription(&client).await;
            }
        }
        super::emit("community_refreshed", community_id);
        Ok(())
    })
    .await
}

/// `get_community_audit_log`: newest first, as JSON the Audit Log reads.
pub async fn audit_log(community_id: String) -> Result<serde_json::Value, String> {
    db::scoped(async move {
        let log = VectorCore
            .community_audit_log(&community_id)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_value(log).map_err(|e| e.to_string())
    })
    .await
}

/// The Sync Report's two reads, each failing alone: the control fold and the epoch walk.
pub async fn sync_report(community_id: String) -> (Result<Value, String>, Result<Value, String>) {
    db::scoped(async move {
        let c = match load(&community_id) {
            Ok(c) => c,
            Err(e) => return (Err(e.clone()), Err(e)),
        };
        let transport = vector_core::community::transport::LiveTransport::with_timeout(std::time::Duration::from_secs(12));
        let (control, mut epoch, probe) = tokio::join!(
            vector_core::community::v2::service::debug_control_report(&c),
            vector_core::community::v2::service::explain_epoch_state(&transport, &c),
            vector_core::community::v2::service::probe_base_rekey_addresses(&transport, &c),
        );
        if let Ok(Value::Object(o)) = &mut epoch {
            o.insert("addresses".into(), probe.unwrap_or_else(|e| serde_json::json!({ "error": e })));
        }
        (control, epoch)
    })
    .await
}

/// `get_community_roles_view`: everything the role editor needs, read locally.
pub fn roles_view(community_id: &str) -> Result<serde_json::Value, String> {
    VectorCore
        .community_roles_view(community_id)
        .map_err(|e| e.to_string())
}

/// What one save of the role editor publishes: the dragged order, then the open role.
pub struct RoleSave {
    pub order: Option<Vec<String>>,
    pub everyone: Option<String>,
    pub role: Option<RoleWrite>,
}

pub struct RoleWrite {
    pub id: Option<String>,
    pub name: String,
    pub color: u32,
    pub permissions: String,
    pub channel_id: Option<String>,
    pub display: bool,
    pub mentionable: bool,
}

/// Publishes `save`; returns the role to reopen (a role created here, by its new id).
pub async fn save_roles(community_id: String, save: RoleSave) -> Result<Option<String>, String> {
    db::scoped(async move {
        let id = community_id.as_str();
        if let Some(order) = save.order {
            VectorCore
                .reorder_roles(id, &order)
                .await
                .map_err(|e| e.to_string())?;
        }
        if let Some(perms) = save.everyone {
            VectorCore
                .set_everyone_permissions(id, &perms)
                .await
                .map_err(|e| e.to_string())?;
        }
        let Some(r) = save.role else { return Ok(None) };
        let role_id = match r.id {
            Some(role_id) => {
                VectorCore
                    .edit_role_shown(
                        id,
                        &role_id,
                        &r.name,
                        r.color,
                        &r.permissions,
                        r.channel_id.as_deref(),
                        Some(r.display),
                        Some(r.mentionable),
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                role_id
            }
            None => {
                let role_id = VectorCore
                    .create_role(
                        id,
                        &r.name,
                        r.color,
                        &r.permissions,
                        r.channel_id.as_deref(),
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                // Creation takes no flags: a role made shown or mentionable gets them right after.
                if r.display || r.mentionable {
                    VectorCore
                        .edit_role_shown(
                            id,
                            &role_id,
                            &r.name,
                            r.color,
                            &r.permissions,
                            r.channel_id.as_deref(),
                            Some(r.display),
                            Some(r.mentionable),
                        )
                        .await
                        .map_err(|e| e.to_string())?;
                }
                role_id
            }
        };
        super::emit("community_refreshed", community_id.clone());
        Ok(Some(role_id))
    })
    .await
}

pub async fn delete_role(community_id: String, role_id: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .delete_role(&community_id, &role_id)
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

pub async fn activate_roles(community_id: String, everyone: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .activate_roles_v2(&community_id, &everyone)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
    .await
}

/// Give a role to `add` and take it from `remove`, each member's whole set rewritten; returns
/// the first failure, having tried them all.
pub async fn set_role_holders(
    community_id: String,
    role_id: String,
    held: Vec<(String, Vec<String>)>,
    add: Vec<String>,
    remove: Vec<String>,
) -> Result<(), String> {
    db::scoped(async move {
        let mut first = None;
        for npub in add.iter().chain(&remove) {
            let current = held
                .iter()
                .find(|(n, _)| n == npub)
                .map(|(_, r)| r.clone())
                .unwrap_or_default();
            let next: Vec<String> = if add.contains(npub) {
                let mut v = current;
                if !v.contains(&role_id) {
                    v.push(role_id.clone());
                }
                v
            } else {
                current.into_iter().filter(|r| *r != role_id).collect()
            };
            if let Err(e) = VectorCore.set_member_roles(&community_id, npub, next).await {
                first.get_or_insert(e.to_string());
            }
        }
        super::emit("community_refreshed", community_id.clone());
        first.map_or(Ok(()), Err)
    })
    .await
}

/// `setMemberRole`: give (`on`) or take one role, the member's set re-read right before the
/// write since a Grant replaces it whole.
pub async fn set_member_role(community_id: String, npub: String, role_id: String, on: bool) -> Result<(), String> {
    db::scoped(async move {
        let view = roles_view(&community_id)?;
        let mut held: Vec<String> = view["roles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r["holders"].as_array().is_some_and(|h| h.iter().any(|x| x.as_str() == Some(npub.as_str()))))
            .filter_map(|r| r["role_id"].as_str().map(String::from))
            .collect();
        held.retain(|r| *r != role_id);
        if on {
            held.push(role_id);
        }
        VectorCore.set_member_roles(&community_id, &npub, held).await.map_err(|e| e.to_string())?;
        super::emit("community_refreshed", community_id);
        Ok(())
    })
    .await
}

/// `get_channel_send_denied`: which of `npubs` can't send in the channel.
pub fn send_denied(community_id: &str, channel_id: &str, npubs: &[String]) -> std::collections::HashSet<String> {
    VectorCore.channel_send_denied(community_id, channel_id, npubs).unwrap_or_default().into_iter().collect()
}

/// `get_channel_react_denied`: which of `npubs` can't react in the channel.
pub fn react_denied(community_id: &str, channel_id: &str, npubs: &[String]) -> std::collections::HashSet<String> {
    VectorCore.channel_react_denied(community_id, channel_id, npubs).unwrap_or_default().into_iter().collect()
}

/// `get_community_timeouts`: npub → { from, until }.
pub fn timeouts(community_id: &str) -> serde_json::Value {
    VectorCore.community_timeouts(community_id).unwrap_or_default()
}

/// Time a member out for `seconds` (at most 28 days); 0 lifts it.
pub async fn timeout(community_id: String, npub: String, seconds: u64) -> Result<(), String> {
    db::scoped(async move { VectorCore.timeout_member(&community_id, &npub, seconds).await.map_err(|e| e.to_string()) }).await
}

/// A cooperative kick: they can rejoin with a new invite.
pub async fn kick(community_id: String, npub: String) -> Result<(), String> {
    db::scoped(async move { VectorCore.kick_member(&community_id, &npub).await.map_err(|e| e.to_string()) }).await
}

/// `get_community_nicknames`: npub → nickname.
pub fn nicknames(community_id: &str) -> std::collections::HashMap<String, String> {
    VectorCore
        .community_nicknames(community_id)
        .ok()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Sets `npub`'s nickname in a community; "" clears it.
pub async fn set_nickname(
    community_id: String,
    npub: String,
    nickname: String,
) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .set_community_nickname(&community_id, &npub, &nickname)
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

async fn refresh_if_live() {
    if db::session_is_live() {
        if let Some(client) = vector_core::state::nostr_client() {
            realtime::refresh_subscription(&client).await;
        }
    }
}

pub fn moderation_intel(community_id: &str) -> Result<Value, String> {
    VectorCore
        .community_moderation_intel(community_id)
        .map_err(|e| e.to_string())
}

/// `(detected, suspects)` for the menu's raid pip.
pub fn check_raid(community_id: &str) -> (bool, usize) {
    let v = VectorCore
        .check_community_raid(community_id)
        .unwrap_or(Value::Null);
    (
        v["detected"].as_bool().unwrap_or(false),
        v["suspects"].as_u64().unwrap_or(0) as usize,
    )
}

/// Re-founds onto `retain`, reporting `(done, total)` of the kick sweep.
pub async fn refound(
    community_id: String,
    retain: Vec<String>,
    progress: impl Fn(usize, usize) + Sync,
) -> Result<Value, String> {
    db::scoped(async move {
        let refs: Vec<&str> = retain.iter().map(String::as_str).collect();
        let summary = VectorCore
            .purge_and_refound(&community_id, &refs, &progress)
            .await
            .map_err(|e| e.to_string())?;
        VectorCore::invalidate_raid_report(&community_id);
        refresh_if_live().await;
        super::emit("community_refreshed", community_id);
        Ok(summary)
    })
    .await
}

pub async fn revoke_all_invites(community_id: String) -> Result<(usize, usize), String> {
    db::scoped(async move {
        let out = VectorCore
            .revoke_all_public_invites(&community_id)
            .await
            .map_err(|e| e.to_string())?;
        refresh_if_live().await;
        Ok(out)
    })
    .await
}

pub fn policy_presets() -> Result<Value, String> {
    VectorCore.policy_presets().map_err(|e| e.to_string())
}

pub fn policies(community_id: &str) -> Result<Value, String> {
    VectorCore
        .list_community_policies(community_id)
        .map_err(|e| e.to_string())
}

pub fn preview_policy(community_id: &str, bytes: &str) -> Result<Value, String> {
    VectorCore
        .preview_community_policy(community_id, bytes)
        .map_err(|e| e.to_string())
}

pub fn set_policy(
    community_id: &str,
    policy_id: &str,
    bytes: &str,
    enabled: bool,
) -> Result<Value, String> {
    VectorCore
        .set_community_policy(community_id, policy_id, bytes, enabled)
        .map_err(|e| e.to_string())
}

pub fn delete_policy(community_id: &str, policy_id: &str) -> Result<(), String> {
    VectorCore
        .delete_community_policy(community_id, policy_id)
        .map_err(|e| e.to_string())
}

/// A joined community's logo or banner as a local file; None when it has none.
pub async fn image(community_id: String, banner: bool) -> Result<Option<String>, String> {
    let Some(img) = db::community::community_image(&community_id, banner)? else {
        return Ok(None);
    };
    super::images::community_image(&img, banner).await.map(Some)
}

/// Uploads `path` (cropped to `crop`) as the logo or banner and publishes it; `progress` gets percent.
pub async fn set_image(
    community_id: String,
    path: std::path::PathBuf,
    banner: bool,
    crop: Option<vector_core::image_crop::CropRect>,
    progress: impl Fn(u8) + Send + Sync + 'static,
) -> Result<(), String> {
    db::scoped(async move {
        let session = db::current_session();
        let community = load(&community_id)?;
        #[cfg(not(target_family = "wasm"))]
        let raw = tokio::fs::read(&path).await;
        #[cfg(target_family = "wasm")]
        let raw = std::fs::read(&path);
        let raw = raw.map_err(|e| format!("read image: {e}"))?; // i18n-exempt: developer error
        if vector_core::svg::looks_like_svg(&raw) {
            return Err(vector_core::community::SVG_REFUSED.into());
        }
        let (bytes, ext) = vector_core::rt::spawn_blocking(move || {
            crate::backend::upload::prepared(raw, banner, crop)
        })
        .await
        .map_err(|e| e.to_string())??;
        let hash = vector_core::crypto::sha256_hex(&bytes);
        let params = vector_core::crypto::generate_encryption_params();
        let encrypted = vector_core::crypto::encrypt_data(&bytes, &params)?;
        let signer = vector_core::signer::active_signer().map_err(|e| format!("signer: {e}"))?; // i18n-exempt: developer error
        let servers = vector_core::state::get_blossom_servers();
        if servers.is_empty() {
            return Err(crate::t::community_no_media_servers().into());
        }
        let on: vector_core::blossom::ProgressCallback = std::sync::Arc::new(move |pct, _| {
            progress(pct.unwrap_or(0));
            Ok(())
        });
        let url = vector_core::blossom::upload_blob_with_progress_and_failover(
            signer,
            servers,
            std::sync::Arc::new(encrypted),
            Some("application/octet-stream"),
            true,
            on,
            None,
            None,
            None,
        )
        .await?
        .url;
        super::images::precache(&url, &bytes, banner);
        let mut extra = serde_json::Map::new();
        extra.insert("ext".into(), Value::String(ext.into()));
        let img_ref = vector_core::community::v2::control::ImageRef {
            url,
            key: params.key,
            nonce: params.nonce,
            hash,
            extra,
        };
        let mut meta = community.metadata();
        if banner {
            meta.banner = Some(img_ref.clone());
        } else {
            meta.icon = Some(img_ref.clone());
        }
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        vector_core::community::v2::service::edit_community_metadata(&transport, &community, &meta)
            .await?;
        if let Some(updated) = vector_core::community::v2::service::persist_community_image(
            community.id(),
            Some(img_ref),
            banner,
        )
        .await
        {
            VectorCore.register_v2_chats(&updated, &session).await;
        }
        super::emit("community_refreshed", community_id);
        Ok(())
    })
    .await
}

pub async fn remove_image(community_id: String, banner: bool) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .remove_community_image(&community_id, banner)
            .await
            .map_err(|e| e.to_string())?;
        super::emit("community_refreshed", community_id);
        Ok(())
    })
    .await
}

pub fn hidden_banners() -> Vec<String> {
    vector_core::synced_prefs::load_hidden_banners().ids
}

pub fn set_banner_hidden(community_id: &str, hidden: bool) -> Result<Vec<String>, String> {
    let ids = vector_core::synced_prefs::set_banner_hidden(community_id, hidden)?.ids;
    super::prefs::publish_projection(vector_core::synced_prefs::Pref::Banners);
    Ok(ids)
}

/// `get_channel_permissions`: a channel's or Category's overwrites, read locally.
pub fn channel_permissions(community_id: &str, channel_id: &str) -> Result<Value, String> {
    VectorCore
        .channel_permissions_view(community_id, channel_id)
        .map_err(|e| e.to_string())
}

/// What one Save of Channel Settings publishes: the details, then the open overwrite.
pub struct ChannelSave {
    pub details: Option<ChannelDetails>,
    /// (kind, target id, allow, deny), bits as decimal strings.
    pub overwrite: Option<(String, Option<String>, String, String)>,
    /// A new Self-Destruct Timer: a Channel's own (`None` inherits, 0 forever) or a Category's.
    pub timer: Option<Option<u64>>,
    pub category: bool,
}

pub struct ChannelDetails {
    pub name: String,
    pub topic: Option<String>,
    pub view: String,
    pub category: bool,
}

pub async fn save_channel(community_id: String, channel_id: String, save: ChannelSave) -> Result<(), String> {
    db::scoped(async move {
        let (id, ch) = (community_id.as_str(), channel_id.as_str());
        if let Some(d) = save.details {
            if d.category {
                VectorCore.rename_category(id, ch, &d.name).await.map_err(|e| e.to_string())?;
            } else {
                VectorCore
                    .edit_channel_details(id, ch, &d.name, d.topic.as_deref(), &d.view)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
        if let Some(secs) = save.timer {
            let set = if save.category { VectorCore.set_category_timer(id, ch, secs).await } else { VectorCore.set_channel_timer(id, ch, secs).await };
            set.map_err(|e| e.to_string())?;
        }
        if let Some((kind, target, allow, deny)) = save.overwrite {
            VectorCore
                .set_channel_overwrite(id, ch, &kind, target.as_deref(), &allow, &deny)
                .await
                .map_err(|e| e.to_string())?;
        }
        reregister(id).await;
        Ok(())
    })
    .await
}

pub async fn set_channel_private(community_id: String, channel_id: String, private: bool) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .set_channel_private(&community_id, &channel_id, private)
            .await
            .map_err(|e| e.to_string())?;
        reregister(&community_id).await;
        Ok(())
    })
    .await
}

/// Sync a channel to `category`'s permissions, or (none) back to its own.
pub async fn set_channel_sync(community_id: String, channel_id: String, category: Option<String>) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .set_channel_sync(&community_id, &channel_id, category.as_deref())
            .await
            .map_err(|e| e.to_string())?;
        reregister(&community_id).await;
        Ok(())
    })
    .await
}

/// The primary channel anchors the community's row and history, so it can't go.
pub async fn delete_channel(community_id: String, channel_id: String) -> Result<(), String> {
    db::scoped_result(async move {
        let community = load(&community_id)?;
        let ch = ChannelId(id32(&channel_id)?);
        if community.primary_channel().is_some_and(|p| p.id.0 == ch.0) {
            return Err(crate::t::community_first_channel().to_string());
        }
        let name = community
            .channel(&ch)
            .map(|c| c.name.clone())
            .ok_or_else(|| crate::t::community_channel_not_found().to_string())?;
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        vector_core::community::v2::service::delete_channel(&transport, &community, &ch, &name).await?;
        reregister(&community_id).await;
        Ok(())
    })
    .await
}

/// Move a channel into a Category (`None`: uncategorized) at `index` among its channels.
pub async fn move_channel(community_id: String, channel_id: String, category_id: Option<String>, index: usize) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .move_channel(&community_id, &channel_id, category_id.as_deref(), index)
            .await
            .map_err(|e| e.to_string())?;
        reregister(&community_id).await;
        Ok(())
    })
    .await
}

/// Move a Category to `index` among the Categories (0 is the top).
pub async fn move_category(community_id: String, category_id: String, index: usize) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .move_category(&community_id, &category_id, index)
            .await
            .map_err(|e| e.to_string())?;
        reregister(&community_id).await;
        Ok(())
    })
    .await
}

pub async fn delete_category(community_id: String, category_id: String) -> Result<(), String> {
    db::scoped(async move {
        VectorCore
            .delete_category(&community_id, &category_id)
            .await
            .map_err(|e| e.to_string())?;
        reregister(&community_id).await;
        Ok(())
    })
    .await
}

/// `get_channel_pins`: `{pins, sealed, version}` from the locally folded head.
pub fn channel_pins(community_id: &str, channel_id: &str) -> Result<serde_json::Value, String> {
    VectorCore.get_channel_pins(community_id, channel_id).map_err(|e| e.to_string())
}

pub async fn set_pinned(community_id: String, channel_id: String, message_id: String, on: bool) -> Result<(), String> {
    db::scoped(async move {
        let res = if on {
            VectorCore.pin_community_message(&community_id, &channel_id, &message_id).await
        } else {
            VectorCore.unpin_community_message(&community_id, &channel_id, &message_id).await
        };
        res.map_err(|e| e.to_string())
    })
    .await
}

/// `fetch_pinned_attachment`: the pin's file from the proof alone, `{path, mime, name}`.
pub async fn pinned_attachment(community_id: String, channel_id: String, message_id: String) -> Result<serde_json::Value, String> {
    db::scoped(async move {
        VectorCore
            .fetch_pinned_attachment(&community_id, &channel_id, &message_id)
            .await
            .map_err(|e| e.to_string())
    })
    .await
}

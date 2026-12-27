//! Forum Channels: the feed, a post's comments, post states, follows and settings.

use std::time::Duration;

use vector_core::community::forum::{ForumSettings, PostStateChange};
use vector_core::community::transport::LiveTransport;
use vector_core::community::v2::community::CommunityV2;
use vector_core::community::{ChannelId, CommunityId};
use vector_core::db::threads::ForumPost;
use vector_core::{Message, db};

fn id32(hex: &str) -> Result<[u8; 32], String> {
    if hex.len() != 64 {
        return Err(format!("invalid id: {hex}")); // i18n-exempt: developer error
    }
    Ok(vector_core::simd::hex::hex_to_bytes_32(hex))
}

fn community_of(channel_id: &str) -> Result<(CommunityV2, ChannelId), String> {
    let community_id = db::community::community_id_for_channel(channel_id)?.ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
    let community = db::community::load_community_v2(&CommunityId(id32(&community_id)?))?.ok_or_else(|| crate::t::community_not_found().to_string())?;
    Ok((community, ChannelId(id32(channel_id)?)))
}

/// Every post this device holds in a channel, as its Forum orders them, or a text channel's
/// threads.
pub async fn posts(channel_id: String) -> Result<Vec<ForumPost>, String> {
    db::scoped(async move {
        let (community, ch) = community_of(&channel_id)?;
        let forum = community.channel(&ch).is_some_and(|c| c.view() == vector_core::community::v2::community::ChannelView::Forum);
        if forum { db::threads::forum_posts(&channel_id) } else { db::threads::channel_threads(&channel_id) }
    })
    .await
}

/// A post and the comments its readers see, oldest first; the post leads when held.
pub async fn thread(channel_id: String, post_id: String) -> Result<Vec<Message>, String> {
    db::scoped(async move {
        let mut out = Vec::new();
        if let Some((chat, post)) = db::events::get_message_by_id(&post_id).await? {
            if chat == channel_id {
                out.push(post);
            }
        }
        out.extend(db::threads::thread_messages(&channel_id, &post_id).await?);
        Ok(out)
    })
    .await
}

/// Retitle, retag, lock or reopen a post.
pub async fn set_state(channel_id: String, post_id: String, change: PostStateChange) -> Result<(), String> {
    db::scoped(async move {
        let (community, ch) = community_of(&channel_id)?;
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        vector_core::community::v2::service::set_post_state(&transport, &community, &ch, &post_id, &change).await.map(|_| ())
    })
    .await
}

/// A Forum's tags, required tag, default order and auto-lock.
pub async fn set_settings(channel_id: String, settings: ForumSettings) -> Result<(), String> {
    db::scoped(async move {
        let (community, ch) = community_of(&channel_id)?;
        let transport = LiveTransport::with_timeout(Duration::from_secs(12));
        vector_core::community::v2::service::set_forum_settings(&transport, &community, &ch, &settings).await?;
        super::emit("community_refreshed", vector_core::simd::hex::bytes_to_hex_32(&community.identity.community_id.0));
        Ok(())
    })
    .await
}

pub async fn set_follow(post_id: String, follow: Option<bool>) -> Result<(), String> {
    db::scoped(async move {
        vector_core::community::forum::set_post_follow(&post_id, follow)?;
        vector_core::emit_event("unread_counts_stale", &serde_json::json!({ "chats": [] }));
        Ok(())
    })
    .await
}

/// The post read up to its activity at `at_ms`; the channel's badge recounts.
pub async fn mark_read(channel_id: String, post_id: String, at_ms: u64) {
    db::scoped(async move {
        vector_core::community::forum::mark_post_read(&post_id, at_ms);
        vector_core::emit_event("unread_counts_stale", &serde_json::json!({ "chats": [channel_id] }));
    })
    .await
}

/// Each post's words and attachments, for the feed's previews.
pub async fn bodies(ids: Vec<String>) -> Vec<(String, crate::forum::Body)> {
    db::scoped(async move {
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if let Ok(Some((_, m))) = db::events::get_message_by_id(&id).await {
                out.push((id, crate::forum::Body::of(&m)));
            }
        }
        out
    })
    .await
}

/// One step of a Forum's walk to its first post: true once it got there.
pub async fn walk(channel_id: String) -> Result<bool, String> {
    db::scoped(async move { vector_core::VectorCore.walk_forum_history(&channel_id).await.map_err(|e| e.to_string()) }).await
}

//! Forum Channels: titled posts, their comments, post states and the Forum's settings.

use std::time::Duration;

use vector_core::community::transport::LiveTransport;
use vector_core::community::v2::community::CommunityV2;
use vector_core::community::{ChannelId, CommunityId};
use vector_core::db;

pub use vector_core::community::forum::{ForumSettings, ForumSort, ForumTag, PostStateChange};
pub use vector_core::db::threads::ForumPost;

use crate::{Channel, Message, Result, VectorError};

const SEND_TIMEOUT: Duration = Duration::from_secs(12);

impl Channel {
    fn forum_target(&self) -> Result<(CommunityV2, ChannelId)> {
        if self.is_dm() {
            return Err(VectorError::Other("a DM has no forum".into()));
        }
        let cid = db::community::community_id_for_channel(&self.id)
            .map_err(VectorError::Db)?
            .ok_or_else(|| VectorError::NotFound(format!("community channel {}", self.id)))?;
        let id = vector_core::simd::hex::hex_to_bytes_32_checked(&cid).ok_or_else(|| VectorError::Other("bad community id".into()))?;
        let community = db::community::load_community_v2(&CommunityId(id))
            .map_err(VectorError::Db)?
            .ok_or_else(|| VectorError::NotFound(format!("community {cid}")))?;
        let ch = vector_core::simd::hex::hex_to_bytes_32_checked(&self.id).ok_or_else(|| VectorError::Other("bad channel id".into()))?;
        Ok((community, ChannelId(ch)))
    }

    /// The channel's timer, as a NIP-40 tag: a post and its comments expire as the GUI's do.
    fn timer_tags(community: &CommunityV2, ch: &ChannelId, channel_hex: &str) -> Vec<nostr_sdk::prelude::Tag> {
        vector_core::self_destruct::resolve_channel_send_expiry(community, ch, channel_hex)
            .map(|exp| nostr_sdk::prelude::Tag::expiration(nostr_sdk::prelude::Timestamp::from_secs(exp)))
            .into_iter()
            .collect()
    }

    /// Start a post in this Forum: `title`, then `text`, carrying the Forum's tags by id.
    /// Returns the post's id. Refused without Send Messages, without a tag where the Forum
    /// requires one, and for a moderated tag without Manage Threads.
    pub async fn create_post(&self, title: &str, text: &str, tags: &[&str]) -> Result<String> {
        let (community, ch) = self.forum_target()?;
        let (title, text, channel) = (title.to_string(), text.to_string(), self.id.clone());
        let tags: Vec<String> = tags.iter().map(|t| t.to_string()).collect();
        db::scoped(async move {
            let transport = LiveTransport::with_timeout(SEND_TIMEOUT);
            let extra = Self::timer_tags(&community, &ch, &channel);
            let at = vector_core::clock::now_ms();
            vector_core::community::v2::service::try_send_post_at(&transport, &community, &ch, &title, &text, &tags, &[], extra, at)
                .await
                .map_err(|u| VectorError::Other(u.error))
        })
        .await
    }

    /// Comment on the post `post_id`, answering `parent` (one of its comments) or the post
    /// itself. Returns the comment's id. Takes Send Messages in Threads; a locked post takes
    /// only those who manage threads.
    pub async fn comment(&self, post_id: &str, parent: Option<&str>, text: &str) -> Result<String> {
        let (community, ch) = self.forum_target()?;
        let (post, parent, text) = (post_id.to_string(), parent.map(str::to_string), text.to_string());
        db::scoped(async move {
            let transport = LiveTransport::with_timeout(SEND_TIMEOUT);
            let at = vector_core::clock::now_ms();
            vector_core::community::v2::service::try_send_comment_at(&transport, &community, &ch, &post, parent.as_deref(), &text, &[], Vec::new(), at)
                .await
                .map_err(|u| VectorError::Other(u.error))
        })
        .await
    }

    /// Retitle, retag, lock or reopen the post `post_id`. Its author or a manager of threads
    /// edits it; only a manager locks it.
    pub async fn set_post_state(&self, post_id: &str, change: PostStateChange) -> Result<String> {
        let (community, ch) = self.forum_target()?;
        let post = post_id.to_string();
        db::scoped(async move {
            let transport = LiveTransport::with_timeout(SEND_TIMEOUT);
            vector_core::community::v2::service::set_post_state(&transport, &community, &ch, &post, &change).await.map_err(VectorError::Other)
        })
        .await
    }

    /// This Forum's tags, required tag, default order and auto-lock.
    pub fn forum_settings(&self) -> Result<ForumSettings> {
        let (community, ch) = self.forum_target()?;
        community.channel(&ch).map(|c| c.forum_settings()).ok_or_else(|| VectorError::NotFound(format!("channel {}", self.id)))
    }

    /// Set this Forum's tags, required tag, default order and auto-lock. Needs Manage Channels.
    pub async fn set_forum_settings(&self, settings: ForumSettings) -> Result<()> {
        let (community, ch) = self.forum_target()?;
        db::scoped(async move {
            let transport = LiveTransport::with_timeout(SEND_TIMEOUT);
            vector_core::community::v2::service::set_forum_settings(&transport, &community, &ch, &settings).await.map_err(VectorError::Other)
        })
        .await
    }

    /// Every post this bot holds here, as the Forum orders them, each state folded in.
    pub async fn forum_posts(&self) -> Result<Vec<ForumPost>> {
        self.forum_target()?;
        let channel = self.id.clone();
        db::scoped(async move { db::threads::forum_posts(&channel).map_err(VectorError::Other) }).await
    }

    /// The comments on `post_id` its readers see, oldest first.
    pub async fn post_comments(&self, post_id: &str) -> Result<Vec<Message>> {
        self.forum_target()?;
        let (channel, post) = (self.id.clone(), post_id.to_string());
        db::scoped(async move { db::threads::thread_messages(&channel, &post).await.map_err(VectorError::Other) }).await
    }
}

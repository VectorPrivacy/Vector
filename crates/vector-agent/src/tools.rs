use std::sync::Arc;
use tokio::sync::Mutex;
use vector_core::VectorCore;

use crate::handler::BufferedMessage;
use crate::mcp::{params, tools, ToolResult};

// ============================================================================
// Request types — each field's description goes to the model in its JSON Schema
// ============================================================================

params! {
    SendDmRequest {
        to_npub: String => "Recipient's npub (e.g. npub1abc...)",
        content: String => "Message content",
    }
    MessageIdRequest {
        message_id: String => "The message id (hex)",
    }
    SendFileRequest {
        to_npub: String => "Recipient's npub",
        file_path: String => "Absolute path to the file to send",
    }
    GetMessagesRequest {
        chat_id: String => "Chat ID (npub for DMs, group_id for groups)",
        limit: usize => "Maximum number of messages to return" = 50,
        offset: usize => "How many of the most recent messages to skip, to page back through history" = Default::default(),
    }
    NpubRequest {
        npub: String => "User's npub",
    }
    AddAccountRequest {
        nsec: Option<String> => "Optional nsec to import. OMIT to generate a fresh, random identity (preferred for test accounts — keeps secret keys out of the conversation)." = Default::default(),
    }
    SetNicknameRequest {
        npub: String => "User's npub",
        nickname: String => "Nickname to set",
    }
    SyncDmsRequest {
        since_days: Option<u64> => "Number of days to sync (e.g. 7 for last week). Omit for full history sync.",
    }
    UpdateProfileRequest {
        name: String => "Display name",
        avatar: String => "Avatar URL" = Default::default(),
        banner: String => "Banner URL" = Default::default(),
        about: String => "About/bio text" = Default::default(),
    }
    JoinCommunityRequest {
        invite_url: String => "Public invite URL (e.g. https://vectorapp.io/invite#...)",
    }
    CommunityIdRequest {
        community_id: String => "Community id (hex)",
    }
    CommunityNicknameRequest {
        community_id: String => "Community id (hex)",
        npub: String => "The member to name: yourself, or a member beneath you",
        nickname: String => "The nickname, at most 32 characters; empty clears it",
    }
    RevokePublicInviteRequest {
        community_id: String => "Community id (hex)",
        token: String => "Hex token of the invite link to revoke (from list_public_invites)",
    }
    CreateCommunityRequest {
        name: String => "Name for the new community",
    }
    CommunityMemberRequest {
        community_id: String => "Community id (hex)",
        npub: String => "The target member's npub",
    }
    EditCommunityMetadataRequest {
        community_id: String => "Community id (hex)",
        name: Option<String> => "New name (omit to leave unchanged)" = Default::default(),
        description: Option<String> => "New description (empty string clears it; omit to leave unchanged)" = Default::default(),
    }
    CreateChannelRequest {
        community_id: String => "Community id (hex)",
        name: String => "Channel name",
        private: bool => "Private channel: its own key + a channel-scoped access role. Only members granted that role can read it — grant_channel_access sends them the key. Default false (public: every member reads it)." = Default::default(),
    }
    ChannelRequest {
        community_id: String => "Community id (hex)",
        channel_id: String => "Channel id (hex)",
    }
    RenameChannelRequest {
        community_id: String => "Community id (hex)",
        channel_id: String => "Channel id (hex)",
        name: String => "New channel name",
    }
    ChannelMemberRequest {
        community_id: String => "Community id (hex)",
        channel_id: String => "Channel id (hex)",
        npub: String => "The member's npub",
    }
    SendCommunityMessageRequest {
        channel_id: String => "Channel id (the hex chat id of a Community channel)",
        content: String => "Message content",
        replied_to: Option<String> => "Optional inner id of a message to reply to" = Default::default(),
    }
    CommunityMessageRequest {
        channel_id: String => "Channel id (the hex chat id of a Community channel)",
        message_id: String => "The message id (hex)",
    }
    SyncCommunityChannelRequest {
        channel_id: String => "Channel id to sync the latest page of",
        limit: usize => "Max messages to fetch (default 20)" = 20,
    }
    XdcAppsRequest {
        chat_id: String => "Chat to look in: an npub for a DM, a channel id for a Community channel",
        scan: usize => "How many recent messages to scan (default 200)" = 200,
    }
    XdcJoinRequest {
        message_id: String => "Id of the message carrying the Mini App (from xdc_apps)",
    }
    XdcSendRequest {
        topic: String => "The session's topic (from xdc_join)",
        text: String => "The frame to broadcast, as text. Most apps speak JSON: send the JSON string.",
    }
    XdcReadRequest {
        topic: String => "The session's topic (from xdc_join)",
        wait_ms: u64 => "If nothing is buffered, wait up to this many milliseconds for something to arrive (max 30000)" = Default::default(),
    }
    XdcTopicRequest {
        topic: String => "The session's topic (from xdc_join)",
    }
}

/// A Mini App session the agent joined: a sender, and the events a pump task buffers.
struct AgentXdc {
    sender: vector_core::xdc::XdcSender,
    events: Arc<Mutex<std::collections::VecDeque<serde_json::Value>>>,
    touched: Arc<std::sync::Mutex<tokio::time::Instant>>,
    leave: Option<tokio::sync::oneshot::Sender<()>>,
    /// Which join this entry is, so an ending session only removes its own.
    generation: u64,
}

static XDC_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

const XDC_BUFFER: usize = 500;
/// Events returned by one `xdc_read`; the rest wait for the next.
const XDC_READ_BATCH: usize = 100;
/// Frame text kept per event: a tool result is read by a model, not stored.
const XDC_TEXT_CAP: usize = 8 * 1024;
/// A session nobody has read from or sent on for this long is left.
const XDC_UNTOUCHED: std::time::Duration = std::time::Duration::from_secs(15 * 60);

fn xdc_event_json(ev: vector_core::xdc::XdcEvent) -> serde_json::Value {
    use vector_core::xdc::XdcEvent;
    match ev {
        XdcEvent::Data(f) => {
            let text = f.text().map(|t| match t.char_indices().nth(XDC_TEXT_CAP) {
                Some((cut, _)) => format!("{}…[{} more bytes]", &t[..cut], t.len() - cut),
                None => t.to_string(),
            });
            serde_json::json!({
                "type": "data",
                "from": f.from.npub,
                "verified": f.verified_sender().is_some(),
                "bytes": if text.is_none() { Some(f.payload.len()) } else { None },
                "text": text,
            })
        }
        XdcEvent::PeerJoined(p) => serde_json::json!({ "type": "joined", "npub": p.npub }),
        XdcEvent::PeerLeft(p) => serde_json::json!({ "type": "left", "npub": p.npub }),
        XdcEvent::Lagged => serde_json::json!({ "type": "lagged" }),
    }
}

// ============================================================================
// VectorAgent — MCP server with all tools
// ============================================================================

#[derive(Clone)]
pub struct VectorAgent {
    core: VectorCore,
    message_buffer: Arc<Mutex<Vec<BufferedMessage>>>,
    xdc: Arc<Mutex<std::collections::HashMap<String, AgentXdc>>>,
}

impl VectorAgent {
    /// The `limit` messages before the newest `skip`, oldest first.
    async fn recent_messages(&self, chat_id: &str, limit: usize, skip: usize) -> Vec<vector_core::Message> {
        let all = self.core.get_messages(chat_id, usize::MAX, 0).await;
        let end = all.len().saturating_sub(skip);
        all[end.saturating_sub(limit)..end].to_vec()
    }
}

impl VectorAgent {
    pub fn new(core: VectorCore, message_buffer: Arc<Mutex<Vec<BufferedMessage>>>) -> Self {
        Self {
            core,
            message_buffer,
            xdc: Arc::default(),
        }
    }

    // === Identity ===

    async fn my_npub(&self) -> ToolResult {
        match self.core.my_npub() {
            Some(npub) => Ok(npub),
            None => Err("Not logged in".into()),
        }
    }

    // === Accounts (multi-account, GUI-parity) ===

    /// Re-attach the background DM listener to the CURRENT session, writing into the shared buffer
    /// that `get_new_messages` drains. Called after a swap once the new client is connected; the
    /// prior listener ended when `swap_session` shut its client down.
    fn respawn_listener(&self) {
        let buffer = self.message_buffer.clone();
        vector_core::db::spawn_bound(async move {
            let handler = Arc::new(crate::handler::AgentEventHandler::with_buffer(buffer));
            if let Err(e) = VectorCore.listen(handler).await {
                eprintln!("[vector-agent] re-listen error: {}", e);
            }
        });
    }

    async fn list_accounts(&self) -> ToolResult {
        let current = self.core.my_npub();
        match vector_core::db::get_accounts() {
            Ok(accts) => {
                let list: Vec<_> = accts.into_iter().map(|npub| {
                    let active = current.as_deref() == Some(npub.as_str());
                    serde_json::json!({ "npub": npub, "active": active })
                }).collect();
                let json = serde_json::to_string_pretty(&list).unwrap_or_else(|_| "[]".into());
                Ok(json)
            }
            Err(e) => Err(e),
        }
    }

    async fn current_account(&self) -> ToolResult {
        match self.core.my_npub() {
            Some(npub) => Ok(npub),
            None => Err("No active account".into()),
        }
    }

    async fn add_account(&self, req: AddAccountRequest) -> ToolResult {
        let nsec = match req.nsec.as_deref() {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => match self.core.generate_nsec() {
                Ok(n) => n,
                Err(e) => return Err(e.to_string()),
            },
        };
        self.core.swap_session().await;
        { self.message_buffer.lock().await.clear(); }
        match self.core.login(&nsec, None).await {
            Ok(res) => {
                self.respawn_listener();
                Ok(format!("Added and switched to {}", res.npub))
            }
            Err(e) => Err(e.to_string()),
        }
    }

    async fn swap_account(&self, req: NpubRequest) -> ToolResult {
        let accts = vector_core::db::get_accounts().unwrap_or_default();
        if !accts.iter().any(|a| a == &req.npub) {
            return Err(format!("No local account {}. Use list_accounts or add_account first.", req.npub));
        }
        if self.core.my_npub().as_deref() == Some(req.npub.as_str()) {
            return Ok(format!("Already active: {}", req.npub));
        }
        self.core.swap_session().await;
        // Open the target account's store to read its stored key, then bind it via the normal login path.
        if let Err(e) = vector_core::db::set_current_account(req.npub.clone()) {
            return Err(e);
        }
        if let Err(e) = vector_core::db::init_database(&req.npub) {
            return Err(e);
        }
        let nsec = match vector_core::db::get_pkey() {
            Ok(Some(n)) => n,
            Ok(None) => return Err("That account has no stored key (encrypted or external signer) — can't swap to it headlessly.".into()),
            Err(e) => return Err(e),
        };
        { self.message_buffer.lock().await.clear(); }
        match self.core.login(&nsec, None).await {
            Ok(res) => {
                self.respawn_listener();
                Ok(format!("Switched to {}", res.npub))
            }
            Err(e) => Err(e.to_string()),
        }
    }

    // === Messaging ===

    async fn send_dm(&self, req: SendDmRequest) -> ToolResult {
        match self.core.send_dm(&req.to_npub, &req.content).await {
            Ok(sent) => Ok(match sent.event_id {
                Some(id) => format!("DM sent to {} (message id {id})", &req.to_npub[..20.min(req.to_npub.len())]),
                None => format!("DM sent to {}", &req.to_npub[..20.min(req.to_npub.len())]),
            }),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn delete_dm(&self, req: MessageIdRequest) -> ToolResult {
        match self.core.delete_dm(&req.message_id).await {
            Ok(outcome) => Ok(serde_json::to_string_pretty(&outcome).unwrap_or_default()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn send_file(&self, req: SendFileRequest) -> ToolResult {
        match self.core.send_file(&req.to_npub, &req.file_path).await {
            Ok(_) => Ok(format!("File sent to {}", &req.to_npub[..20.min(req.to_npub.len())])),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn get_messages(&self, req: GetMessagesRequest) -> ToolResult {
        let msgs = self.recent_messages(&req.chat_id, req.limit, req.offset).await;
        let json = serde_json::to_string_pretty(&msgs).unwrap_or_else(|_| "[]".into());
        Ok(json)
    }

    async fn get_new_messages(&self) -> ToolResult {
        let messages: Vec<BufferedMessage> = {
            let mut buf = self.message_buffer.lock().await;
            buf.drain(..).collect()
        };
        let count = messages.len();
        let json = serde_json::to_string_pretty(&messages).unwrap_or_else(|_| "[]".into());
        Ok(if count == 0 { "No new messages".into() } else { json })
    }

    async fn list_chats(&self) -> ToolResult {
        let chats = self.core.get_chats().await;
        let json = serde_json::to_string_pretty(&chats).unwrap_or_else(|_| "[]".into());
        Ok(json)
    }

    async fn sync_dms(&self, req: SyncDmsRequest) -> ToolResult {
        // Signals the sync opens still reach joined Mini App sessions; messages are history.
        match self.core.sync_dms(req.since_days, &vector_core::LiveOnly::signals(&crate::handler::XdcSignalSink)).await {
            Ok((events, new)) => Ok(format!("DM sync complete: {} events processed, {} new messages", events, new)),
            Err(e) => Err(e.to_string()),
        }
    }

    // === Profiles ===

    async fn get_profile(&self, req: NpubRequest) -> ToolResult {
        match self.core.get_profile(&req.npub).await {
            Some(profile) => {
                let json = serde_json::to_string_pretty(&profile).unwrap_or_else(|_| "{}".into());
                Ok(json)
            }
            None => Err("Profile not found in cache. Use load_profile to fetch from relays.".into()),
        }
    }

    async fn load_profile(&self, req: NpubRequest) -> ToolResult {
        if self.core.load_profile(&req.npub).await {
            match self.core.get_profile(&req.npub).await {
                Some(profile) => {
                    let json = serde_json::to_string_pretty(&profile).unwrap_or_else(|_| "{}".into());
                    Ok(json)
                }
                None => Ok("Profile fetched but not cached".into()),
            }
        } else {
            Err("Failed to fetch profile from relays".into())
        }
    }

    async fn update_profile(&self, req: UpdateProfileRequest) -> ToolResult {
        if self.core.update_profile(&req.name, &req.avatar, &req.banner, &req.about).await {
            Ok("Profile updated".into())
        } else {
            Err("Failed to update profile".into())
        }
    }

    async fn block_user(&self, req: NpubRequest) -> ToolResult {
        if self.core.block_user(&req.npub).await {
            Ok(format!("Blocked {}", &req.npub[..20.min(req.npub.len())]))
        } else {
            Err("Failed to block user".into())
        }
    }

    async fn unblock_user(&self, req: NpubRequest) -> ToolResult {
        if self.core.unblock_user(&req.npub).await {
            Ok(format!("Unblocked {}", &req.npub[..20.min(req.npub.len())]))
        } else {
            Err("Failed to unblock user".into())
        }
    }

    async fn set_nickname(&self, req: SetNicknameRequest) -> ToolResult {
        if self.core.set_nickname(&req.npub, &req.nickname).await {
            Ok(format!("Nickname set to '{}'", req.nickname))
        } else {
            Err("Failed to set nickname".into())
        }
    }

    async fn get_blocked_users(&self) -> ToolResult {
        let blocked = self.core.get_blocked_users().await;
        let json = serde_json::to_string_pretty(&blocked).unwrap_or_else(|_| "[]".into());
        Ok(json)
    }

    // === Communities ===

    async fn list_communities(&self) -> ToolResult {
        let communities = self.core.list_communities().await;
        let json = serde_json::to_string_pretty(&communities).unwrap_or_else(|_| "[]".into());
        Ok(json)
    }

    async fn create_community(&self, req: CreateCommunityRequest) -> ToolResult {
        match self.core.create_community_v2(&req.name).await {
            Ok(summary) => Ok(serde_json::to_string_pretty(&summary).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    // === Channels (CORD-03) ===

    async fn create_channel(&self, req: CreateChannelRequest) -> ToolResult {
        match self.core.create_channel(&req.community_id, &req.name, req.private).await {
            Ok(id) => Ok(id),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn rename_channel(&self, req: RenameChannelRequest) -> ToolResult {
        match self.core.rename_channel(&req.community_id, &req.channel_id, &req.name).await {
            Ok(()) => Ok("renamed".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn delete_channel(&self, req: ChannelRequest) -> ToolResult {
        match self.core.delete_channel(&req.community_id, &req.channel_id).await {
            Ok(()) => Ok("deleted".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn grant_channel_access(&self, req: ChannelMemberRequest) -> ToolResult {
        match self.core.grant_channel_access(&req.community_id, &req.channel_id, &req.npub).await {
            Ok(()) => Ok("granted + key vended".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn revoke_channel_access(&self, req: ChannelMemberRequest) -> ToolResult {
        match self.core.revoke_channel_access(&req.community_id, &req.channel_id, &req.npub).await {
            Ok(()) => Ok("revoked + channel rekeyed".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn channel_access(&self, req: ChannelRequest) -> ToolResult {
        match self.core.channel_access(&req.community_id, &req.channel_id) {
            Ok(v) => Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn create_public_invite(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.create_public_invite(&req.community_id, None, None).await {
            Ok(url) => Ok(url),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn send_private_invite(&self, req: CommunityMemberRequest) -> ToolResult {
        match self.core.invite_to_community(&req.community_id, &req.npub).await {
            Ok(v) => Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn list_public_invites(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.list_public_invites(&req.community_id) {
            Ok(records) => Ok(serde_json::to_string_pretty(&records).unwrap_or_else(|_| "[]".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn revoke_public_invite(&self, req: RevokePublicInviteRequest) -> ToolResult {
        match self.core.revoke_public_invite(&req.community_id, &req.token).await {
            Ok(()) => Ok("Revoked.".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn join_community(&self, req: JoinCommunityRequest) -> ToolResult {
        match self.core.join_community(&req.invite_url).await {
            Ok(summary) => Ok(serde_json::to_string_pretty(&summary).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn list_pending_invites(&self) -> ToolResult {
        match self.core.list_pending_invites() {
            Ok(list) => Ok(serde_json::to_string_pretty(&list).unwrap_or_else(|_| "[]".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn accept_pending_invite(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.accept_pending_invite(&req.community_id).await {
            Ok(summary) => Ok(serde_json::to_string_pretty(&summary).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn send_community_message(&self, req: SendCommunityMessageRequest) -> ToolResult {
        match self.core.send_community_message(&req.channel_id, &req.content, req.replied_to.as_deref()).await {
            Ok(id) => Ok(format!("Sent (message id {id})")),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn delete_community_message(&self, req: CommunityMessageRequest) -> ToolResult {
        match self.core.delete_community_message_in(&req.channel_id, &req.message_id).await {
            Ok(()) => Ok(format!("Deleted {}", req.message_id)),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn repair_community_roster(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.repair_community_roster(&req.community_id).await {
            Ok(v) => Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn explain_epoch_state(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.explain_epoch_state(&req.community_id).await {
            Ok(v) => Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn sync_communities(&self) -> ToolResult {
        match self.core.sync_communities().await {
            Ok(warnings) => {
                let mut msg = String::from("Communities synced (list refreshed, key rotations followed)");
                if !warnings.is_empty() {
                    msg.push_str("\n⚠ warnings:");
                    for w in &warnings {
                        msg.push_str(&format!("\n  - {w}"));
                    }
                }
                Ok(msg)
            }
            Err(e) => Err(e.to_string()),
        }
    }

    async fn sync_community_channel(&self, req: SyncCommunityChannelRequest) -> ToolResult {
        match self.core.sync_community_channel(&req.channel_id, req.limit).await {
            Ok((n, warnings)) => {
                // Surface non-fatal warnings (catch-up / control-fold / read-cut-resume errors) so the agent
                // is never blind to "the sync ran but a re-founding couldn't be resumed."
                let mut msg = format!("Synced: {n} new message(s)");
                if !warnings.is_empty() {
                    msg.push_str("\n⚠ warnings:");
                    for w in &warnings {
                        msg.push_str(&format!("\n  - {w}"));
                    }
                }
                Ok(msg)
            }
            Err(e) => Err(e.to_string()),
        }
    }

    async fn get_community_members(&self, req: CommunityIdRequest) -> ToolResult {
        let members = self.core.get_community_members(&req.community_id).await;
        Ok(serde_json::to_string_pretty(&members).unwrap_or_else(|_| "[]".into()))
    }

    async fn get_community_nicknames(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.community_nicknames(&req.community_id) {
            Ok(v) => Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn set_community_nickname(&self, req: CommunityNicknameRequest) -> ToolResult {
        match self.core.set_community_nickname(&req.community_id, &req.npub, &req.nickname).await {
            Ok(()) => Ok("Nickname set.".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn leave_community(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.leave_community(&req.community_id).await {
            Ok(()) => Ok("Left the community.".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn get_community_capabilities(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.community_capabilities(&req.community_id) {
            Ok(v) => Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn get_community_roles(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.community_roles(&req.community_id) {
            Ok(v) => Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn grant_community_admin(&self, req: CommunityMemberRequest) -> ToolResult {
        match self.core.grant_admin(&req.community_id, &req.npub).await {
            Ok(()) => Ok(format!("Granted @admin to {}", req.npub)),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn revoke_community_admin(&self, req: CommunityMemberRequest) -> ToolResult {
        match self.core.revoke_admin(&req.community_id, &req.npub).await {
            Ok(()) => Ok(format!("Revoked @admin from {}", req.npub)),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn kick_community_member(&self, req: CommunityMemberRequest) -> ToolResult {
        match self.core.kick_member(&req.community_id, &req.npub).await {
            Ok(()) => Ok(format!("Kicked {}", req.npub)),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn ban_community_member(&self, req: CommunityMemberRequest) -> ToolResult {
        match self.core.set_member_banned(&req.community_id, &req.npub, true).await {
            Ok(()) => Ok(format!("Banned {}", req.npub)),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn unban_community_member(&self, req: CommunityMemberRequest) -> ToolResult {
        match self.core.set_member_banned(&req.community_id, &req.npub, false).await {
            Ok(()) => Ok(format!("Unbanned {}", req.npub)),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn delete_community(&self, req: CommunityIdRequest) -> ToolResult {
        match self.core.dissolve_community(&req.community_id).await {
            Ok(()) => Ok("Community dissolved (deleted). It is permanently sealed: no new activity will be accepted.".into()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn edit_community_metadata(&self, req: EditCommunityMetadataRequest) -> ToolResult {
        match self.core.edit_community_metadata(&req.community_id, req.name.as_deref(), req.description.as_deref()).await {
            Ok(()) => Ok("Community metadata updated.".into()),
            Err(e) => Err(e.to_string()),
        }
    }
    // === Mini Apps (WebXDC) ===

    async fn xdc_apps(&self, req: XdcAppsRequest) -> ToolResult {
        let me = self.core.my_npub().unwrap_or_default();
        let msgs = self.recent_messages(&req.chat_id, req.scan, 0).await;
        let mut out = Vec::new();
        for m in msgs.iter().rev() {
            for a in m.attachments.iter().filter(|a| vector_core::xdc::is_app(a)) {
                let playing: Vec<String> = a.webxdc_topic.as_deref()
                    .and_then(|t| vector_core::db::miniapps::get_active_peer_advertisements_in(t, &req.chat_id, &me, 64).ok())
                    .unwrap_or_default()
                    .into_iter().map(|r| r.npub).collect();
                out.push(serde_json::json!({
                    "message_id": m.id, "file": a.name, "topic": a.webxdc_topic, "from_me": m.mine,
                    "joined": a.webxdc_topic.as_deref().is_some_and(vector_core::xdc::is_joined),
                    "playing": playing,
                }));
            }
        }
        Ok(serde_json::to_string_pretty(&out).unwrap_or_default())
    }

    async fn xdc_join(&self, req: XdcJoinRequest) -> ToolResult {
        let Some((chat_id, msg)) = self.core.get_message(&req.message_id).await else {
            return Err("No such message".into());
        };
        let Some(topic) = msg.attachments.iter().find(|a| vector_core::xdc::is_app(a)).and_then(|a| a.webxdc_topic.clone()) else {
            return Err("That message carries no Mini App with a realtime topic".into());
        };
        let mut session = match vector_core::xdc::join(&chat_id, &topic).await {
            Ok(s) => s,
            Err(e) => return Err(e),
        };
        let topic = session.topic().to_string();
        let events: Arc<Mutex<std::collections::VecDeque<serde_json::Value>>> = Arc::default();
        let touched = Arc::new(std::sync::Mutex::new(tokio::time::Instant::now()));
        let (leave_tx, mut leave_rx) = tokio::sync::oneshot::channel::<()>();
        // Registered before the pump starts, so a session that ends at once still cleans up after itself.
        let generation = XDC_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.xdc.lock().await.insert(topic.clone(), AgentXdc { sender: session.sender(), events: events.clone(), touched: touched.clone(), leave: Some(leave_tx), generation });
        let (xdc, t) = (self.xdc.clone(), topic.clone());
        vector_core::db::spawn_bound(async move {
            let mut idle_check = tokio::time::interval(std::time::Duration::from_secs(60));
            loop {
                tokio::select! {
                    ev = session.recv() => match ev {
                        Some(ev) => {
                            let mut b = events.lock().await;
                            if b.len() >= XDC_BUFFER {
                                b.pop_front();
                            }
                            b.push_back(xdc_event_json(ev));
                        }
                        None => break,
                    },
                    _ = &mut leave_rx => break,
                    // An agent that stops calling the tools has walked away from the game.
                    _ = idle_check.tick() => {
                        if touched.lock().unwrap().elapsed() > XDC_UNTOUCHED {
                            break;
                        }
                    }
                }
            }
            session.leave().await;
            let mut map = xdc.lock().await;
            if map.get(&t).is_some_and(|e| e.generation == generation) {
                map.remove(&t);
            }
        });
        Ok(serde_json::json!({ "topic": topic, "chat_id": chat_id, "self_addr": self.core.my_npub() }).to_string())
    }

    async fn xdc_send(&self, req: XdcSendRequest) -> ToolResult {
        let sender = self.xdc.lock().await.get(&req.topic).map(|s| {
            *s.touched.lock().unwrap() = tokio::time::Instant::now();
            s.sender.clone()
        });
        let Some(sender) = sender else {
            return Err("Not in that session; xdc_join first".into());
        };
        match sender.send(req.text.into_bytes()).await {
            Ok(()) => Ok("sent".into()),
            Err(e) => Err(e),
        }
    }

    async fn xdc_read(&self, req: XdcReadRequest) -> ToolResult {
        let events = self.xdc.lock().await.get(&req.topic).map(|s| {
            *s.touched.lock().unwrap() = tokio::time::Instant::now();
            s.events.clone()
        });
        let Some(events) = events else {
            return Err("Not in that session; xdc_join first".into());
        };
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(req.wait_ms.min(30_000));
        loop {
            let drained: Vec<serde_json::Value> = {
                let mut b = events.lock().await;
                let n = b.len().min(XDC_READ_BATCH);
                b.drain(..n).collect()
            };
            if !drained.is_empty() || tokio::time::Instant::now() >= deadline {
                return Ok(serde_json::to_string_pretty(&drained).unwrap_or_default());
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }

    async fn voice_join(&self, req: ChannelRequest) -> ToolResult {
        match vector_core::calls::voice::join(&req.community_id, &req.channel_id).await {
            Ok(s) => Ok(serde_json::to_string_pretty(&s).unwrap_or_default()),
            Err(e) => Err(e),
        }
    }

    async fn voice_leave(&self) -> ToolResult {
        vector_core::calls::voice::leave().await;
        Ok("left".into())
    }

    async fn voice_state(&self) -> ToolResult {
        let s = vector_core::calls::voice::snapshot();
        Ok(serde_json::to_string_pretty(&s).unwrap_or_default())
    }

    async fn xdc_leave(&self, req: XdcTopicRequest) -> ToolResult {
        let leave = self.xdc.lock().await.get_mut(&req.topic).and_then(|s| s.leave.take());
        match leave {
            Some(tx) => {
                let _ = tx.send(());
                Ok("left".into())
            }
            None => Err("Not in that session".into()),
        }
    }
}

tools! { VectorAgent, env!("CARGO_PKG_VERSION"), "vector-agent";
    my_npub => "Get the current user's npub (Nostr public key in bech32 format)",
    list_accounts => "List the Vector accounts this agent holds locally (each a separate npub with its own store). The active account is flagged. Use swap_account to switch between them.",
    current_account => "The npub of the currently active account.",
    add_account(AddAccountRequest) => "Add a Vector account and switch to it. With NO nsec, generates a fresh random identity (preferred for test accounts). With an nsec, imports it. Returns the new account's npub.",
    swap_account(NpubRequest) => "Switch the active account to one already held locally (by npub). Loads that account's stored key — no secret key is passed or exposed. See list_accounts for options.",
    send_dm(SendDmRequest) => "Send an encrypted direct message (NIP-17 gift-wrapped DM) to a Nostr user",
    delete_dm(MessageIdRequest) => "Delete a DM from the network. One you sent: your own copies at once, and a hide request that asks the recipient's Vector clients to drop it and delete theirs. One you received: your copy, by your own key.",
    send_file(SendFileRequest) => "Send an encrypted file attachment via DM to a Nostr user",
    get_messages(GetMessagesRequest) => "Get message history for a chat: the most recent `limit` messages (skipping the newest `offset`), in chronological order.",
    get_new_messages => "Get all new messages received since the last call. Returns and clears the incoming message buffer. Use this to poll for new DMs and group messages.",
    list_chats => "List all chats (DMs and groups) with their latest message",
    sync_dms(SyncDmsRequest) => "Sync DM history from relays using NIP-77 negentropy reconciliation. Fetches missed messages and populates chat history. Use since_days to limit scope (e.g. 7 for last week) or omit for full sync.",
    get_profile(NpubRequest) => "Get a user's profile by npub (from local cache)",
    load_profile(NpubRequest) => "Fetch a user's profile metadata from Nostr relays (updates local cache)",
    update_profile(UpdateProfileRequest) => "Update the current user's profile (name, avatar URL, banner URL, about/bio)",
    block_user(NpubRequest) => "Block a user by npub",
    unblock_user(NpubRequest) => "Unblock a user by npub",
    set_nickname(SetNicknameRequest) => "Set a local nickname for a user (only visible to you)",
    get_blocked_users => "Get all blocked user profiles",
    list_communities => "List all Vector Communities held locally (owned or joined), each with its channels and channel ids. Use a channel id as the chat_id for get_messages. `dissolved: true` means the community is permanently sealed — its history still reads, but no message or change will EVER be accepted again, so do not try to post there.",
    create_community(CreateCommunityRequest) => "Create a new Concord v2 Community (single 'general' channel) owned by this identity. The community_id self-certifies the owner, so ownership can't be forged. Returns the community + channel ids. Channels (incl. private ones) can only be managed on v2, and v1 is post-timelock — new v1 invites are refused — so this always creates v2.",
    create_channel(CreateChannelRequest) => "Create a channel in a Community (Concord v2 only). A PRIVATE channel mints its own key plus a channel-scoped access Role that IS its access list — only you can read it until you grant_channel_access to someone. A public one is readable by every member. Returns the new channel id (hex).",
    rename_channel(RenameChannelRequest) => "Rename a channel. A versioned edit of the same entity, so its id and history survive.",
    delete_channel(ChannelRequest) => "Delete (tombstone) a channel. TERMINAL — the id is never reused, and history stays readable to anyone who already holds its keys.",
    grant_channel_access(ChannelMemberRequest) => "Grant an npub read access to a PRIVATE channel: adds the channel's access role and vends them the key over a direct invite. They pick it up on their next sync — cross-client (Armada included).",
    revoke_channel_access(ChannelMemberRequest) => "Revoke an npub's read access to a PRIVATE channel: drops the access role and REKEYS the channel so the removal actually severs them. They keep whatever history they already read — a rekey protects the future, never the past.",
    channel_access(ChannelRequest) => "Who may read a private channel: its channel-scoped access roles, the members holding them, the owner, and whether WE currently hold its key (`readable`). A private channel we know of but hold no key for reads false — that is 'granted but the key hasn't arrived', not 'not a member'.",
    create_public_invite(CommunityIdRequest) => "Mint a shareable public invite link for a Community this identity owns. Returns the URL.",
    send_private_invite(CommunityMemberRequest) => "Send a PRIVATE community invite: gift-wrap the invite bundle directly to an npub over a NIP-17 DM (NOT a shareable link). The recipient parks it pending consent (accept_pending_invite). Requires the create-invite permission; a banned npub can't be re-invited.",
    list_public_invites(CommunityIdRequest) => "List the public invite links this account holds for a Community (each with its hex token, url, and expiry). Use a token with revoke_public_invite.",
    revoke_public_invite(RevokePublicInviteRequest) => "Revoke a public invite link by its hex token. Retiring the LAST active link flips the Community to Private, which re-keys (re-founds) to cut link-joined lurkers. Needs a local key when it triggers that rekey.",
    join_community(JoinCommunityRequest) => "Join a Vector Community from a public invite URL. Fetches the invite bundle, joins, and registers its channels as chats.",
    list_pending_invites => "List PRIVATE community invites received via gift-wrapped DM and parked awaiting consent (each: community_id, name, inviter_npub). Accept one with accept_pending_invite.",
    accept_pending_invite(CommunityIdRequest) => "Accept a parked PRIVATE community invite by community_id (consent-then-join for a gift-wrapped invite). Folds the latest control plane, registers channels, announces presence. See list_pending_invites.",
    send_community_message(SendCommunityMessageRequest) => "Send a text message to a Vector Community channel. Returns the message id.",
    delete_community_message(CommunityMessageRequest) => "Delete a message you sent to a Community channel: off its relays by the keys kept for it, then an in-channel delete so members' clients drop it.",
    repair_community_roster(CommunityIdRequest) => "Repair a Concord v2 Community's roster cache when it is stuck holding WRONG data: keeps what is stored but resets its provenance so the next control fold may replace it, then folds immediately. Publishes nothing and touches no keys. Use when explain_epoch_state shows a roster that disagrees with reality.",
    explain_epoch_state(CommunityIdRequest) => "Explain this account's epoch state for a Concord v2 Community: the epoch and roster it holds, what the next-epoch rekey plane offers, and why each rotation there was or was not adopted. Use it to answer 'am I stranded on an old epoch, and why' — a stranded client otherwise just sees silence, which looks identical to a quiet community. Run it from two different accounts on the same Community to compare their views. Read-only.",
    sync_communities => "Sync every Community from relays: refresh the joined list and walk each one's key rotations (re-foundings), adopting any this account missed. Run it when a Community's state looks stale — a channel that stopped reading, a member list that disagrees with another client, or after a moderation action elsewhere rotated the keys. Per-channel message fetching stays with sync_community_channel.",
    sync_community_channel(SyncCommunityChannelRequest) => "Fetch the latest page of a Community channel from relays (messages, reactions, edits, deletes, presence). Returns the count of new messages. Then use get_messages to read them.",
    get_community_members(CommunityIdRequest) => "List the observed members of a Community (people who've posted or announced a join, minus those who left or are banned). Each is {npub, last_active}.",
    get_community_nicknames(CommunityIdRequest) => "What members are called in a Community: npub → nickname, for those with one there.",
    set_community_nickname(CommunityNicknameRequest) => "Set a nickname in a Community: your own (Change Nickname), or a member's beneath you (Manage Nicknames). An empty nickname clears it.",
    leave_community(CommunityIdRequest) => "Leave a Community: announces a 'left' presence, then drops the held keys and local channels. A fresh invite is needed to rejoin.",
    get_community_capabilities(CommunityIdRequest) => "My management capabilities in a Community (manage_metadata, kick, ban, manage_roles, etc.). Use to confirm a promotion/demotion landed. Sync the channel first so the roster is current.",
    get_community_roles(CommunityIdRequest) => "The Community's roles: the owner npub and the list of admin npubs. Sync the channel first so the roster is current.",
    grant_community_admin(CommunityMemberRequest) => "Grant a member the Community @admin role. Requires manage_roles + outranking the role. Re-verified by every peer.",
    revoke_community_admin(CommunityMemberRequest) => "Revoke a member's Community @admin role.",
    kick_community_member(CommunityMemberRequest) => "Kick a member (cooperative): they self-remove but can rejoin with a fresh invite. Requires the kick permission + outranking the target.",
    ban_community_member(CommunityMemberRequest) => "Ban a member: terminal removal (no rejoin). In a PRIVATE community this also re-keys to cut their read access (needs a local key). Requires the ban permission + outranking the target.",
    unban_community_member(CommunityMemberRequest) => "Unban a member (removes them from the banlist so they may rejoin).",
    delete_community(CommunityIdRequest) => "DESTRUCTIVE, OWNER-ONLY, IRREVERSIBLE: dissolve (permanently delete) a Community. Publishes a terminal tombstone so no new messages or changes are EVER accepted by anyone (including you), and retires your own invite links. Cannot be undone. Already-sent messages aren't erased, but people can still delete their OWN past messages. Requires you to be the proven owner.",
    edit_community_metadata(EditCommunityMetadataRequest) => "Edit a Community's name and/or description (requires the manage-metadata permission). Omit a field to leave it unchanged; an empty description clears it.",
    xdc_apps(XdcAppsRequest) => "List the Mini Apps (.xdc games and tools) shared in a chat, newest first: message id, app file, its realtime topic, and who is playing now. Join one with xdc_join.",
    xdc_join(XdcJoinRequest) => "Join a Mini App's realtime session, as if you opened it: everyone in it can now exchange frames with you. Your selfAddr is your npub. Frames are the app's own protocol (usually JSON); read the app's source or watch with xdc_read to learn it. Returns the session topic.",
    xdc_send(XdcSendRequest) => "Broadcast one frame to everyone in a joined Mini App session (at most 128000 bytes). Delivery is best-effort and only reaches players online now.",
    xdc_read(XdcReadRequest) => "Read and clear (up to 100 at a time) what arrived in a joined Mini App session since the last read: frames (with the sender's npub, and verified=true when it could not have been forged in transit), players joining and leaving. Set wait_ms to wait for the next event. A session untouched for 15 minutes is left.",
    voice_join(ChannelRequest) => "Join a voice channel's call (a channel whose view is voice). Announces presence every 30 s and connects to everyone else in the call over iroh, relayed unless Direct is on. The agent has no audio: it is in the call, heard by no one and hearing nothing.",
    voice_leave => "Leave the voice call this identity is in.",
    voice_state => "The voice call this identity is in: who else is present, and which of them are connected and over which path.",
    xdc_leave(XdcTopicRequest) => "Leave a Mini App session and tell the chat.",
}

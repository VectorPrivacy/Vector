//! # Vector SDK
//!
//! Build a private-messaging bot in about a dozen lines.
//!
//! [Vector](https://vectorapp.io) is a private, encrypted messenger. This SDK lets your
//! bot send and receive messages, files, and reactions, join communities, and ride out
//! network drops — without ever touching the protocol or encryption underneath.
//!
//! ```no_run
//! use vector_sdk::VectorBot;
//!
//! #[tokio::main]
//! async fn main() -> vector_sdk::Result<()> {
//!     let bot = VectorBot::builder()
//!         .nsec("nsec1...")          // or .mnemonic("twelve words ...")
//!         .build()
//!         .await?;
//!
//!     println!("Online as {}", bot.npub());
//!
//!     // Reply to everything. The SAME handler serves DMs *and* Community channels.
//!     bot.on_message(|_bot, msg| async move {
//!         if msg.is_mine() { return; }              // ignore our own messages
//!         let _ = msg.reply(&format!("You said: {}", msg.text())).await;
//!     }).await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! That bot already handles direct messages *and* communities, reconnects after a
//! network drop, and catches up on what it missed.
//!
//! ## One API, everywhere
//!
//! Your bot sends and receives through a **`Channel`** — a direct-message chat or a
//! community channel, handled **identically**. You never branch on which it is:
//! [`bot.channel(id)`](VectorBot::channel) opens either by id, and
//! [`msg.reply(...)`](IncomingMessage::reply) answers wherever the message came from.
//!
//! ```no_run
//! # use vector_sdk::VectorBot;
//! # async fn run(bot: VectorBot, id: &str, msg_id: &str) -> vector_sdk::Result<()> {
//! let chat = bot.channel(id);            // DM or Community channel — auto-detected
//! chat.send("hi").await?;                //
//! chat.react(msg_id, "👍").await?;       // identical surface either way
//! chat.send_file("./photo.png").await?;  //
//! chat.typing().await?;                  // "typing…" indicator
//! # Ok(()) }
//! ```
//!
//! ## What a bot can do
//!
//! | You want to… | …you call |
//! | --- | --- |
//! | Send / reply / edit / delete | [`Channel::send`] · [`reply`](Channel::reply) · [`edit`](Channel::edit) · [`delete`](Channel::delete) |
//! | React (emoji or custom image) | [`Channel::react`] · [`react_custom`](Channel::react_custom) |
//! | Write custom emoji in messages (`:code:`) | [`subscribe_emoji_pack`](VectorBot::subscribe_emoji_pack) · [`emojis`](VectorBot::emojis) |
//! | Send & receive files | [`Channel::send_file`] · [`VectorBot::download_attachment`] / [`save_attachment`](VectorBot::save_attachment) |
//! | Receive messages | [`VectorBot::on_message`] |
//! | Answer typed slash commands (with a `/` picker) | [`VectorBot::command`] → [`CommandBuilder`] |
//! | Receive *everything* (joins, reactions, invites…) | [`VectorBot::on_event`] → match on [`BotEvent`] |
//! | Moderate a community | [`IncomingMessage::member`] → [`Member::kick`] · [`ban`](Member::ban) · [`timeout`](Member::timeout) · [`Channel::hide`] |
//! | Roles and permissions | [`Community::create_role`] → [`Role`] · [`Member::add_role`] · [`Channel::set_overwrite`] · [`Member::can`] |
//! | Channels and Categories | [`Community::create_channel_with`] · [`create_category`](Community::create_category) · [`Channel::set_topic`] · [`Channel::move_to`] |
//! | Pins, Nicknames, the Audit Log | [`Channel::pin`] · [`Member::set_nickname`] · [`Community::audit_log`] |
//! | Hear every change, and who made it | [`BotEvent::CommunityChange`] → [`ChangeKind`] |
//! | Create, join, preview | [`VectorBot::create_community`] · [`join`](VectorBot::join) · [`preview_link`](VectorBot::preview_link) |
//! | Manage a community | [`IncomingMessage::community`] / [`VectorBot::community`] → [`Community`] |
//! | Be invitable safely | [`builder().public()`](VectorBotBuilder::public) / [`whitelist(..)`](VectorBotBuilder::whitelist) |
//! | Manage profiles | [`fetch_profile`](VectorBot::fetch_profile) · [`update_profile`](VectorBot::update_profile) · [`block`](VectorBot::block) … |
//! | Join the Mini Apps (WebXDC games and tools) people share, on their realtime channel | `bot.xdc(..).run(..)`, `msg.xdc()` (feature `xdc`; see the `xdc` module) |
//! | Make HTTP requests over the bot's transport | [`net::build_http_client`] |
//! | Anything else | [`bot.core()`](VectorBot::core) → the full [`VectorCore`] facade |
//!
//! ## Receiving: `on_message` vs `on_event`
//!
//! [`on_message`](VectorBot::on_message) is the fast path — one async handler per
//! inbound message, DMs and Community channels alike; a slow handler won't hold up the others.
//! (For slash commands, reach for [`command`](VectorBot::command) rather than matching on
//! `msg.text()` here — see [Commands](#commands) below.)
//!
//! For everything beyond messages, [`on_event`](VectorBot::on_event) delivers the
//! full stream as a [`BotEvent`] you `match` on: `Message`, `Reaction`, `Edit`, `Delete`
//! (saying who, and whether a moderator did it), `MemberJoin`, `MemberLeave`, `Typing`,
//! `CommunityChange` (one per change to Roles, Channels, bans, Timeouts…, with who made it),
//! `Invite`, `Removed` (the bot was kicked or banned) and `Dissolved`:
//!
//! ```no_run
//! # use vector_sdk::{VectorBot, BotEvent};
//! # async fn run(bot: VectorBot) -> vector_sdk::Result<()> {
//! bot.on_event(|bot, event| async move {
//!     match event {
//!         BotEvent::Message(msg) if !msg.is_mine() => { let _ = msg.reply("hi").await; }
//!         BotEvent::MemberJoin { channel_id, npub, .. } => {
//!             let _ = bot.channel(channel_id).send(&format!("welcome {}!", &npub[..12])).await;
//!         }
//!         _ => {}
//!     }
//! }).await?;
//! # Ok(()) }
//! ```
//!
//! ## Commands
//!
//! Don't parse `msg.text()` by hand. Declare a **command** instead: give it a name, a
//! description, and typed arguments, and the SDK publishes a machine-readable manifest for
//! it. Every Vector client then renders a `/` picker listing your command, and offers a
//! typed field per argument — a dropdown for a [`choice`](CommandBuilder::choice), a member
//! picker for a [`user`](CommandBuilder::user), a number field for an [`int`](CommandBuilder::int)
//! — and validates the input *before* the invocation is ever sent. Your handler receives the
//! arguments already parsed and type-checked.
//!
//! ```no_run
//! # use vector_sdk::VectorBot;
//! # async fn run(bot: VectorBot) {
//! bot.command("weather", "Current conditions for a city")
//!     .string("city", "Which city", true)             // required free text
//!     .choice("units", "Temperature units", ["c", "f"], false) // optional dropdown
//!     .run(|ctx| async move {
//!         let city = ctx.str("city").unwrap_or_default();
//!         let units = ctx.str("units").unwrap_or("c");
//!         let _ = ctx.reply(format!("Weather in {city} in °{}…", units.to_uppercase())).await;
//!     });
//! # }
//! ```
//!
//! Argument types: [`string`](CommandBuilder::string), [`int`](CommandBuilder::int),
//! [`number`](CommandBuilder::number), [`flag`](CommandBuilder::flag) (bool),
//! [`user`](CommandBuilder::user) (an npub), and [`choice`](CommandBuilder::choice). Read them
//! back off the [`CommandCtx`] with `ctx.str/int/number/flag(name)`. A matched command runs its
//! handler and never reaches [`on_message`](VectorBot::on_message), so commands and free-form
//! chat coexist, and neither does a command the member aimed at another bot (see
//! [`is_for_another_bot`](VectorBot::is_for_another_bot)); the manifest publishes automatically once the bot starts listening. See the
//! [`slash_command_bot`](https://github.com/VectorPrivacy/Vector/blob/master/crates/vector-sdk/examples/slash_command_bot.rs)
//! example for a full bot.
//!
//! ## Communities
//!
//! When a message comes from a community, you get the sender as a member you can act on
//! directly:
//!
//! ```no_run
//! # use vector_sdk::IncomingMessage;
//! # async fn run(msg: IncomingMessage) -> vector_sdk::Result<()> {
//! if let Some(member) = msg.member() {     // the sender, as a Member of this community
//!     if !member.is_admin() {
//!         member.ban().await?;             // or .kick() / .unban() / .grant_admin()
//!     }
//! }
//! # Ok(()) }
//! ```
//!
//! ## Public vs private bots
//!
//! A bot must accept invites to be useful in communities, but a *private* bot
//! mustn't be spammable into random ones. Set the policy on the builder:
//!
//! ```no_run
//! # use vector_sdk::VectorBot;
//! # async fn run() -> vector_sdk::Result<()> {
//! VectorBot::builder().nsec("nsec1...").public().build().await?;                 // accept from anyone
//! VectorBot::builder().nsec("nsec1...").whitelist(["npub1owner…"]).build().await?; // only these accounts
//! # Ok(()) }
//! ```
//!
//! Auto-accept fires for live invites *and* for ones received while the bot was
//! offline (swept on the next connect), so a restarted bot still joins what it
//! was invited to. The default is [`InvitePolicy::Manual`] — see
//! [`pending_invites`](VectorBot::pending_invites) / [`accept_invite`](VectorBot::accept_invite).
//!
//! ## Staying connected
//!
//! If the bot loses its connection, [`on_message`](VectorBot::on_message) /
//! [`on_event`](VectorBot::on_event) reconnect on their own and catch up on what was
//! missed. Your handler fires for messages that arrive while the
//! bot is running; to read older history, use [`Channel::history`] and
//! [`Channel::sync_before`]. [`VectorBotBuilder::catch_up`] chooses whether the bot
//! catches up before going live or pages the gap itself.
//!
//! ## Identity: bring your own, or let the bot make one
//!
//! Supply a key with [`nsec`](VectorBotBuilder::nsec) / [`mnemonic`](VectorBotBuilder::mnemonic) —
//! or supply nothing, and [`build`](VectorBotBuilder::build) **creates an identity on first run and
//! persists it** (`identity.nsec`) in the bot's data directory, reusing the same one every run after.
//! So a first bot needs zero setup:
//!
//! ```no_run
//! # use vector_sdk::VectorBot;
//! # async fn run() -> vector_sdk::Result<()> {
//! let bot = VectorBot::builder().build().await?; // first run mints + stores an nsec; reused after
//! println!("online as {}", bot.npub());
//! # Ok(()) }
//! ```
//!
//! It never mints a *fresh* key per run — the identity is stable, so the bot keeps its DMs and
//! community memberships across restarts. Running several keyless bots? Give each its own
//! [`data_dir`](VectorBotBuilder::data_dir) so they get distinct identities.
//!
//! ## Single identity per process
//!
//! `vector_core` is built on process-global state, so **one [`VectorBot`] owns
//! the process's identity at a time**. Build one bot per process. (Multiple
//! identities means multiple processes — or [`VectorCore::swap_session`] to
//! switch the active account in place.)
//!
//! ## Reaching deeper
//!
//! [`VectorBot::core`] hands you the [`VectorCore`] engine underneath. A bot that needs it,
//! or one built by copying code out of Vector's app, has found something the SDK is missing:
//! the guide [Moving your bot onto the SDK](https://github.com/VectorPrivacy/Vector/blob/master/crates/vector-sdk/guides/moving-onto-the-sdk.md)
//! maps those internals onto SDK calls.
//!
//! ## Examples
//!
//! Runnable bots live in [`examples/`](https://github.com/VectorPrivacy/Vector/tree/master/crates/vector-sdk/examples):
//!
//! - **`echo_bot`**: the minimal hello-world; replies to every message.
//! - **`slash_command_bot`**: a `/command` router (`/ping`, `/roll`, `/help`…).
//! - **`ai_bot`**: an LLM chatbot with a typing indicator and threaded replies.
//! - **`community_admin_bot`**: Roles, a private category channel, `/timeout`, `/role`, `/pin`, `/audit`.
//! - **`moderation_bot`**: welcomes joiners and auto-bans on a word filter.
//! - **`whitelist_bot`**: a private bot that only joins communities it trusts.
//! - **`file_bot`** / **`save_files_bot`**: send a file / receive and decrypt one.
//! - **`xdc_tictactoe_bot`** / **`xdc_oracle_bot`**: play a shared Mini App live / be the server behind one (feature `xdc`).
//! - **`voice_whisper_bot`**: a voice assistant: writes down what's said in a call and answers out loud (feature `whisper`).
//! - **`voice_echo_bot`** / **`voice_radio_bot`**: says back what you say / plays a track in many calls (feature `voice`).
//!
//! ```sh
//! VECTOR_NSEC=nsec1... cargo run -p vector-sdk --example echo_bot
//! ```

use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;

// Curated re-exports so downstream crates can depend only on `vector_sdk`.
pub use vector_core::{
    self, Attachment, AttachmentFile, CatchUp, CoreConfig, DeleteOutcome, EditEntry, EventEmitter,
    ImageMetadata, InboundEventHandler, LoginResult, Message, NoOpEventHandler, Reaction, Result,
    SendResult, SerializableChat, SiteMetadata, SlimProfile, Status, SyncPriority, VectorCore,
    VectorError,
};

/// Custom emoji packs (NIP-30 / NIP-51) and the emoji a send can tag.
pub use vector_core::emoji_packs::{EmojiPack, PackEmoji, SendableEmoji};
pub use vector_core::presence::{Activity, Manual as PresenceStatus, St, View as PresenceView};

/// What a [`Community::contain_raid`] call actually accomplished.
pub use vector_core::community::v2::service::ContainmentReport;

/// Alias for the SDK's error type.
pub use vector_core::VectorError as Error;

/// HTTP through the bot's own transport: over Tor or I2P when the bot is, refused rather than
/// sent direct when that network is down. Use it for any request a bot makes (an LLM, an API),
/// or the request leaks the bot's address around the network it chose.
pub mod net {
    pub use vector_core::net::{build_http_client, HttpClient, HttpError, Req, Resp};
}

/// Re-exported Nostr primitives, so downstreams can depend only on `vector_sdk`.
pub mod nostr {
    pub use nostr_sdk::prelude::{FromBech32, Keys, PublicKey, SecretKey, ToBech32};
}

// Brings `PublicKey::from_bech32` / `.to_bech32()` into scope for id auto-detection + whitelist
// normalization.
use nostr_sdk::prelude::{FromBech32 as _, ToBech32 as _};

mod commands;
pub use commands::{CommandBuilder, CommandCtx, MenuRegistration, DISCOVERY_RELAYS};

pub mod forum;

mod manage;
pub use manage::{
    AuditAction, AuditEntry, AuditLog, AuditTarget, Category, CategoryInfo, ChangeKind, ChannelInfo, CommunityChange,
    InviteLink, LinkPreview, NewChannel, NewCommunity, Overwrite, Permissions, Pin, PostOptions, RelayCheck, RelayMove,
    Role, RoleInfo, RoleScope, RoleSpec,
};
/// Who an overwrite applies to: `Everyone`, a `Role(id)` or a `Member(npub)`.
pub use vector_core::community::roles::OverwriteTarget;

pub mod policy;

pub mod ui;
pub use ui::Interaction;

#[cfg(feature = "xdc")]
pub mod xdc;

#[cfg(feature = "voice")]
pub mod voice;
#[cfg(feature = "voice")]
pub use voice::{Speech, VoiceCall};
#[cfg(feature = "xdc")]
pub use xdc::{JoinWhen, Manifest, Xdc, XdcAppBuilder, XdcEvent, XdcFrame, XdcMatch, XdcPeer, XdcSender, XdcSession};

// ============================================================================
// VectorBot
// ============================================================================

/// How a bot handles inbound Community invites (gift-wrapped invite bundles). Set on the builder
/// with [`public`](VectorBotBuilder::public) / [`whitelist`](VectorBotBuilder::whitelist) /
/// [`invite_policy`](VectorBotBuilder::invite_policy).
#[derive(Clone, Debug)]
pub enum InvitePolicy {
    /// Don't auto-accept — invites are parked for manual handling via
    /// [`VectorBot::pending_invites`] / [`VectorBot::accept_invite`]. (Default.)
    Manual,
    /// A **public** bot: auto-accept Community invites from anyone.
    Public,
    /// A **private** bot: auto-accept invites *only* when the inviter's npub is in this whitelist;
    /// ignore all others. This is what keeps a bot from being spammed into random communities.
    /// Entries must be bech32 `npub1…` (the form inviters are compared as). Prefer the
    /// [`whitelist`](VectorBotBuilder::whitelist) builder, which normalizes hex → bech32 for you.
    Whitelist(Vec<String>),
}

impl InvitePolicy {
    /// Whether an invite from `inviter_npub` should be auto-accepted under this policy.
    fn accepts(&self, inviter_npub: Option<&str>) -> bool {
        match self {
            InvitePolicy::Manual => false,
            InvitePolicy::Public => true,
            InvitePolicy::Whitelist(list) => {
                inviter_npub.is_some_and(|npub| list.iter().any(|w| w == npub))
            }
        }
    }
}

/// A logged-in Vector bot: an identity connected to relays, ready to send and
/// receive. Cheap to [`Clone`] — clones share the same underlying session.
#[derive(Clone)]
pub struct VectorBot {
    core: VectorCore,
    npub: String,
    catch_up: CatchUp,
    invite_policy: Arc<InvitePolicy>,
    commands: Arc<commands::CommandRegistry>,
    #[cfg(feature = "xdc")]
    xdc: Arc<xdc::XdcRouter>,
}

impl VectorBot {
    /// A bot that was never logged in, for tests of local bookkeeping.
    #[cfg(test)]
    pub(crate) fn test_stub() -> Self {
        VectorBot {
            core: VectorCore,
            npub: String::new(),
            catch_up: CatchUp::Inline,
            invite_policy: Arc::new(InvitePolicy::Manual),
            commands: Arc::new(Default::default()),
            #[cfg(feature = "xdc")]
            xdc: Arc::new(Default::default()),
        }
    }

    /// Start building a bot. Provide a key with [`VectorBotBuilder::nsec`] (or
    /// [`mnemonic`](VectorBotBuilder::mnemonic)), then call
    /// [`build`](VectorBotBuilder::build).
    pub fn builder() -> VectorBotBuilder {
        VectorBotBuilder::default()
    }

    /// Generate a fresh random account secret key (bech32 `nsec`). Handy for
    /// spinning up a brand-new bot identity.
    pub fn generate_nsec() -> Result<String> {
        VectorCore.generate_nsec()
    }

    /// This bot's own npub (bech32).
    pub fn npub(&self) -> &str {
        &self.npub
    }

    /// The underlying [`VectorCore`] facade, for operations not surfaced
    /// ergonomically here (communities, `sync_dms`, custom rumors, etc.).
    pub fn core(&self) -> VectorCore {
        self.core
    }

    pub(crate) fn commands(&self) -> &commands::CommandRegistry {
        &self.commands
    }

    /// Whether the realtime Community subscription has REGISTERED for this
    /// session — the pollable twin of [`BotEvent::Ready`], for health checks
    /// from outside the event handler. `false` only during the brief cold-start
    /// registration (a bounded relay-connect wait), before which the bot is deaf
    /// to live community traffic.
    pub fn subscription_ready(&self) -> bool {
        vector_core::community::v2::realtime::subscription_ready()
    }

    /// This bot's invite policy (see [`InvitePolicy`]).
    pub fn invite_policy(&self) -> &InvitePolicy {
        &self.invite_policy
    }

    /// Parked Community invites awaiting a decision — each `{ community_id, name, inviter_npub }`.
    /// (Auto-accepted invites are already gone; these are the ones held under
    /// [`InvitePolicy::Manual`] or rejected by a whitelist.)
    pub fn pending_invites(&self) -> Result<Vec<serde_json::Value>> {
        self.core.list_pending_invites()
    }

    /// Accept a parked Community invite by id; core then subscribes to its channels.
    pub async fn accept_invite(&self, community_id: &str) -> Result<serde_json::Value> {
        Ok(self.core.accept_pending_invite(community_id).await?)
    }

    /// Apply the invite policy to every currently-parked invite — auto-joining the ones it allows.
    /// Called at `on_message` startup (so a restarted bot picks up invites received while it was
    /// down); also safe to call manually. No-op under [`InvitePolicy::Manual`].
    pub async fn process_pending_invites(&self) {
        if matches!(*self.invite_policy, InvitePolicy::Manual) {
            return;
        }
        let Ok(invites) = self.core.list_pending_invites() else { return };
        for inv in invites {
            let Some(cid) = inv.get("community_id").and_then(|c| c.as_str()) else { continue };
            let inviter = inv.get("inviter_npub").and_then(|n| n.as_str());
            if self.invite_policy.accepts(inviter) {
                let _ = self.accept_invite(cid).await;
            }
        }
    }

    /// Apply [`invite_policy`](Self::invite_policy) to a just-arrived invite: auto-accept it when the
    /// policy allows (and the inviter passes a whitelist), otherwise leave it parked. Invoked
    /// automatically by the `on_message` listen loop; no-op under [`InvitePolicy::Manual`]. Exposed
    /// so a custom [`listen_with`](Self::listen_with) handler can opt into the same policy.
    pub async fn apply_invite_policy(&self, community_id: &str) {
        if matches!(*self.invite_policy, InvitePolicy::Manual) {
            return;
        }
        // Resolve the inviter from the parked record (needed for the whitelist check).
        let inviter = self
            .core
            .list_pending_invites()
            .ok()
            .and_then(|invites| {
                invites.into_iter().find_map(|i| {
                    (i.get("community_id").and_then(|c| c.as_str()) == Some(community_id))
                        .then(|| i.get("inviter_npub").and_then(|n| n.as_str()).map(String::from))
                        .flatten()
                })
            });
        if self.invite_policy.accepts(inviter.as_deref()) {
            let _ = self.accept_invite(community_id).await;
        }
    }

    /// A unified messaging handle for a chat or channel, **auto-detecting** whether `id` is a DM
    /// (an `npub`, or the hex key of someone the bot already has a DM with) or a Community
    /// channel. Send and receive work the same way regardless — you never branch on the
    /// transport. Infallible; an invalid id surfaces as an error when you actually send. To start
    /// a DM with a hex key, use [`dm`](Self::dm).
    pub fn channel(&self, id: impl Into<String>) -> Channel {
        let id = id.into();
        match channel_kind_for(&id) {
            ChannelKind::Dm => Channel { core: self.core, id: dm_id(&id), kind: ChannelKind::Dm },
            kind => Channel { core: self.core, id, kind },
        }
    }

    /// An explicit DM handle for an `npub` or hex pubkey (skips auto-detection).
    pub fn dm(&self, npub: impl Into<String>) -> Channel {
        Channel { core: self.core, id: dm_id(&npub.into()), kind: ChannelKind::Dm }
    }

    /// A [`Community`] handle by its community id, for management (members, invites, roles,
    /// metadata). To *message* a community channel, use [`channel`](Self::channel) with the
    /// channel id instead.
    pub fn community(&self, community_id: impl Into<String>) -> Community {
        Community { core: self.core, id: community_id.into() }
    }

    /// Every Community this bot is a member of.
    pub async fn communities(&self) -> Vec<Community> {
        self.core
            .list_communities()
            .await
            .into_iter()
            .filter_map(|v| {
                v.get("community_id")
                    .or_else(|| v.get("id"))
                    .and_then(|i| i.as_str())
                    .map(|id| self.community(id.to_string()))
            })
            .collect()
    }

    /// Create a Community this bot owns, as [`NewCommunity`] shapes it.
    ///
    /// ```no_run
    /// # async fn f(bot: vector_sdk::VectorBot) -> vector_sdk::Result<()> {
    /// use vector_sdk::NewCommunity;
    /// let den = bot.create_community("Bot Den", NewCommunity::default().first_channel("lobby")).await?;
    /// println!("invite: {}", den.create_invite().await?);
    /// # Ok(()) }
    /// ```
    pub async fn create_community(&self, name: &str, opts: NewCommunity) -> Result<Community> {
        let summary = self.core.create_community_with(name, &opts).await?;
        let id = summary.get("community_id").and_then(|i| i.as_str()).ok_or_else(|| VectorError::Other("created community has no id".into()))?;
        Ok(self.community(id.to_string()))
    }

    /// Join a Community through a public invite link.
    pub async fn join(&self, invite_url: &str) -> Result<Community> {
        let summary = self.core.join_community(invite_url).await?;
        let id = summary
            .get("community_id")
            .or_else(|| summary.get("id"))
            .and_then(|i| i.as_str())
            .ok_or_else(|| VectorError::Other("join returned no community id".into()))?;
        Ok(self.community(id.to_string()))
    }

    /// What an invite link leads to, before joining: name, description, icon, and whether
    /// this bot is already in. Check `verified`: when false, what it shows is the link's word.
    pub async fn preview_link(&self, invite_url: &str) -> Result<LinkPreview> {
        self.core.preview_public_link(invite_url).await
    }

    // ---- receiving ----

    /// Register an async message handler and block, processing inbound DMs and
    /// file attachments until the client disconnects. The handler is invoked
    /// once per message with a clone of the bot (so it can reply) and an
    /// [`IncomingMessage`]. A slow handler won't hold up other messages.
    ///
    /// ```no_run
    /// # use vector_sdk::VectorBot;
    /// # async fn run(bot: VectorBot) -> vector_sdk::Result<()> {
    /// bot.on_message(|_bot, msg| async move {
    ///     if msg.is_mine() { return; } // ignore our own echoes
    ///     // `reply` works the same for DMs and Community channels.
    ///     let _ = msg.reply(&format!("You said: {}", msg.text())).await;
    /// }).await?;
    /// # Ok(()) }
    /// ```
    /// Resolve a message by its id, as though it had just arrived.
    ///
    /// Returns the same [`IncomingMessage`] an [`on_message`](Self::on_message)
    /// handler receives, so everything works on it unchanged: `.text()`,
    /// `.member()`, `.community()`, `.channel()`, `.hide()`, and
    /// `.message.attachments` for [`download_attachment`](Self::download_attachment).
    ///
    /// This is the resolver a moderation citation needs — a citation names a
    /// message id and nothing else. `None` means it is not here: deleted,
    /// hidden, expired, or in history this bot never synced. Ordinary, not an
    /// error, and a moderation bot that hides a message invalidates its own
    /// evidence, so quote before acting rather than after.
    pub async fn message(&self, message_id: &str) -> Option<IncomingMessage> {
        let (chat_id, message) = self.core.get_message(message_id).await?;
        Some(Self::resolved(chat_id, message))
    }

    /// Every message carrying an attachment with this content hash, newest
    /// first. `Attachment.id` IS that hash, and so is a moderation citation's
    /// `content_hash`.
    ///
    /// A list, not one answer: one blob rides many messages — a forward, a
    /// re-post, or forty accounts posting the same image, which is the case
    /// most worth seeing whole.
    pub async fn messages_with_attachment(&self, content_hash: &str) -> Vec<IncomingMessage> {
        self.core
            .get_messages_with_attachment(content_hash)
            .await
            .into_iter()
            .map(|(chat_id, m)| Self::resolved(chat_id, m))
            .collect()
    }

    /// Rebuild the delivered shape from a stored row. A community channel is one
    /// the channel->community index knows; anything else is a DM.
    fn resolved(chat_id: String, message: Message) -> IncomingMessage {
        let is_group = vector_core::db::community::community_id_for_channel(&chat_id)
            .ok()
            .flatten()
            .is_some();
        let is_file = !message.attachments.is_empty();
        IncomingMessage { chat_id, is_group, is_file, message }
    }

    pub async fn on_message<F, Fut>(&self, handler: F) -> Result<()>
    where
        F: Fn(VectorBot, IncomingMessage) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let adapter = ClosureHandler {
            bot: self.clone(),
            handler: Arc::new(handler),
        };
        self.prepare_listen(&adapter).await;
        self.core.listen_with(Arc::new(adapter), self.catch_up).await
    }

    /// Register an async handler for **every** kind of inbound event — messages, reactions/edits,
    /// deletes, member join/leave, typing, invites, and being removed — and block until disconnect.
    /// Match on [`BotEvent`]; ignore the variants you don't care about. A superset of
    /// [`on_message`](Self::on_message) (use that if you only want messages).
    ///
    /// ```no_run
    /// # use vector_sdk::{VectorBot, BotEvent};
    /// # async fn run(bot: VectorBot) -> vector_sdk::Result<()> {
    /// bot.on_event(|bot, event| async move {
    ///     match event {
    ///         BotEvent::Message(msg) if !msg.is_mine() => { let _ = msg.reply("hi").await; }
    ///         BotEvent::MemberJoin { channel_id, npub, .. } => {
    ///             let _ = bot.channel(channel_id).send(&format!("welcome {}!", &npub[..12])).await;
    ///         }
    ///         _ => {}
    ///     }
    /// }).await?;
    /// # Ok(()) }
    /// ```
    pub async fn on_event<F, Fut>(&self, handler: F) -> Result<()>
    where
        F: Fn(VectorBot, BotEvent) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let adapter = EventClosureHandler {
            bot: self.clone(),
            handler: Arc::new(handler),
        };
        self.prepare_listen(&adapter).await;
        self.core.listen_with(Arc::new(adapter), self.catch_up).await
    }

    /// [`on_event`](Self::on_event) until Ctrl-C, then disconnect cleanly. The usual way to
    /// run a bot: it reconnects and catches up on its own, and exits when asked.
    ///
    /// ```no_run
    /// # use vector_sdk::{VectorBot, BotEvent};
    /// # async fn run(bot: VectorBot) -> vector_sdk::Result<()> {
    /// bot.run(|_bot, event| async move {
    ///     if let BotEvent::Message(msg) = event {
    ///         if !msg.is_mine() { let _ = msg.reply("hi").await; }
    ///     }
    /// }).await
    /// # }
    /// ```
    pub async fn run<F, Fut>(&self, handler: F) -> Result<()>
    where
        F: Fn(VectorBot, BotEvent) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        tokio::select! {
            listened = self.on_event(handler) => listened,
            // A platform without the signal leaves the bot running: the pattern fails, the branch drops out.
            Ok(()) = tokio::signal::ctrl_c() => {
                self.logout().await;
                Ok(())
            }
        }
    }

    /// Shared listen startup: apply the invite policy to what earlier runs parked, and publish
    /// the slash-command manifest so pickers can discover it. The DM catch-up is `listen`'s own,
    /// behind a live subscription: an invite it finds reaches the policy as it's parked.
    async fn prepare_listen(&self, _handler: &dyn InboundEventHandler) {
        // A running bot heartbeats, so a crashed one reads offline on its own.
        vector_core::presence::start(vector_core::presence::Device::Bot);
        #[cfg(feature = "xdc")]
        self.xdc_router().rescan_parked(self.clone()).await;
        self.process_pending_invites().await;
        self.publish_interface_manifest().await;
    }

    /// Escape hatch: drive the receive loop with a custom
    /// [`InboundEventHandler`] for full control over every event kind. With the
    /// `xdc` feature, forward `on_webxdc_signal` / `on_community_webxdc` to
    /// [`vector_core::xdc::on_signal`], or Mini App sessions can't tell who
    /// their players are.
    pub async fn listen_with(&self, handler: Arc<dyn InboundEventHandler>) -> Result<()> {
        self.core.listen_with(handler, self.catch_up).await
    }

    /// Backfill historical DMs via NIP-77 negentropy set reconciliation.
    /// Returns `(events_processed, new_messages)`. Pass `Some(days)` to limit
    /// the window, or `None` for a full sync.
    pub async fn sync_dms(&self, since_days: Option<u64>) -> Result<(u32, u32)> {
        self.core.sync_dms(since_days, &XdcSignals(self)).await
    }

    /// Catch up every Community this bot is in — refold consensus (re-foundings / rekeys / banlist /
    /// metadata) and fetch recent messages into local state. Runs automatically inside
    /// [`on_message`](Self::on_message)/`listen` on connect and periodically for outage resilience;
    /// exposed for manual use (e.g. right after a known reconnect).
    pub async fn sync_communities(&self) -> Result<Vec<String>> {
        self.core.sync_communities().await
    }

    // ---- profiles ----

    /// Fetch a profile from relays and return the merged result. Returns `None`
    /// if nothing could be resolved.
    pub async fn fetch_profile(&self, npub: &str) -> Option<SlimProfile> {
        self.core.load_profile(npub).await;
        self.core.get_profile(npub).await
    }

    /// Read a profile already in local state without hitting the network.
    pub async fn cached_profile(&self, npub: &str) -> Option<SlimProfile> {
        self.core.get_profile(npub).await
    }

    /// Update this bot's own profile metadata (broadcasts a kind-0 event). The profile is always
    /// tagged `bot: true` so clients can badge it as a bot — that's the whole point of the SDK. If
    /// you're building a human client, use [`vector_core`]'s `update_profile` directly instead.
    pub async fn update_profile(&self, name: &str, avatar: &str, banner: &str, about: &str) -> Result<()> {
        done(self.core.update_bot_profile(name, avatar, banner, about).await, "the profile update reached no relay")
    }

    /// Set this bot's custom status line, sealed into its presence (empty clears it).
    pub async fn set_status(&self, status: &str) -> Result<()> {
        done(self.core.update_status(status).await, "presence settings are still syncing")
    }

    /// Block a user (adds them to the mute list).
    pub async fn block(&self, npub: &str) -> Result<()> {
        done(self.core.block_user(npub).await, "couldn't block them")
    }

    /// Unblock a previously blocked user.
    pub async fn unblock(&self, npub: &str) -> Result<()> {
        done(self.core.unblock_user(npub).await, "couldn't unblock them")
    }

    /// Set a local-only nickname for a user, never broadcast. A Community Nickname, which
    /// everyone there sees, is [`Member::set_nickname`].
    pub async fn set_nickname(&self, npub: &str, nickname: &str) -> Result<()> {
        done(self.core.set_nickname(npub, nickname).await, "couldn't set the nickname")
    }

    /// List all blocked users.
    pub async fn blocked_users(&self) -> Vec<SlimProfile> {
        self.core.get_blocked_users().await
    }

    // ---- custom emoji ----

    /// Equip an emoji pack by its `naddr1...`. From then on, every `:code:` in
    /// text this bot sends (messages, replies, edits, status) that names one of
    /// its emoji is tagged with the image, so every client renders it.
    ///
    /// ```no_run
    /// # async fn run(bot: vector_sdk::VectorBot) -> vector_sdk::Result<()> {
    /// bot.subscribe_emoji_pack("naddr1...").await?;
    /// for e in bot.emojis() { println!(":{}:", e.code); }
    /// bot.channel("npub1...").send("gm :wave:").await?;
    /// # Ok(()) }
    /// ```
    ///
    /// Equipped packs persist in the bot's data dir, and publish as its kind
    /// 10030 list like any Vector account's. Bots have no tier caps: equip any
    /// number of packs, and every emoji in each is usable.
    pub async fn subscribe_emoji_pack(&self, naddr: &str) -> Result<EmojiPack> {
        vector_core::emoji_packs::subscribe_pack(naddr).await.map_err(VectorError::Other)
    }

    /// Unequip an emoji pack; its codes stop resolving in what the bot sends.
    pub async fn unsubscribe_emoji_pack(&self, naddr: &str) -> Result<()> {
        vector_core::emoji_packs::unsubscribe_pack(naddr).await.map_err(VectorError::Other)
    }

    /// The packs this bot has equipped (and any it authored), from local cache.
    pub fn emoji_packs(&self) -> Result<Vec<EmojiPack>> {
        vector_core::emoji_packs::load_all_packs().map_err(VectorError::Other)
    }

    /// Every custom emoji the bot can write, named as Vector's picker names it:
    /// write `:{code}:`. A shortcode two packs use for different images
    /// numbers by image, `love~1` and `love~2`; a bare `:love:` picks `love~1`.
    pub fn emojis(&self) -> Vec<SendableEmoji> {
        vector_core::emoji_packs::sendable_emojis()
    }

    /// Re-fetch the bot's pack list and every equipped pack from relays, picking
    /// up packs equipped from another client on the same key and pack edits.
    /// Runs at startup and hourly on its own while the bot has packs equipped.
    pub async fn refresh_emoji_packs(&self) -> Result<Vec<EmojiPack>> {
        vector_core::emoji_packs::refresh_subscribed_packs().await.map_err(VectorError::Other)
    }

    // ---- attachments ----

    /// Download a received attachment and decrypt it to plaintext bytes (fetches the encrypted blob
    /// from its Blossom URL, then AES-decrypts with the attachment's embedded key + nonce). Find
    /// attachments on `msg.message.attachments`. Prefer
    /// [`download_attachment_from`](Self::download_attachment_from) when you have the message —
    /// knowing the author unlocks an extra recovery path for dead links.
    pub async fn download_attachment(&self, attachment: &Attachment) -> Result<Vec<u8>> {
        self.core.download_attachment(attachment).await
    }

    /// [`download_attachment`](Self::download_attachment) with the full source walk: the primary
    /// URL, then any mirrors the sender embedded, then the same content-address on each server the
    /// author advertises (BUD-03) — pass `msg.message.npub` as `author_npub`.
    pub async fn download_attachment_from(
        &self,
        attachment: &Attachment,
        author_npub: Option<&str>,
    ) -> Result<Vec<u8>> {
        self.core.download_attachment_from(attachment, author_npub).await
    }

    /// Download a file a member attached to a form and decrypt it, refusing anything over the
    /// size a form takes.
    ///
    /// ```no_run
    /// # async fn ex(bot: vector_sdk::VectorBot, ix: vector_sdk::ui::Interaction) {
    /// for file in ix.files("cv") {
    ///     let bytes = bot.download_file(file).await;
    /// }
    /// # }
    /// ```
    pub async fn download_file(&self, file: &crate::ui::FileRef) -> Result<Vec<u8>> {
        let cap = vector_core::components::MAX_FORM_FILE_BYTES as usize + 64;
        self.core.download_attachment_within(&file.attachment(), None, cap).await.map_err(|e| VectorError::Other(e.to_string()))
    }

    /// Upload a local image (avatar, banner, …) to Blossom and return its public URL. Unlike
    /// [`send_file`](Channel::send_file)'s encrypted attachments, this is uploaded in the clear so
    /// other clients can fetch it directly — pass the URL to [`update_profile`](Self::update_profile).
    pub async fn upload_image(&self, path: impl AsRef<std::path::Path>) -> Result<String> {
        let path = path.as_ref().to_string_lossy().into_owned();
        self.core.upload_public_image(&path).await
    }

    /// Download a received attachment and write the decrypted bytes to `path`. Returns the path.
    pub async fn save_attachment(&self, attachment: &Attachment, path: impl Into<PathBuf>) -> Result<PathBuf> {
        let path = path.into();
        let bytes = self.core.download_attachment(attachment).await?;
        std::fs::write(&path, bytes).map_err(VectorError::Io)?;
        Ok(path)
    }

    // ---- lifecycle ----

    /// Disconnect from relays and close the local database.
    pub async fn logout(&self) {
        vector_core::presence::shutdown().await;
        self.core.logout().await
    }

    // ---- presence ----

    /// Set this bot's live status: Online by default while it runs. `Invisible` hides it.
    pub fn set_presence(&self, status: PresenceStatus) -> Result<()> {
        vector_core::presence::set_status(status, None).map_err(VectorError::Other)
    }

    /// What this bot is doing, shown under its name to those it grants: a game, or a track with
    /// a live progress bar. `None` clears it.
    pub fn set_activity(&self, activity: Option<Activity>) {
        match activity {
            Some(a @ Activity::Listening { .. }) => vector_core::presence::set_listening(Some(a)),
            Some(a) => vector_core::presence::set_playing(Some(vector_core::presence::publish::Playing {
                activity: a,
                topic: None,
                app_id: "bot".into(),
            })),
            None => {
                vector_core::presence::set_playing(None);
                vector_core::presence::set_listening(None);
            }
        }
    }

    /// Let `npub` see this bot's presence. Contacts are granted once they show they run Vector;
    /// this grants now, as a person allowing a bot would.
    pub fn grant_presence(&self, npub: &str) {
        vector_core::presence::grant_now(npub);
    }

    /// Follow these people's presence live. Replaces the previous set.
    pub fn watch_presence(&self, npubs: &[&str]) {
        let all: Vec<String> = npubs.iter().map(|n| n.to_string()).collect();
        vector_core::presence::watch(Vec::new(), all);
    }

    /// Someone's presence as this bot last heard it. `Unknown` without their grant, never offline.
    pub fn presence(&self, npub: &str) -> PresenceView {
        vector_core::presence::view(npub)
    }

    /// A token that lets another process (a scrobbler, a game server) publish this bot's
    /// activities without its nsec. It never makes the bot look online.
    pub fn presence_delegate(&self) -> Result<String> {
        vector_core::presence::delegate_token().ok_or_else(|| VectorError::Other("presence isn't ready yet".into()))
    }
}

// ============================================================================
// Builder
// ============================================================================

/// Revive the bot's relays whenever its network becomes ready again, once per process.
fn spawn_ready_listener() {
    static STARTED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    if STARTED.set(()).is_err() {
        return;
    }
    // spawn-detached: relays the transport's ready event to the bot's own client.
    tokio::spawn(async {
        let mut rx = vector_core::transport::host::subscribe();
        loop {
            match rx.recv().await {
                Ok(vector_core::transport::host::TransportEvent::Ready { .. }) => {
                    vector_core::transport::cycle::cycle_all(vector_core::transport::cycle::CycleScope::Kick).await;
                }
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
            }
        }
    });
}

/// How often a running bot re-fetches its equipped packs.
const EMOJI_REFRESH: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// Keep equipped packs current for as long as the bot's account is live: edits,
/// revocations and packs equipped from another client on the same key. A bot
/// with nothing equipped makes no requests.
fn spawn_emoji_refresh() {
    vector_core::db::spawn_bound(async {
        while vector_core::db::session_is_live() {
            if vector_core::emoji_packs::load_subscriptions().is_ok_and(|s| !s.is_empty()) {
                let _ = vector_core::emoji_packs::refresh_subscribed_packs().await;
            }
            tokio::time::sleep(EMOJI_REFRESH).await;
        }
    });
}

/// Builder for a [`VectorBot`]. Created via [`VectorBot::builder`].
#[derive(Default)]
pub struct VectorBotBuilder {
    key: Option<String>,
    password: Option<String>,
    data_dir: Option<PathBuf>,
    event_emitter: Option<Box<dyn EventEmitter>>,
    invite_policy: Option<InvitePolicy>,
    #[cfg(feature = "xdc")]
    xdc_download_limit: Option<usize>,
    #[cfg(feature = "tor")]
    tor: bool,
    #[cfg(feature = "tor")]
    tor_bridges: Vec<String>,
    #[cfg(feature = "i2p")]
    i2p: Option<I2pOptions>,
    clearnet: bool,
    catch_up: Option<CatchUp>,
}

/// How a bot reaches I2P: the router it uses and what it may reach outside I2P. Requires the
/// `i2p` feature.
#[cfg(feature = "i2p")]
#[derive(Clone)]
pub struct I2pOptions {
    /// The router's SAM port on `127.0.0.1`. Default `7656`.
    pub sam_port: u16,
    /// SAM username and password, for a router that asks for them.
    pub sam_auth: Option<(String, String)>,
    /// Reach only I2P relays and servers: nothing through an outproxy.
    pub i2p_only: bool,
    /// Outproxies for everything outside I2P, tried in order. `None`: the built-in list.
    pub outproxies: Option<Vec<vector_core::transport::i2p_config::Outproxy>>,
}

#[cfg(feature = "i2p")]
impl Default for I2pOptions {
    fn default() -> Self {
        I2pOptions {
            sam_port: vector_core::transport::i2p_config::DEFAULT_SAM_PORT,
            sam_auth: None,
            i2p_only: false,
            outproxies: None,
        }
    }
}

#[cfg(feature = "i2p")]
impl I2pOptions {
    fn config(&self) -> std::result::Result<vector_core::transport::i2p_config::I2pConfig, String> {
        use vector_core::transport::{i2p_config, ExitPolicy};
        let sam_port = i2p_config::validate_port(i64::from(self.sam_port))?;
        let auth = self.sam_auth.as_ref();
        let (sam_user, sam_password) =
            i2p_config::validate_sam_auth(auth.map(|a| a.0.as_str()), auth.map(|a| a.1.as_str()))?.unzip();
        let sam_password = sam_password.map(i2p_config::SamSecret::from);
        let exit = if self.i2p_only { ExitPolicy::Off } else { ExitPolicy::Allow };
        let cfg = i2p_config::I2pConfig { sam_port, sam_user, sam_password, exit, outproxies: self.outproxies.clone() };
        i2p_config::validate_outproxy_list(&cfg.outproxy_list(), exit)?;
        Ok(cfg)
    }
}

/// Bring the bot's I2P up on its own account and wait for it, within the start budget. A router
/// that turned the bot down fails at once with its reason.
#[cfg(feature = "i2p")]
async fn start_i2p(cfg: vector_core::transport::i2p_config::I2pConfig) -> std::result::Result<(), String> {
    use vector_core::transport::{self, host, status, Kind, Op, StartCtx};
    let factory = transport::kinds::factory(Kind::I2p).ok_or_else(|| status::not_in_build(Kind::I2p).text)?;
    let owner = vector_core::db::current_session_id();
    let ctx = StartCtx { owner, started_prelogin: false, dirs: None, config: Arc::new(cfg) };
    host::activate(factory.start(ctx).await?, owner, false)?;
    let deadline = std::time::Instant::now() + transport::budget(Op::Startup, std::time::Duration::ZERO);
    loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let waited = transport::wait_ready(left.min(std::time::Duration::from_secs(2))).await;
        if waited.is_ok() {
            return Ok(());
        }
        let reason = status::reason_for(Kind::I2p);
        if left.is_zero() || reason.as_ref().is_some_and(|r| r.code.starts_with("sam_")) {
            host::deactivate(true).await;
            return Err(reason.map(|r| r.text).unwrap_or_else(|| waited.unwrap_err()));
        }
    }
}

impl VectorBotBuilder {
    /// Set the account key: an `nsec1…` secret key **or** a BIP-39 mnemonic
    /// phrase. Equivalent to [`nsec`](Self::nsec) / [`mnemonic`](Self::mnemonic).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Set the account's `nsec1…` secret key.
    pub fn nsec(self, nsec: impl Into<String>) -> Self {
        self.key(nsec)
    }

    /// Set the account from a BIP-39 mnemonic seed phrase (NIP-06).
    pub fn mnemonic(self, phrase: impl Into<String>) -> Self {
        self.key(phrase)
    }

    /// Provide the password/PIN for an encrypted-at-rest account.
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    /// Set the Community invite policy explicitly (see [`InvitePolicy`]). Defaults to
    /// [`InvitePolicy::Manual`].
    pub fn invite_policy(mut self, policy: InvitePolicy) -> Self {
        self.invite_policy = Some(policy);
        self
    }

    /// Make this a **public** bot — auto-accept Community invites from anyone.
    /// Shorthand for [`invite_policy(InvitePolicy::Public)`](Self::invite_policy).
    pub fn public(self) -> Self {
        self.invite_policy(InvitePolicy::Public)
    }

    /// The largest Mini App (`.xdc`, in bytes) the bot downloads to read its
    /// manifest, for matching handlers by app id or hash. Defaults to
    /// [`xdc::DEFAULT_DOWNLOAD_LIMIT`] (32 MiB); see [`xdc::set_download_limit`].
    #[cfg(feature = "xdc")]
    pub fn xdc_download_limit(mut self, bytes: usize) -> Self {
        self.xdc_download_limit = Some(bytes);
        self
    }

    /// Make this a **private** bot — auto-accept invites *only* from these pubkeys, ignoring all
    /// others. Accepts `npub1…` or hex; each is normalized to bech32 (un-parseable entries are
    /// dropped) so the whitelist always matches the inviter form the SDK compares against.
    /// Shorthand for [`invite_policy(InvitePolicy::Whitelist(..))`](Self::invite_policy).
    pub fn whitelist(self, npubs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let normalized = npubs
            .into_iter()
            .filter_map(|n| {
                let s = n.into();
                nostr_sdk::prelude::PublicKey::parse(&s).ok().and_then(|pk| pk.to_bech32().ok())
            })
            .collect();
        self.invite_policy(InvitePolicy::Whitelist(normalized))
    }

    /// Override the data directory (SQLite DB + per-account storage). Without it, the
    /// `VECTOR_DATA_DIR` environment variable decides, then a per-OS application directory.
    /// Give every bot on a machine its own: two sharing one share a database.
    pub fn data_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.data_dir = Some(dir.into());
        self
    }

    /// Plug in a custom [`EventEmitter`] to bridge core events into your app or
    /// logs. Optional — defaults to a no-op.
    pub fn event_emitter(mut self, emitter: Box<dyn EventEmitter>) -> Self {
        self.event_emitter = Some(emitter);
        self
    }

    /// Route **all** of this bot's traffic through embedded Tor. Requires the `tor` feature.
    ///
    /// Tor is started and bootstrapped during [`build`](Self::build) *before* the bot connects,
    /// so the bot never touches the network in the clear. Bootstrapping can take several seconds.
    #[cfg(feature = "tor")]
    pub fn tor(mut self) -> Self {
        self.tor = true;
        self
    }

    /// Like [`tor`](Self::tor), but route through the given Tor **bridges** instead of public
    /// entry relays — for networks where Tor itself is blocked. Each entry is a bridge line
    /// (e.g. `"1.2.3.4:443 <fingerprint>"`). Implies [`tor`](Self::tor).
    #[cfg(feature = "tor")]
    pub fn tor_bridges(mut self, bridges: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tor = true;
        self.tor_bridges = bridges.into_iter().map(Into::into).collect();
        self
    }

    /// Route **all** of this bot's traffic through I2P, using the router already running on this
    /// machine (i2pd, or Java I2P with its SAM bridge on) at `127.0.0.1:7656`. Relays and servers
    /// outside I2P are reached through the built-in outproxies. Requires the `i2p` feature.
    ///
    /// The bot never connects in the clear: [`build`](Self::build) waits until I2P is ready
    /// (usually under a minute) and fails with the reason when the router can't be used.
    ///
    /// ```no_run
    /// # async fn run() -> vector_sdk::Result<()> {
    /// let bot = vector_sdk::VectorBot::builder().nsec("nsec1...").i2p().build().await?;
    /// # Ok(()) }
    /// ```
    #[cfg(feature = "i2p")]
    pub fn i2p(self) -> Self {
        self.i2p_with(I2pOptions::default())
    }

    /// Like [`i2p`](Self::i2p), with another SAM port, SAM credentials, I2P-Only, or your own
    /// outproxy list. Saved as this bot's network.
    #[cfg(feature = "i2p")]
    pub fn i2p_with(mut self, opts: I2pOptions) -> Self {
        self.i2p = Some(opts);
        self
    }

    /// Connect directly (no Tor or I2P), and save that as this bot's network. Needed once for
    /// an account that was set to another network before.
    pub fn clearnet(mut self) -> Self {
        self.clearnet = true;
        self
    }

    /// Who fetches what was published while the bot was offline. [`CatchUp::Inline`], the
    /// default, folds it before going live, so the bot starts from a complete picture.
    /// [`CatchUp::External`] goes live at once and leaves the gap to the bot, which pages it
    /// with [`Channel::sync_before`].
    pub fn catch_up(mut self, mode: CatchUp) -> Self {
        self.catch_up = Some(mode);
        self
    }

    /// Initialize core, resolve the identity, log in, and connect to relays.
    ///
    /// If no key was supplied via [`nsec`](Self::nsec) / [`mnemonic`](Self::mnemonic), the bot loads
    /// — or, on first run, **creates and persists** — an identity (`identity.nsec`) in its data
    /// directory, so it keeps the same npub across restarts. An explicit key always takes precedence.
    pub async fn build(self) -> Result<VectorBot> {
        // No connection before this account's network is loaded.
        vector_core::transport::strict_boot();
        // Before any Community loads, so its address list includes this bot's interaction address.
        vector_core::components::bot::enable();
        #[cfg(feature = "tor")]
        let wants_tor = self.tor;
        #[cfg(not(feature = "tor"))]
        let wants_tor = false;
        #[cfg(feature = "i2p")]
        let wants_i2p = self.i2p.is_some();
        #[cfg(not(feature = "i2p"))]
        let wants_i2p = false;
        if [wants_tor, wants_i2p, self.clearnet].into_iter().filter(|w| *w).count() > 1 {
            return Err(VectorError::Other("Choose one transport: tor(), i2p() or clearnet().".into()));
        }
        #[cfg(feature = "i2p")]
        let i2p_config = self.i2p.as_ref().map(I2pOptions::config).transpose().map_err(VectorError::Other)?;
        let data_dir = self
            .data_dir
            .or_else(|| std::env::var_os("VECTOR_DATA_DIR").filter(|d| !d.is_empty()).map(PathBuf::from))
            .unwrap_or_else(default_data_dir);
        std::fs::create_dir_all(&data_dir).ok();

        vector_core::badges::set_bot(true);
        let core = VectorCore::init(CoreConfig {
            data_dir: data_dir.clone(),
            event_emitter: self.event_emitter,
        })?;

        // An explicit key wins; otherwise load — or, on first run, create — a persistent identity.
        let (key, fresh_identity) = match self.key {
            Some(key) => (key, None),
            None => {
                let (nsec, path, created) = load_or_create_identity(core, &data_dir)?;
                (nsec, created.then_some(path))
            }
        };

        // The network BEFORE login connects: open this account's DB, settle its network, and
        // bring it up, so login's own relay connect already rides it. An account that stored a
        // network this bot didn't ask for is never moved off it silently.
        {
            use nostr_sdk::prelude::*;
            use vector_core::transport::{self, prefs, Kind};
            let keys = if key.starts_with("nsec1") {
                Keys::new(
                    SecretKey::from_bech32(&key)
                        .map_err(|e| VectorError::Other(format!("invalid nsec: {e}")))?,
                )
            } else {
                Keys::from_mnemonic(&key, None)
                    .map_err(|e| VectorError::Other(format!("invalid mnemonic: {e}")))?
            };
            let npub = keys.public_key().to_bech32().map_err(|e| VectorError::Other(e.to_string()))?;

            vector_core::db::set_current_account(npub.clone()).map_err(VectorError::Other)?;
            vector_core::db::init_database(&npub).map_err(VectorError::Other)?;

            if self.clearnet {
                prefs::persist_kind(Kind::Clearnet).map_err(VectorError::Other)?;
                transport::set_preference(Some(Kind::Clearnet));
            } else if !wants_tor && !wants_i2p {
                if let prefs::StoredKind::Kind(k) = prefs::stored_kind() {
                    if k != Kind::Clearnet {
                        return Err(VectorError::Other(format!(
                            "This bot's account uses {}. Call .tor(), .i2p() or .clearnet().",
                            k.label()
                        )));
                    }
                }
            }

            #[cfg(feature = "tor")]
            if self.tor {
                prefs::persist_kind(Kind::Tor).map_err(VectorError::Other)?;
                transport::set_preference(Some(Kind::Tor));

                let tor_dir = vector_core::db::account_dir(&npub).map_err(VectorError::Other)?.join("tor");
                let (state_dir, cache_dir) = (tor_dir.join("state"), tor_dir.join("cache"));
                std::fs::create_dir_all(&state_dir).ok();
                std::fs::create_dir_all(&cache_dir).ok();

                vector_core::tor::TorService::start(state_dir, cache_dir, &self.tor_bridges)
                    .await
                    .map_err(VectorError::Other)?;
            }

            #[cfg(feature = "i2p")]
            if let Some(cfg) = i2p_config {
                prefs::persist_kind(Kind::I2p).map_err(VectorError::Other)?;
                prefs::persist_config(Kind::I2p, &cfg.to_json()).map_err(VectorError::Other)?;
                prefs::set_config(Kind::I2p, Arc::new(cfg.clone()));
                transport::set_preference(Some(Kind::I2p));
                start_i2p(cfg).await.map_err(VectorError::Other)?;
            }
        }

        let result = core.login(&key, self.password.as_deref()).await?;
        spawn_ready_listener();
        spawn_emoji_refresh();

        // One-time provisioning notice — the only thing the SDK writes to stderr.
        if let Some(path) = fresh_identity {
            eprintln!(
                "[vector-sdk] Created a new bot identity {} (stored at {}). \
                 Back it up — that file is the bot.",
                result.npub,
                path.display()
            );
        }

        #[cfg(feature = "xdc")]
        if let Some(bytes) = self.xdc_download_limit {
            xdc::set_download_limit(bytes);
        }

        Ok(VectorBot {
            core,
            npub: result.npub,
            catch_up: self.catch_up.unwrap_or(CatchUp::Inline),
            invite_policy: Arc::new(self.invite_policy.unwrap_or(InvitePolicy::Manual)),
            commands: Arc::new(Default::default()),
            #[cfg(feature = "xdc")]
            xdc: Arc::new(Default::default()),
        })
    }
}

// ============================================================================
// Channel — unified DM + Community messaging handle
// ============================================================================

/// Whether a [`Channel`] targets a direct message or a Community channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    /// A 1:1 direct message, addressed by the recipient's `npub`.
    Dm,
    /// A Community channel, addressed by its channel id.
    Community,
}

/// A unified handle for a chat or channel — **a DM and a Community channel behave the same**. Every
/// method routes to the right transport under the hood, so a bot author never branches on DM-vs-
/// channel. Obtained from [`VectorBot::channel`] / [`dm`](VectorBot::dm) /
/// [`community`](VectorBot::community), or [`IncomingMessage::channel`].
#[derive(Clone)]
pub struct Channel {
    core: VectorCore,
    id: String,
    kind: ChannelKind,
}

/// A durable position in a channel's history, for paging and for building your
/// own sync mechanism on top of [`Channel::history_before`] / [`Channel::sync_before`].
///
/// Ordered by `(at_ms, id)` and compared BY VALUE, so it keeps working after its
/// message is gone (deletes, moderation hides, self-destruct timers) and stays
/// unambiguous inside a same-millisecond burst.
///
/// Persist it however you like: it is serde-serializable, and its string form is
/// **wire-stable** — `"<at_ms>:<message id hex>"` — parse it back with
/// [`FromStr`](std::str::FromStr). A cursor is per-channel; store it keyed by the
/// channel id.
///
/// ```no_run
/// # use vector_sdk::Cursor;
/// # fn f(msgs: &[vector_sdk::Message]) -> Result<(), Box<dyn std::error::Error>> {
/// let cursor = Cursor::of(&msgs[0]);
/// let saved = cursor.to_string();          // "1785979414499:0bcd2059e0b8..."
/// let restored: Cursor = saved.parse()?;   // ...after a restart
/// # Ok(()) }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Cursor {
    /// Message timestamp, unix **milliseconds**.
    pub at_ms: u64,
    /// Message id (64-char hex). Tiebreak within a millisecond.
    pub id: String,
}

impl Cursor {
    /// The cursor at `message`'s position.
    pub fn of(message: &Message) -> Self {
        Self { at_ms: message.at, id: message.id.clone() }
    }
}

impl From<&Message> for Cursor {
    fn from(m: &Message) -> Self {
        Self::of(m)
    }
}

impl std::fmt::Display for Cursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.at_ms, self.id)
    }
}

impl std::str::FromStr for Cursor {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, String> {
        let (at, id) = s.split_once(':').ok_or("cursor is '<at_ms>:<message id hex>'")?;
        let at_ms: u64 = at.parse().map_err(|_| "cursor at_ms is not a number".to_string())?;
        if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("cursor id is not 64-char hex".to_string());
        }
        Ok(Self { at_ms, id: id.to_ascii_lowercase() })
    }
}

impl Channel {
    /// The id of this chat or channel — an `npub` for a DM, a channel id for a Community channel.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Whether this is a DM or a Community channel.
    pub fn kind(&self) -> ChannelKind {
        self.kind
    }

    /// `true` for a direct message.
    pub fn is_dm(&self) -> bool {
        matches!(self.kind, ChannelKind::Dm)
    }

    /// `true` for a Community channel.
    pub fn is_community(&self) -> bool {
        matches!(self.kind, ChannelKind::Community)
    }

    /// The newest `limit` messages this bot holds LOCALLY, chronological.
    ///
    /// Read-only and never touches the network: it answers from the bot's own
    /// store, which live delivery, back-fills and [`Channel::sync`] keep fed.
    /// This is how a bot reads what a `ChannelKeyed` back-fill fetched — those
    /// messages are history, not delivery, and never arrive as live events.
    /// Unit is MESSAGES ([`Channel::sync`]'s unit is events).
    pub async fn history(&self, limit: usize) -> Vec<Message> {
        self.core.get_messages_before(&self.id, None, limit).await
    }

    /// Up to `limit` messages strictly before `cursor`, chronological — the
    /// paging form of [`Channel::history`]. The cursor is compared by value, so
    /// it still works after its message was deleted. Page backwards by looping:
    /// next cursor = [`Cursor::of`] the first message of the page you just got.
    pub async fn history_before(&self, cursor: &Cursor, limit: usize) -> Vec<Message> {
        self.core.get_messages_before(&self.id, Some((cursor.at_ms, &cursor.id)), limit).await
    }

    /// Fetch ONE page of up to `max_events` events (per relay) from this
    /// Community channel's relays, ingest it locally, and return how many
    /// MESSAGES were new. `0` means the page held nothing new — the walk's
    /// natural stop — not that the channel is empty.
    ///
    /// The unit is EVENTS: reactions, edits, deletes and presence share the
    /// plane and spend the budget, so a page rarely yields `max_events` new
    /// messages. Clamped to 500; depth comes from looping with
    /// [`Channel::sync_before`], not from a bigger page. Read what landed with
    /// [`Channel::history`]. Community channels only — DM recovery is
    /// [`VectorBot::sync_dms`].
    pub async fn sync(&self, max_events: usize) -> Result<usize> {
        self.sync_page(max_events, None, None).await
    }

    /// [`Channel::sync`] for the page of events at and before `cursor` — the
    /// relay-side half of a walk-until-dry loop:
    ///
    /// ```no_run
    /// # async fn f(channel: &vector_sdk::Channel) -> Result<(), Box<dyn std::error::Error>> {
    /// let mut cursor: Option<vector_sdk::Cursor> = None;
    /// loop {
    ///     let page = match &cursor {
    ///         Some(c) => channel.history_before(c, 100).await,
    ///         None => channel.history(100).await,
    ///     };
    ///     if page.is_empty() {
    ///         let fetched = match &cursor {
    ///             Some(c) => channel.sync_before(c, 200).await?,
    ///             None => channel.sync(200).await?,
    ///         };
    ///         if fetched == 0 { break; } // relays dry too: true start of history
    ///         continue;
    ///     }
    ///     // ...process(&page)...
    ///     cursor = Some(vector_sdk::Cursor::of(&page[0]));
    /// }
    /// # Ok(()) }
    /// ```
    pub async fn sync_before(&self, cursor: &Cursor, max_events: usize) -> Result<usize> {
        // Relay filters are seconds-granular; +1 keeps the cursor's own second
        // covered (ingest dedups the overlap — duplicates are safe, skips are not).
        self.sync_page(max_events, Some(cursor.at_ms / 1000 + 1), None).await
    }

    /// [`Channel::sync`] bounded to events at or after `since_ms` (unix ms) —
    /// "pull the last N days" for time-based processors.
    pub async fn sync_since(&self, since_ms: u64, max_events: usize) -> Result<usize> {
        self.sync_page(max_events, None, Some(since_ms / 1000)).await
    }

    async fn sync_page(&self, max_events: usize, until_s: Option<u64>, since_s: Option<u64>) -> Result<usize> {
        if self.is_dm() {
            return Err(Error::Other(
                "DM history rides the DM reconcile — use bot.sync_dms(), then Channel::history reads it".into(),
            ));
        }
        self.core.sync_channel_events(&self.id, max_events, until_s, since_s).await
    }

    /// Send a text message. Returns the new message's event id.
    pub async fn send(&self, text: &str) -> Result<String> {
        match self.kind {
            ChannelKind::Dm => self
                .core
                .send_dm(&self.id, text)
                .await
                .map(|r| r.event_id.unwrap_or(r.pending_id)),
            ChannelKind::Community => self.core.send_community_message(&self.id, text, None).await,
        }
    }

    /// Send a message that deletes itself after `secs`.
    ///
    /// A NIP-40 expiry on the message itself, so relays drop it and every
    /// member's client purges it on schedule. Useful for anything that is worth
    /// saying once and not worth keeping: a bot's public moderation notice is
    /// seen by the room, then stops being a permanent monument to somebody's
    /// worst day.
    ///
    /// Community channels only, and v2 only — a DM or an older Community has no
    /// per-message expiry, and both refuse rather than quietly posting something
    /// permanent where a vanishing message was asked for.
    pub async fn send_expiring(&self, text: &str, secs: u64) -> Result<String> {
        match self.kind {
            ChannelKind::Dm => Err(Error::Other("DMs have no per-message expiry".into())),
            ChannelKind::Community => {
                self.core.send_community_message_expiring(&self.id, text, None, Some(secs)).await
            }
        }
    }

    /// Send a text message as a **threaded reply** to `replied_to` (an existing message's id).
    /// Works for DMs and Community channels. Returns the new message's event id.
    pub async fn reply(&self, replied_to: &str, text: &str) -> Result<String> {
        match self.kind {
            ChannelKind::Dm => self
                .core
                .send_dm_reply(&self.id, replied_to, text)
                .await
                .map(|r| r.event_id.unwrap_or(r.pending_id)),
            ChannelKind::Community => {
                self.core.send_community_message(&self.id, text, Some(replied_to)).await
            }
        }
    }

    /// Send a text message as [`PostOptions`] shapes it: a reply, an expiry, or the one bot a
    /// command is for. A DM takes a reply; it has no per-message expiry, and a bot address
    /// means nothing in a 1:1 chat.
    ///
    /// ```no_run
    /// # async fn f(channel: vector_sdk::Channel, msg_id: &str) -> vector_sdk::Result<()> {
    /// use vector_sdk::PostOptions;
    /// channel.post("Rules updated, see the pins", PostOptions::default().reply_to(msg_id).expires_in(3600)).await?;
    /// # Ok(()) }
    /// ```
    pub async fn post(&self, text: &str, opts: PostOptions) -> Result<String> {
        match self.kind {
            ChannelKind::Dm => self.core.post_dm(&self.id, text, &opts).await.map(|r| r.event_id.unwrap_or(r.pending_id)),
            ChannelKind::Community => self.core.post_community_message(&self.id, text, &opts).await,
        }
    }

    /// Replace one of this bot's messages in place: its text and its embeds and components
    /// (`None` removes them), with no "(edited)" mark. Only the newest version is kept.
    pub async fn update(&self, message_id: &str, text: &str, ui: Option<&ui::Components>) -> Result<()> {
        let wire = match ui.filter(|u| !u.is_empty()) {
            Some(u) => Some(ui::Wire::encode(u).map_err(Error::Other)?),
            None => None,
        };
        match self.kind {
            ChannelKind::Dm => self.core.update_dm(&self.id, message_id, text, wire.as_ref()).await.map(|_| ()),
            ChannelKind::Community => self.core.update_community_message(&self.id, message_id, text, wire.as_ref()).await,
        }
    }

    /// Send bytes held in memory as a file named `filename` (its extension sets the type),
    /// with an optional caption and reply in `opts`. A picture is compressed first (fitted to
    /// 2560px, re-encoded, its metadata stripped), and its name follows the format it became;
    /// `PostOptions::default().compress(false)` sends the bytes as they are.
    pub async fn send_bytes(&self, bytes: Vec<u8>, filename: &str, opts: PostOptions) -> Result<String> {
        match self.kind {
            ChannelKind::Dm => self.core.send_file_bytes(&self.id, bytes, filename, &opts).await.map(|r| r.event_id.unwrap_or(r.pending_id)),
            ChannelKind::Community => self.core.post_community_bytes(&self.id, bytes, filename, &opts).await,
        }
    }

    /// [`send_file`](Self::send_file) with a caption, a reply or (in a Community) an expiry.
    pub async fn send_file_with(&self, path: impl AsRef<std::path::Path>, opts: PostOptions) -> Result<String> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(VectorError::Io)?;
        let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
        self.send_bytes(bytes, &filename, opts).await
    }

    /// Withdraw this bot's `emoji` reaction to `message_id`. `Ok(false)` when it had none.
    pub async fn unreact(&self, message_id: &str, emoji: &str) -> Result<bool> {
        self.core.remove_my_reaction(message_id, emoji).await
    }

    /// React to a message with a unicode emoji (e.g. `"👍"`).
    pub async fn react(&self, message_id: &str, emoji: &str) -> Result<()> {
        match self.kind {
            ChannelKind::Dm => self.core.send_reaction(&self.id, message_id, emoji, None).await.map(|_| ()),
            ChannelKind::Community => self.core.send_community_reaction(&self.id, message_id, emoji, None).await,
        }
    }

    /// React with a custom NIP-30 pack emoji: a `:shortcode:` plus its image URL.
    pub async fn react_custom(&self, message_id: &str, shortcode_emoji: &str, image_url: &str) -> Result<()> {
        match self.kind {
            ChannelKind::Dm => self.core.send_reaction(&self.id, message_id, shortcode_emoji, Some(image_url)).await.map(|_| ()),
            ChannelKind::Community => self.core.send_community_reaction(&self.id, message_id, shortcode_emoji, Some(image_url)).await,
        }
    }

    /// Send an ephemeral typing indicator. Useful while the bot is "thinking".
    pub async fn typing(&self) -> Result<()> {
        match self.kind {
            ChannelKind::Dm => self.core.send_typing(&self.id).await,
            ChannelKind::Community => self.core.send_community_typing(&self.id).await,
        }
    }

    /// Edit a message you previously sent.
    pub async fn edit(&self, message_id: &str, new_content: &str) -> Result<()> {
        match self.kind {
            ChannelKind::Dm => self.core.edit_dm(&self.id, message_id, new_content).await.map(|_| ()),
            ChannelKind::Community => self.core.edit_community_message(&self.id, message_id, new_content).await,
        }
    }

    /// Delete a message you sent.
    pub async fn delete(&self, message_id: &str) -> Result<()> {
        match self.kind {
            ChannelKind::Dm => self.core.delete_dm(message_id).await.map(|_| ()),
            ChannelKind::Community => self.core.delete_community_message(message_id).await,
        }
    }

    /// The [`Community`] this channel belongs to — `None` for a DM, or a
    /// channel this bot has no membership for.
    ///
    /// Events carry a `channel_id` and nothing else ([`BotEvent::MemberJoin`],
    /// [`BotEvent::MemberLeave`]), so this is how a handler gets from one to
    /// the community it has to act in.
    pub fn community(&self) -> Option<Community> {
        if !matches!(self.kind, ChannelKind::Community) {
            return None;
        }
        let id = vector_core::db::community::community_id_for_channel(&self.id).ok().flatten()?;
        Some(Community { core: VectorCore, id })
    }

    /// Moderation-hide someone ELSE's message. Community channels only, and
    /// requires `MANAGE_MESSAGES` in this channel (a channel overwrite can grant
    /// or deny it) plus a strict outrank of the author.
    ///
    /// Distinct from [`delete`](Self::delete), which publishes the cooperative
    /// tombstone an AUTHOR uses on their own message. This one re-derives the
    /// actor's authority from the signed inner against the folded Roster, so
    /// peers verify the claim rather than treating it as one client's local
    /// suppression.
    ///
    /// The permission is checked before anything is published, the way every
    /// reader will judge it, so a refused hide errors instead of being dropped.
    pub async fn hide(&self, message_id: &str) -> Result<()> {
        if !matches!(self.kind, ChannelKind::Community) {
            return Err(Error::Other("moderation-hide applies to community channels, not DMs".into()));
        }
        self.core.hide_community_message(&self.id, message_id).await
    }

    /// Send a file from disk as an encrypted attachment — works for DMs and Community channels.
    /// A picture is compressed first; [`send_file_with`](Self::send_file_with) and
    /// `PostOptions::default().compress(false)` send it untouched.
    pub async fn send_file(&self, path: impl AsRef<std::path::Path>) -> Result<String> {
        self.send_file_with(path, PostOptions::default()).await
    }
}

// ============================================================================
// Inbound message handling
// ============================================================================

/// An inbound message delivered to an [`VectorBot::on_message`] handler. The same handler receives
/// both DMs and Community channel messages — use [`reply`](Self::reply) / [`channel`](Self::channel)
/// to respond uniformly without caring which it is.
#[derive(Clone, Debug)]
pub struct IncomingMessage {
    /// The chat or channel id. For a DM this is the sender's npub; for a Community message it's the
    /// channel id. Prefer [`reply`](Self::reply) / [`channel`](Self::channel) over using it directly.
    pub chat_id: String,
    /// `true` when this message arrived in a Community channel rather than a DM.
    pub is_group: bool,
    /// `true` when this message carries a file attachment.
    pub is_file: bool,
    /// The full message: content, attachments, reactions, timestamps, and the
    /// `mine` flag (true for the bot's own messages).
    pub message: Message,
}

impl IncomingMessage {
    /// The [`Channel`] this message arrived on — reply, react, or type into it uniformly,
    /// regardless of whether it's a DM or a Community channel.
    pub fn channel(&self) -> Channel {
        Channel {
            core: VectorCore,
            id: self.chat_id.clone(),
            kind: if self.is_group { ChannelKind::Community } else { ChannelKind::Dm },
        }
    }

    /// Respond as a **threaded reply** to this message — the response references it, so clients
    /// render it as a reply. Works identically for DMs and Community channels. (For a plain,
    /// non-threaded response in the same chat or channel, use `msg.channel().send(...)`.)
    pub async fn reply(&self, text: &str) -> Result<String> {
        self.channel().reply(&self.message.id, text).await
    }

    /// React to *this* message with an emoji.
    pub async fn react(&self, emoji: &str) -> Result<()> {
        self.channel().react(&self.message.id, emoji).await
    }

    /// Moderation-hide *this* message (see [`Channel::hide`]). Requires
    /// `MANAGE_MESSAGES`; use [`Channel::delete`] for the bot's own messages.
    pub async fn hide(&self) -> Result<()> {
        self.channel().hide(&self.message.id).await
    }

    /// Pin *this* message in its Channel (see [`Channel::pin`]).
    pub async fn pin(&self) -> Result<()> {
        self.channel().pin(&self.message.id).await
    }

    /// Withdraw this bot's `emoji` reaction to *this* message.
    pub async fn unreact(&self, emoji: &str) -> Result<bool> {
        self.channel().unreact(&self.message.id, emoji).await
    }

    /// The [`Community`] this message belongs to — `None` for DMs. Use it for community-level
    /// management (invites, roles, metadata).
    pub fn community(&self) -> Option<Community> {
        if !self.is_group {
            return None;
        }
        let community_id = vector_core::db::community::community_id_for_channel(&self.chat_id)
            .ok()
            .flatten()?;
        Some(Community { core: VectorCore, id: community_id })
    }

    /// The sender as a [`Member`] of this community — `None` for DMs or if the sender is unknown.
    /// Act on them directly: `msg.member()?.kick().await`, `.ban()`, `.grant_admin()`, etc.
    pub fn member(&self) -> Option<Member> {
        let community = self.community()?;
        let npub = self.author()?;
        Some(Member { core: VectorCore, community_id: community.id, npub })
    }

    /// Who wrote this, whatever kind of chat it arrived in.
    ///
    /// A Community message stamps its real author, so the group can attribute
    /// it. A DM stamps NONE — it is 1:1, so the author is implied by the chat
    /// rather than repeated on every message — which means reading
    /// `message.npub` directly returns `None` for every DM ever received. This
    /// resolves all three cases: the stamped author, the counterparty on a
    /// received DM, and this bot on one it sent.
    pub fn author(&self) -> Option<String> {
        if let Some(npub) = &self.message.npub {
            return Some(npub.clone());
        }
        if self.is_group {
            return None;
        }
        if self.message.mine {
            return VectorCore.my_npub();
        }
        Some(self.chat_id.clone())
    }

    /// The message text.
    pub fn text(&self) -> &str {
        &self.message.content
    }

    /// `true` if this is the bot's own message (e.g. its own echo).
    pub fn is_mine(&self) -> bool {
        self.message.mine
    }
}

// ============================================================================
// Community + Member — object model for community management
// ============================================================================

/// A handle to a Community for management — members, invites, roles, metadata. Obtained from
/// [`VectorBot::community`], [`VectorBot::communities`], or [`IncomingMessage::community`]. To
/// *message* a channel within it, use a [`Channel`] (`bot.channel(channel_id)`).
#[derive(Clone)]
pub struct Community {
    pub(crate) core: VectorCore,
    id: String,
}

impl Community {
    /// This community's rulebook: write policies, preview them against real
    /// history, enable and retire them.
    pub fn policies(&self) -> crate::policy::Policies<'_> {
        crate::policy::Policies { community: self }
    }

    /// The community id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// This community's display name.
    ///
    /// Falls back to a short id, so a caller always has something to put in
    /// front of a person — a member told a rule matched needs to know WHERE.
    pub async fn name(&self) -> String {
        self.held()
            .ok()
            .map(|c| c.name)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| self.id.chars().take(12).collect())
    }

    /// Its description, when it has one.
    pub fn description(&self) -> Option<String> {
        self.held().ok()?.description
    }

    /// A handle to a member of this community by npub — act on them directly.
    pub fn member(&self, npub: impl Into<String>) -> Member {
        Member { core: self.core, community_id: self.id.clone(), npub: npub.into() }
    }

    /// Ban several members as ONE moderation unit: one banlist edition, one
    /// grant-strip pass, and (in a private community) ONE key rotation — not one
    /// per target. Prefer this over looping [`Member::ban`] when moderating in
    /// bulk; N single bans cost N rotations and churn every reader N times.
    ///
    /// Additive: targets are appended to the existing folded banlist. The wire
    /// caps a banlist at 500 entries, so a batch that would exceed it fails
    /// before anything publishes.
    ///
    /// ```no_run
    /// # async fn f(community: vector_sdk::Community) -> vector_sdk::Result<()> {
    /// community.ban_many(&[
    ///     "npub1spammer…",
    ///     "npub1alsospam…",
    /// ]).await?;
    /// # Ok(()) }
    /// ```
    pub async fn ban_many(&self, npubs: &[&str]) -> Result<()> {
        self.core.set_members_banned(&self.id, npubs, true).await
    }

    /// Contain a raid: ban the raiders, cut everyone who walked in through the
    /// invite link during the raid, and roll the community root with a **severing
    /// refounding** — the rotation that revokes the public invite links instead of
    /// carrying them into the new epoch.
    ///
    /// This is the difference between a ban and a containment. [`ban_many`](Self::ban_many) in a
    /// public community silences the accounts you name and leaves the door open,
    /// which is correct for spammers and useless against a raid: the next wave
    /// walks in through the same link with fresh keys. Here the door closes with
    /// the rotation, and only a fresh link deliberately minted by a creator
    /// re-opens it.
    ///
    /// `window_start_secs` is when the raid began (unix seconds). Members who
    /// joined at-or-after it are cut from the new epoch even if they never posted
    /// — a raid arrives *through* the door, and a lurker who slipped in at exactly
    /// the wrong moment can rejoin later. They are cut, not banned. Pass `0` to cut
    /// only the accounts you name.
    ///
    /// Requires a Concord v2 community and the `BAN` permission. The returned
    /// report is honest about partial failure: check
    /// [`refound_ok`](ContainmentReport::refound_ok)
    /// — when it is false the raiders are silenced but the door may still be open,
    /// which is a human's problem to hear about.
    ///
    /// ```no_run
    /// # async fn f(community: vector_sdk::Community, raid_began: u64) -> vector_sdk::Result<()> {
    /// let report = community.contain_raid(&["npub1raider…", "npub1raider2…"], raid_began).await?;
    /// if !report.refound_ok {
    ///     // Tell someone: the community is still reachable through the old link.
    /// }
    /// # Ok(()) }
    /// ```
    pub async fn contain_raid(
        &self,
        npubs: &[&str],
        window_start_secs: u64,
    ) -> Result<ContainmentReport> {
        self.core.contain_raid(&self.id, npubs, window_start_secs, &[]).await
    }

    /// [`contain_raid`](Self::contain_raid), plus an explicit extra cut list.
    ///
    /// The window cut works from Guestbook Join timestamps, which are claimed by
    /// their AUTHORS — a quiet raider who backdated their Join reads as
    /// established and slips through. A caller that watched the accounts arrive
    /// on its own clock names them in `cut_also`: they are cut from the new
    /// epoch (not banned) no matter what their Join claims.
    pub async fn contain_raid_with(
        &self,
        npubs: &[&str],
        window_start_secs: u64,
        cut_also: &[&str],
    ) -> Result<ContainmentReport> {
        self.core.contain_raid(&self.id, npubs, window_start_secs, cut_also).await
    }

    /// Lift several bans as one unit — the reductive mirror of
    /// [`ban_many`](Self::ban_many): one banlist edition removing every target,
    /// no rotation.
    pub async fn unban_many(&self, npubs: &[&str]) -> Result<()> {
        self.core.set_members_banned(&self.id, npubs, false).await
    }

    /// Every channel in this community, **including private ones this bot cannot
    /// read yet**.
    ///
    /// A private channel you have been told about but not yet handed the key for
    /// is listed with [`is_readable`](CommunityChannel::is_readable) false. That
    /// is the difference between "not a member" and "a member still waiting on
    /// the key", which is otherwise indistinguishable from silence.
    ///
    /// ```no_run
    /// # use vector_sdk::VectorBot;
    /// # async fn run(bot: VectorBot) -> vector_sdk::Result<()> {
    /// for community in bot.communities().await {
    ///     for ch in community.channels().await {
    ///         if ch.is_private() && !ch.is_readable() {
    ///             eprintln!("waiting on a key for #{}", ch.name());
    ///         }
    ///     }
    /// }
    /// # Ok(()) }
    /// ```
    pub async fn channels(&self) -> Vec<CommunityChannel> {
        let Ok(held) = self.held() else { return Vec::new() };
        held.layout()
            .1
            .into_iter()
            .map(|(ch, _)| CommunityChannel {
                channel_id: vector_core::simd::hex::bytes_to_hex_32(&ch.id.0),
                name: ch.name.clone(),
                private: ch.private,
                readable: !(ch.private && ch.key.is_none()),
                epoch: ch.epoch.0,
            })
            .collect()
    }

    /// Whether this community has been DISSOLVED (permanently sealed by its owner).
    ///
    /// The local history survives — it is never auto-deleted — but the tombstone means
    /// no relay will ever accept another message or control edit, by anyone. A bot that
    /// does not check this retries sends into a sealed room forever, so gate any
    /// unattended posting loop on it.
    ///
    /// ```no_run
    /// # async fn f(bot: &vector_sdk::VectorBot) -> Result<(), Box<dyn std::error::Error>> {
    /// for community in bot.communities().await {
    ///     if community.is_dissolved().await { continue; }
    ///     // ...safe to post
    /// }
    /// # Ok(()) }
    /// ```
    pub async fn is_dissolved(&self) -> bool {
        self.held().is_ok_and(|c| c.dissolved)
    }

    /// A handle to one channel of this community by id.
    pub fn channel(&self, channel_id: impl Into<String>) -> Channel {
        Channel { core: self.core, id: channel_id.into(), kind: ChannelKind::Community }
    }

    /// Create a public channel — readable by every member, no key distribution.
    /// Returns its id.
    pub async fn create_channel(&self, name: &str) -> Result<String> {
        self.core.create_channel(&self.id, name, false).await
    }

    /// Create a private channel: its own key, plus the channel-scoped role that
    /// is its access list. Only you can read it until you
    /// [`grant_access`](Self::grant_access) to someone. Returns its id.
    pub async fn create_private_channel(&self, name: &str) -> Result<String> {
        self.core.create_channel(&self.id, name, true).await
    }

    /// Make a channel private (it takes a key of its own, delivered to whoever its rules let in;
    /// what it said while public stays readable to them) or public again. Needs Manage Channels,
    /// and the community on the new roles to make one private.
    pub async fn set_channel_private(&self, channel_id: &str, private: bool) -> Result<()> {
        self.core.set_channel_private(&self.id, channel_id, private).await
    }

    /// Rename a channel. Its id and history survive.
    pub async fn rename_channel(&self, channel_id: &str, name: &str) -> Result<()> {
        self.core.rename_channel(&self.id, channel_id, name).await
    }

    /// Delete a channel. Terminal — the id is never reused.
    pub async fn delete_channel(&self, channel_id: &str) -> Result<()> {
        self.core.delete_channel(&self.id, channel_id).await
    }

    /// Let `npub` read a private channel: grants its access role and sends them
    /// the key. They pick it up on their next sync.
    pub async fn grant_access(&self, channel_id: &str, npub: &str) -> Result<()> {
        self.core.grant_channel_access(&self.id, channel_id, npub).await
    }

    /// Stop `npub` reading a private channel: drops the access role and rotates
    /// the key so the removal actually takes effect. Messages they already read
    /// stay read — rekeying protects the future, not the past.
    pub async fn revoke_access(&self, channel_id: &str, npub: &str) -> Result<()> {
        self.core.revoke_channel_access(&self.id, channel_id, npub).await
    }

    /// Who may read a private channel, as [`Member`] handles — the holders of its
    /// access role. The owner is entitled whether or not they hold one, so they
    /// appear here only if granted (a channel's creator is, so an owner-created
    /// channel does list them).
    pub fn channel_members(&self, channel_id: &str) -> Vec<Member> {
        self.core
            .channel_access(&self.id, channel_id)
            .ok()
            .and_then(|v| v.get("members").and_then(|m| m.as_array()).cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|n| n.as_str().map(|n| self.member(n.to_string())))
            .collect()
    }

    /// The raw access summary for a channel: its scoped roles, the members
    /// holding them, the owner, and whether we can read it.
    pub fn channel_access(&self, channel_id: &str) -> Result<serde_json::Value> {
        self.core.channel_access(&self.id, channel_id)
    }

    /// Every member of this community — the Complete Memberlist.
    ///
    /// Unified from four sources, not just one: the Guestbook (joins/leaves/kicks),
    /// anyone **observed publishing** on a channel, everyone the roster grants a
    /// role to, and the proven owner. Publishing is cryptographic proof of key
    /// possession, so someone whose Join was lost — or who never published one —
    /// still counts. Banned npubs are subtracted.
    ///
    /// Ordering is respected rather than naively unioned: a member who left and
    /// went quiet drops out, while one who posted *after* leaving counts again,
    /// since the later evidence wins. The same rule stops an un-ban resurrecting
    /// a phantom from pre-ban activity.
    pub async fn members(&self) -> Vec<Member> {
        self.core
            .get_community_members(&self.id)
            .await
            .into_iter()
            .filter_map(|v| v.get("npub").and_then(|n| n.as_str()).map(|n| self.member(n.to_string())))
            .collect()
    }

    /// The npubs this Community has banned.
    ///
    /// Read from local state: it reflects the last banlist edition this client
    /// folded, not a fresh fetch. Sync the community first if that matters.
    pub fn banned(&self) -> Vec<String> {
        self.core.get_community_banned(&self.id)
    }

    /// Invite an npub via a gift-wrapped private invite (requires the create-invite permission).
    pub async fn invite(&self, npub: &str) -> Result<()> {
        self.core.invite_to_community(&self.id, npub).await.map(|_| ())
    }

    /// Mint a public invite link for this community (never expires, no label —
    /// see `create_invite_with` to set either).
    pub async fn create_invite(&self) -> Result<String> {
        self.core.create_public_invite(&self.id, None, None).await
    }

    /// Mint a public invite link with an optional absolute expiry (unix ms) and an
    /// attribution label, surfaced as `"joined via <label>"`.
    pub async fn create_invite_with(&self, expires_at_ms: Option<u64>, label: Option<String>) -> Result<String> {
        self.core.create_public_invite(&self.id, expires_at_ms, label).await
    }

    /// Update the community's name and/or description.
    pub async fn edit(&self, name: Option<&str>, description: Option<&str>) -> Result<()> {
        self.core.edit_community_metadata(&self.id, name, description).await
    }

    /// Leave this community.
    pub async fn leave(&self) -> Result<()> {
        self.core.leave_community(&self.id).await
    }

    /// Dissolve this community (owner only, irreversible).
    pub async fn dissolve(&self) -> Result<()> {
        self.core.dissolve_community(&self.id).await
    }

    /// Your own role-based capabilities here (JSON flags: manage_*, create_invite, kick, ban, …).
    pub fn capabilities(&self) -> Result<serde_json::Value> {
        self.core.community_capabilities(&self.id)
    }

    /// The owner's npub.
    pub fn owner(&self) -> Option<String> {
        self.held().ok()?.owner().ok()?.to_bech32().ok()
    }

    /// The npubs holding a staff Role: one that manages anything, or moderates.
    pub fn admins(&self) -> Result<Vec<String>> {
        let roles = self.core.community_roles(&self.id)?;
        Ok(roles
            .get("admins")
            .and_then(|a| a.as_array())
            .map(|a| a.iter().filter_map(|n| n.as_str().map(String::from)).collect())
            .unwrap_or_default())
    }
}

/// One channel of a Community, as [`Community::channels`] reports it.
///
/// Deliberately includes channels this bot cannot read: a private channel whose
/// key hasn't arrived is enumerable but unreadable, and a bot that can't see the
/// difference has no way to tell "nobody has talked to me" from "I was granted
/// access and never got the key".
#[derive(Debug, Clone, serde::Deserialize)]
pub struct CommunityChannel {
    channel_id: String,
    name: String,
    #[serde(default)]
    private: bool,
    /// A summary that omits it reads as readable.
    #[serde(default = "default_true")]
    readable: bool,
    #[serde(default)]
    epoch: u64,
}

fn default_true() -> bool {
    true
}

impl CommunityChannel {
    /// The channel id (32-byte hex) — what [`Community::channel`] takes.
    pub fn id(&self) -> &str {
        &self.channel_id
    }

    /// The channel's display name. Empty for a private channel recorded before
    /// its metadata folded.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether this channel is private (independently keyed, readable only by
    /// granted role-holders).
    pub fn is_private(&self) -> bool {
        self.private
    }

    /// Whether this bot can actually read it. False only for a private channel
    /// whose key hasn't been delivered yet — see [`Community::channels`].
    pub fn is_readable(&self) -> bool {
        self.readable
    }

    /// The channel's current key generation. Climbs on every rekey; `0` means a
    /// private channel we hold no key for.
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
}

/// A handle to a member of a community — act on them directly. Obtained from
/// [`Community::member`] or [`IncomingMessage::member`].
#[derive(Clone)]
pub struct Member {
    core: VectorCore,
    community_id: String,
    npub: String,
}

impl Member {
    /// This member's npub.
    pub fn npub(&self) -> &str {
        &self.npub
    }

    /// The id of the community this handle is scoped to.
    pub fn community_id(&self) -> &str {
        &self.community_id
    }

    /// Cooperatively kick them (they can rejoin). Requires KICK + outranking them.
    pub async fn kick(&self) -> Result<()> {
        self.core.kick_member(&self.community_id, &self.npub).await
    }

    /// Ban them (terminal; in a private community this triggers a read-cut rekey). Requires BAN.
    ///
    /// Bans serialize per community, so concurrent handlers calling this compose
    /// correctly — but each single ban is its own rotation. Banning a wave? Use
    /// [`Community::ban_many`]: one rotation for the whole batch.
    pub async fn ban(&self) -> Result<()> {
        self.core.set_member_banned(&self.community_id, &self.npub, true).await
    }

    /// Are they banned here?
    ///
    /// Worth checking BEFORE [`Self::unban`]: lifting a ban succeeds whether or
    /// not one was in place, so an unban alone tells you nothing about what it
    /// changed, and reporting "lifted the ban" after it is a claim nobody made.
    pub fn is_banned(&self) -> bool {
        self.core.get_community_banned(&self.community_id).iter().any(|n| n == &self.npub)
    }

    /// Lift a ban.
    pub async fn unban(&self) -> Result<()> {
        self.core.set_member_banned(&self.community_id, &self.npub, false).await
    }

    /// Grant them the @admin role (requires MANAGE_ROLES).
    pub async fn grant_admin(&self) -> Result<()> {
        self.core.grant_admin(&self.community_id, &self.npub).await
    }

    /// Revoke their @admin role.
    pub async fn revoke_admin(&self) -> Result<()> {
        self.core.revoke_admin(&self.community_id, &self.npub).await
    }

    /// Fetch this member's profile.
    pub async fn profile(&self) -> Option<SlimProfile> {
        self.core.load_profile(&self.npub).await;
        self.core.get_profile(&self.npub).await
    }

    /// Whether this member is the community owner.
    pub fn is_owner(&self) -> bool {
        self.core
            .community_roles(&self.community_id)
            .ok()
            .and_then(|r| r.get("owner").and_then(|o| o.as_str()).map(|o| o == self.npub))
            .unwrap_or(false)
    }

    /// Whether this member may READ `channel_id` — public to all, private only to
    /// the holders of one of its access roles (CORD-03) and the owner.
    ///
    /// Community power is not this question: BAN says what someone may do to
    /// people, never which rooms they may see. Ask before forwarding anything
    /// quoted from a channel, or a report becomes a way to read a room you were
    /// never admitted to. Fails closed.
    pub fn can_read(&self, channel_id: &str) -> bool {
        self.core.member_can_read_channel(&self.community_id, channel_id, &self.npub).unwrap_or(false)
    }

    /// Whether this member holds `permission` here, per the community's roster.
    ///
    /// The roster is the protocol's ACL, so a bot gating a command on this
    /// refuses exactly what the community itself would — no second permission
    /// model to drift out of step with the first. Prefer it over
    /// [`is_admin`](Self::is_admin) wherever a specific power is the question:
    /// "may they kick" and "are they staff" are not the same claim, and a
    /// channel-scoped role can carry no powers at all.
    ///
    /// ```no_run
    /// # use vector_sdk::vector_core::community::roles::Permissions;
    /// # async fn f(member: vector_sdk::Member) {
    /// if member.can(Permissions::BAN) { /* honour the command */ }
    /// # }
    /// ```
    ///
    /// Fails CLOSED: an unreadable roster answers `false`. Use
    /// [`try_can`](Self::try_can) where that difference decides something.
    pub fn can(&self, permission: u64) -> bool {
        self.try_can(permission).unwrap_or(false)
    }

    /// [`can`](Self::can), with a failed roster read reported rather than folded
    /// into "not authorized".
    pub fn try_can(&self, permission: u64) -> Result<bool> {
        self.core.member_has_permission(&self.community_id, &self.npub, permission)
    }

    /// Whether this member is an admin (the owner counts as admin).
    ///
    /// A roles read that FAILS answers `false`, which is indistinguishable from
    /// "not an admin". Use [`try_is_admin`](Self::try_is_admin) wherever the
    /// difference decides something — treating a moderator as ordinary because
    /// a local read errored is the wrong direction for most callers.
    pub fn is_admin(&self) -> bool {
        self.try_is_admin().unwrap_or(false)
    }

    /// Whether this member is an admin, with a failed roles read reported
    /// rather than folded into `false`.
    pub fn try_is_admin(&self) -> Result<bool> {
        let roles = self.core.community_roles(&self.community_id)?;
        let owner = roles.get("owner").and_then(|o| o.as_str()) == Some(self.npub.as_str());
        let admin = roles
            .get("admins")
            .and_then(|a| a.as_array())
            .map(|arr| arr.iter().any(|n| n.as_str() == Some(self.npub.as_str())))
            .unwrap_or(false);
        Ok(owner || admin)
    }
}

/// Adapts a user closure into an [`InboundEventHandler`].
struct ClosureHandler<F> {
    bot: VectorBot,
    handler: Arc<F>,
}

impl<F, Fut> ClosureHandler<F>
where
    F: Fn(VectorBot, IncomingMessage) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    fn dispatch(&self, chat_id: &str, msg: &Message, is_file: bool, is_group: bool) {
        let handler = self.handler.clone();
        let bot = self.bot.clone();
        let incoming = IncomingMessage {
            chat_id: chat_id.to_string(),
            is_group,
            is_file,
            message: msg.clone(),
        };
        // A registered slash command consumes the message (its handler runs
        // instead of the chat handler — commands aren't chat).
        if bot.try_command(&incoming) || bot.is_for_another_bot(&incoming) {
            return;
        }
        #[cfg(feature = "xdc")]
        bot.xdc_shared(chat_id, msg);
        tokio::spawn(async move {
            handler(bot, incoming).await;
        });
    }
}

impl<F, Fut> InboundEventHandler for ClosureHandler<F>
where
    F: Fn(VectorBot, IncomingMessage) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    fn on_dm_received(&self, chat_id: &str, msg: &Message, _is_new: bool) {
        if vector_core::news::is_news(msg.at) {
            self.dispatch(chat_id, msg, false, false);
        }
    }

    fn on_file_received(&self, chat_id: &str, msg: &Message, _is_new: bool) {
        if vector_core::news::is_news(msg.at) {
            self.dispatch(chat_id, msg, true, false);
        }
    }

    fn on_community_message(&self, chat_id: &str, msg: &Message, is_new: bool) {
        // News only (see `BotEvent::Ready`): history, including what a relay backfilling
        // from a peer pushes over the live sub, arrives with is_new=false.
        if !is_new {
            return;
        }
        // Community has a single message hook, so derive is_file from the payload (DMs split it
        // across on_dm_received / on_file_received instead).
        self.dispatch(chat_id, msg, !msg.attachments.is_empty(), true);
    }

    // A message-only bot answers private commands; any other interaction is refused at once.
    fn on_interaction(&self, received: vector_core::components::bot::Received) {
        let _ = self.bot.try_private_command(Interaction::new(received));
    }

    fn on_community_invite(&self, community_id: &str) {
        // Apply the bot's InvitePolicy — auto-accept (public / whitelisted inviter) or leave parked.
        let bot = self.bot.clone();
        let community_id = community_id.to_string();
        tokio::spawn(async move {
            bot.apply_invite_policy(&community_id).await;
        });
    }

    #[cfg(feature = "xdc")]
    fn on_webxdc_signal(&self, contact: &str, npub: &str, topic: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
        self.bot.xdc_signal(contact, npub, topic, node_addr, event_id, created_at);
    }

    #[cfg(feature = "xdc")]
    fn on_community_webxdc(&self, chat_id: &str, npub: &str, topic: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
        self.bot.xdc_signal(chat_id, npub, topic, node_addr, event_id, created_at);
    }
}

/// For a manual DM sync: the Mini App signals it opens still reach the bot's
/// Mini App handlers (the live subscription won't deliver them again); the rest
/// is history.
#[cfg_attr(not(feature = "xdc"), allow(dead_code))]
struct XdcSignals<'a>(&'a VectorBot);

impl InboundEventHandler for XdcSignals<'_> {
    #[cfg(feature = "xdc")]
    fn on_webxdc_signal(&self, contact: &str, npub: &str, topic: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
        self.0.xdc_signal(contact, npub, topic, node_addr, event_id, created_at);
    }

    #[cfg(feature = "xdc")]
    fn on_community_webxdc(&self, chat_id: &str, npub: &str, topic: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
        self.0.xdc_signal(chat_id, npub, topic, node_addr, event_id, created_at);
    }
}

// ============================================================================
// BotEvent — the full inbound-event stream for `on_event`
// ============================================================================

/// Every kind of inbound event a bot can observe. Delivered to [`VectorBot::on_event`]. DMs and
/// Community channels are unified: `chat_id` is the sender's npub for a DM, the channel id for a
/// Community message.
#[derive(Clone, Debug)]
#[non_exhaustive] // event kinds grow; match with a `_` arm so additions stop being breaking
pub enum BotEvent {
    /// The realtime subscriptions REGISTERED: healthy relays deliver live events
    /// from this moment. Fires once per listen, right after the startup catch-up
    /// sync — stream auth continues in the background, and each AUTH-gating relay
    /// joins the stream the moment its own auth completes, gating nobody else.
    /// No longer gated on the slowest relay in the set. Fires even
    /// with `communities: 0`, so "subscribed to nothing" and "still connecting"
    /// are different observable states.
    ///
    /// Everything sent since the bot began listening (with a few minutes' allowance for
    /// senders' clocks) arrives once, however it reaches the bot: live, through a catch-up
    /// after an outage, or before `Ready`. What was sent earlier is history: read it with
    /// [`Channel::history`].
    Ready { communities: usize },
    /// A new message (DM or Community channel).
    Message(IncomingMessage),
    /// A reaction landed. `message` is the message with it applied; `reaction.author_id` is
    /// who reacted (an npub). `at` (unix ms, here and below) is when it was sent.
    Reaction { chat_id: String, message: Message, reaction: Reaction, at: u64 },
    /// A reaction was withdrawn by its reactor, `by` (an npub). `message` is without it.
    ReactionRemoved { chat_id: String, message: Message, reaction_id: String, by: String, at: u64 },
    /// A message was edited by its author. `message.content` is the new text; what it said
    /// before is in `message.edit_history`.
    Edit { chat_id: String, message: Message, at: u64 },
    /// A message was removed by `by` (an npub): its author, or a moderator when `moderated`.
    /// `by` is `None` when the Community's own rules took back a post held for review, and
    /// `at` is then when the bot's device judged it.
    Delete { chat_id: String, message_id: String, by: Option<String>, moderated: bool, at: u64 },
    /// A member joined a Community. `channel_id` is where its line goes: the Community's
    /// System Messages channel, or its default one while those are off (see
    /// [`Community::system_channel`]). `invited_by` and `invite_label` say which invite
    /// brought them, when it said so.
    MemberJoin { community_id: String, channel_id: String, npub: String, invited_by: Option<String>, invite_label: Option<String> },
    /// A member left a Community, `channel_id` as for [`BotEvent::MemberJoin`]. A kick arrives
    /// as a [`ChangeKind::MemberKicked`] change.
    MemberLeave { community_id: String, channel_id: String, npub: String },
    /// Someone is typing, in a DM or a Community channel; `until` is the unix-secs the indicator expires.
    Typing { chat_id: String, npub: String, until: u64 },
    /// One change to a Community's settings, Roles, Channels or members, with who made it.
    /// Match on `change.kind`:
    ///
    /// ```no_run
    /// # use vector_sdk::{BotEvent, ChangeKind};
    /// # fn f(event: BotEvent) {
    /// if let BotEvent::CommunityChange { change, .. } = event {
    ///     match change.kind {
    ///         ChangeKind::MemberBanned { member } => println!("{member} banned by {:?}", change.by),
    ///         ChangeKind::RoleCreated { role } => println!("new role {}", role.name),
    ///         _ => {}
    ///     }
    /// }
    /// # }
    /// ```
    CommunityChange { community_id: String, change: CommunityChange },
    /// A Community was dissolved by its owner: sealed, read-only for good.
    Dissolved { community_id: String },
    /// Someone joined, left, muted or went quiet in a voice Channel's call. With the `voice`
    /// feature, `bot.channel(channel_id).voice_members()` says who is in it now.
    VoicePresence { channel_id: String },
    /// A Community invite arrived. Already auto-handled per [`InvitePolicy`]; surfaced for visibility
    /// (and for `Manual` policy, so you can decide via [`VectorBot::accept_invite`]).
    Invite { community_id: String },
    /// This bot was removed from a Community (kicked / banned / a leave authored on another device).
    Removed { community_id: String },
    /// A private channel became readable — its key arrived after an admin granted
    /// access. Until this fires, the channel is listed by
    /// [`Community::channels`] with `is_readable()` false.
    ///
    /// `backfilled` counts the messages that PREDATE the grant and were pulled
    /// into local state before this event. Those sent since the bot began listening
    /// arrive as [`BotEvent::Message`] too; older ones are history. Read them explicitly
    /// and decide what deserves acting on:
    ///
    /// ```no_run
    /// # async fn f(bot: &vector_sdk::VectorBot, community_id: &str, channel_id: &str, backfilled: usize) {
    /// if backfilled > 0 {
    ///     let missed = bot.community(community_id).channel(channel_id).history(backfilled).await;
    ///     // e.g. answer the question that was asked before the grant
    /// }
    /// # }
    /// ```
    ChannelKeyed { community_id: String, channel_id: String, backfilled: usize },
    /// Someone opened (`online`) or closed a Mini App: their client announced its
    /// realtime node on the app's `topic`. Join it with
    /// [`IncomingMessage::xdc`] / the `xdc` feature's handlers. `at` is when they
    /// said so (unix seconds): a catch-up can deliver a player's signals out of
    /// order, so the latest `at` per player is their state.
    XdcPresence { chat_id: String, topic: String, npub: String, online: bool, at: u64 },
    /// A member clicked a button, chose in a select, submitted a modal or ran a private command
    /// of this bot's. It passed every check (the component exists and is enabled, the values are
    /// ones it offers, the member isn't banned or over the rate limit); answer it. See [`ui`].
    Interaction(Interaction),
}

/// Adapts a user `on_event` closure into an [`InboundEventHandler`], mapping every hook to a [`BotEvent`].
struct EventClosureHandler<F> {
    bot: VectorBot,
    handler: Arc<F>,
}

impl<F, Fut> EventClosureHandler<F>
where
    F: Fn(VectorBot, BotEvent) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    fn emit(&self, event: BotEvent) {
        let handler = self.handler.clone();
        let bot = self.bot.clone();
        tokio::spawn(async move {
            handler(bot, event).await;
        });
    }

    fn message(&self, chat_id: &str, msg: &Message, is_group: bool, is_file: bool) {
        let incoming = IncomingMessage {
            chat_id: chat_id.to_string(),
            is_group,
            is_file,
            message: msg.clone(),
        };
        // A registered slash command consumes the message (its handler runs
        // instead of the event stream — commands aren't chat).
        if self.bot.try_command(&incoming) {
            return;
        }
        #[cfg(feature = "xdc")]
        self.bot.xdc_shared(chat_id, msg);
        self.emit(BotEvent::Message(incoming));
    }

    #[cfg_attr(not(feature = "xdc"), allow(unused_variables))]
    fn xdc_presence(&self, chat_id: &str, npub: &str, topic: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
        #[cfg(feature = "xdc")]
        self.bot.xdc_signal(chat_id, npub, topic, node_addr, event_id, created_at);
        // Same freshness rule as presence: a synced backlog of signals is history.
        if vector_core::news::is_news(created_at.saturating_mul(1000)) {
            self.emit(BotEvent::XdcPresence {
                chat_id: chat_id.to_string(),
                topic: topic.to_string(),
                npub: npub.to_string(),
                online: node_addr.is_some(),
                at: created_at,
            });
        }
    }
}

impl<F, Fut> InboundEventHandler for EventClosureHandler<F>
where
    F: Fn(VectorBot, BotEvent) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    fn on_dm_received(&self, chat_id: &str, msg: &Message, _is_new: bool) {
        if vector_core::news::is_news(msg.at) {
            self.message(chat_id, msg, false, false);
        }
    }
    fn on_file_received(&self, chat_id: &str, msg: &Message, _is_new: bool) {
        if vector_core::news::is_news(msg.at) {
            self.message(chat_id, msg, false, true);
        }
    }
    fn on_community_message(&self, chat_id: &str, msg: &Message, is_new: bool) {
        // News only (see `BotEvent::Ready`): history arrives with is_new=false.
        if !is_new {
            return;
        }
        self.message(chat_id, msg, true, !msg.attachments.is_empty());
    }
    // A relay can push an old wrap to a live subscription: what's older than listening is history.
    fn on_reaction_added(&self, chat_id: &str, msg: &Message, reaction: &Reaction, at: u64) {
        if !vector_core::news::is_news(at) {
            return;
        }
        self.emit(BotEvent::Reaction { chat_id: chat_id.to_string(), message: msg.clone(), reaction: reaction.clone(), at });
    }
    fn on_reaction_removed(&self, chat_id: &str, msg: &Message, reaction_id: &str, by: &str, at: u64) {
        if !vector_core::news::is_news(at) {
            return;
        }
        self.emit(BotEvent::ReactionRemoved {
            chat_id: chat_id.to_string(),
            message: msg.clone(),
            reaction_id: reaction_id.to_string(),
            by: by.to_string(),
            at,
        });
    }
    fn on_message_edited(&self, chat_id: &str, msg: &Message, at: u64) {
        if !vector_core::news::is_news(at) {
            return;
        }
        self.emit(BotEvent::Edit { chat_id: chat_id.to_string(), message: msg.clone(), at });
    }
    fn on_message_removed(&self, chat_id: &str, message_id: &str, by: Option<&str>, moderated: bool, at: u64) {
        if !vector_core::news::is_news(at) {
            return;
        }
        self.emit(BotEvent::Delete { chat_id: chat_id.to_string(), message_id: message_id.to_string(), by: by.map(String::from), moderated, at });
    }
    fn on_dm_typing(&self, chat_id: &str, npub: &str, until: u64) {
        self.emit(BotEvent::Typing { chat_id: chat_id.to_string(), npub: npub.to_string(), until });
    }
    fn wants_community_changes(&self) -> bool {
        true
    }
    fn on_community_change(&self, community_id: &str, change: &CommunityChange) {
        self.emit(BotEvent::CommunityChange { community_id: community_id.to_string(), change: change.clone() });
    }
    fn on_community_dissolved(&self, community_id: &str) {
        self.emit(BotEvent::Dissolved { community_id: community_id.to_string() });
    }
    fn on_voice_presence(&self, channel_id: &str) {
        self.emit(BotEvent::VoicePresence { channel_id: channel_id.to_string() });
    }
    fn on_community_presence(&self, p: &vector_core::Presence<'_>) {
        // Presence flows from live arrivals AND from guestbook/history folds — a
        // sync or relay backfill replays joins that happened weeks ago. Member
        // state still updates (core owns that); only news becomes a BotEvent, or a
        // welcome bot greets everyone who ever joined.
        if !vector_core::news::is_news(p.created_at.saturating_mul(1000)) {
            return;
        }
        let (community_id, channel_id, npub) = (p.community_id.to_string(), p.channel_id.to_string(), p.npub.to_string());
        self.emit(if p.joined {
            BotEvent::MemberJoin {
                community_id,
                channel_id,
                npub,
                invited_by: p.invited_by.map(String::from),
                invite_label: p.invited_label.map(String::from),
            }
        } else {
            BotEvent::MemberLeave { community_id, channel_id, npub }
        });
    }
    fn on_community_typing(&self, chat_id: &str, npub: &str, until: u64) {
        self.emit(BotEvent::Typing { chat_id: chat_id.to_string(), npub: npub.to_string(), until });
    }
    fn on_community_self_removed(&self, community_id: &str) {
        self.emit(BotEvent::Removed { community_id: community_id.to_string() });
    }
    fn on_community_invite(&self, community_id: &str) {
        // Auto-handle per policy (same as on_message), AND surface the event for visibility.
        let bot = self.bot.clone();
        let cid = community_id.to_string();
        tokio::spawn(async move {
            bot.apply_invite_policy(&cid).await;
        });
        self.emit(BotEvent::Invite { community_id: community_id.to_string() });
    }
    fn on_channel_keyed(&self, community_id: &str, channel_id: &str, backfilled: usize) {
        self.emit(BotEvent::ChannelKeyed {
            community_id: community_id.to_string(),
            channel_id: channel_id.to_string(),
            backfilled,
        });
    }
    fn on_subscription_ready(&self, communities: usize) {
        self.emit(BotEvent::Ready { communities });
    }
    fn on_interaction(&self, received: vector_core::components::bot::Received) {
        if let Some(ix) = self.bot.try_private_command(Interaction::new(received)) {
            self.emit(BotEvent::Interaction(ix));
        }
    }
    fn on_webxdc_signal(&self, contact: &str, npub: &str, topic: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
        self.xdc_presence(contact, npub, topic, node_addr, event_id, created_at);
    }
    fn on_community_webxdc(&self, chat_id: &str, npub: &str, topic: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
        self.xdc_presence(chat_id, npub, topic, node_addr, event_id, created_at);
    }
}

// ============================================================================
// Helpers
// ============================================================================

/// Classify an id: an `npub` is a DM; a hex id is a Community channel, unless no channel this
/// bot holds has it and it is the key of someone the bot already has a DM with. About half of
/// all channel ids are valid keys too, so a hex key with no chat stays a channel (whose send
/// says it's unknown) rather than becoming a DM to nobody: `bot.dm(hex)` starts one.
fn channel_kind_for(id: &str) -> ChannelKind {
    use nostr_sdk::prelude::PublicKey;
    if PublicKey::from_bech32(id).is_ok() {
        return ChannelKind::Dm;
    }
    if id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        if vector_core::db::community::community_id_for_channel(&id.to_ascii_lowercase()).ok().flatten().is_some() {
            return ChannelKind::Community;
        }
        let known_dm = PublicKey::from_hex(id)
            .ok()
            .and_then(|pk| pk.to_bech32().ok())
            .is_some_and(|npub| vector_core::db::id_cache::get_chat_id_by_identifier(&npub).is_ok());
        if known_dm {
            return ChannelKind::Dm;
        }
    }
    ChannelKind::Community
}

/// A DM is keyed by the contact's npub: a hex key is converted so it names the same chat.
fn dm_id(id: &str) -> String {
    nostr_sdk::prelude::PublicKey::parse(id).ok().and_then(|pk| pk.to_bech32().ok()).unwrap_or_else(|| id.to_string())
}

/// A core call that reports only success.
fn done(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(VectorError::Other(why.to_string()))
    }
}

impl std::fmt::Debug for Channel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Channel").field("id", &self.id).field("kind", &self.kind).finish()
    }
}

impl std::fmt::Debug for Community {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Community").field("id", &self.id).finish()
    }
}

impl std::fmt::Debug for Member {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Member").field("community_id", &self.community_id).field("npub", &self.npub).finish()
    }
}

/// Load the bot's persistent identity from `<data_dir>/identity.nsec`, creating and storing a fresh
/// one on first run. Returns `(nsec, path, created)` where `created` is true only on first run.
fn load_or_create_identity(core: VectorCore, data_dir: &std::path::Path) -> Result<(String, PathBuf, bool)> {
    let path = data_dir.join("identity.nsec");
    if let Ok(contents) = std::fs::read_to_string(&path) {
        let nsec = contents.trim();
        if !nsec.is_empty() {
            return Ok((nsec.to_string(), path, false));
        }
    }
    let nsec = core.generate_nsec()?;
    std::fs::write(&path, &nsec).map_err(VectorError::Io)?;
    restrict_to_owner(&path);
    Ok((nsec, path, true))
}

/// Best-effort tighten of the identity file to owner-only read/write (no-op off unix).
#[cfg(unix)]
fn restrict_to_owner(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}
#[cfg(not(unix))]
fn restrict_to_owner(_path: &std::path::Path) {}

/// A per-OS default data directory for a bot's storage.
fn default_data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/io.vectorapp/sdk");
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(data) = std::env::var("XDG_DATA_HOME") {
            return PathBuf::from(data).join("io.vectorapp/sdk");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/io.vectorapp/sdk");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("io.vectorapp/sdk");
        }
    }
    PathBuf::from("vector-sdk-data")
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::Keys;

    #[test]
    fn cursor_string_form_is_wire_stable_and_roundtrips() {
        // GOLDEN: persisted cursors live in users' own databases — a format
        // change corrupts every one of them, so the exact bytes are pinned.
        let c = Cursor { at_ms: 1785979414499, id: "0b".repeat(32) };
        let s = c.to_string();
        assert_eq!(s, format!("1785979414499:{}", "0b".repeat(32)));
        assert_eq!(s.parse::<Cursor>().unwrap(), c);
        // serde too, for the JSON-storage crowd.
        let json = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<Cursor>(&json).unwrap(), c);
    }

    #[test]
    fn cursor_rejects_malformed_input_instead_of_guessing() {
        for bad in ["", "123", "abc:def", "12:notahexid", &format!("9:{}", "z".repeat(64)), &format!("x:{}", "0b".repeat(32))] {
            assert!(bad.parse::<Cursor>().is_err(), "{bad:?} must not parse");
        }
        // Uppercase hex normalizes: message ids compare as lowercase.
        let c: Cursor = format!("5:{}", "0B".repeat(32)).parse().unwrap();
        assert_eq!(c.id, "0b".repeat(32));
    }

    #[test]
    fn cursor_orders_by_time_then_id_inside_a_same_ms_wall() {
        let a = Cursor { at_ms: 900, id: "aa".repeat(32) };
        let b = Cursor { at_ms: 900, id: "bb".repeat(32) };
        let older = Cursor { at_ms: 500, id: "ff".repeat(32) };
        assert!(older < a && a < b, "time first, id tiebreak inside the wall");
    }

    #[test]
    fn invite_policy_matrix() {
        let a = Keys::generate().public_key().to_bech32().unwrap();
        let b = Keys::generate().public_key().to_bech32().unwrap();

        // Manual never auto-accepts.
        assert!(!InvitePolicy::Manual.accepts(Some(&a)));
        assert!(!InvitePolicy::Manual.accepts(None));

        // Public accepts anyone (even an unknown/absent inviter).
        assert!(InvitePolicy::Public.accepts(Some(&a)));
        assert!(InvitePolicy::Public.accepts(None));

        // Whitelist accepts ONLY listed inviters, and never a missing one.
        let wl = InvitePolicy::Whitelist(vec![a.clone()]);
        assert!(wl.accepts(Some(&a)), "whitelisted inviter must be accepted");
        assert!(!wl.accepts(Some(&b)), "non-whitelisted inviter must be rejected");
        assert!(!wl.accepts(None), "missing inviter must be rejected under whitelist");
    }

    #[test]
    fn channel_kind_auto_detection() {
        // A valid bech32 npub → DM.
        let npub = Keys::generate().public_key().to_bech32().unwrap();
        assert_eq!(channel_kind_for(&npub), ChannelKind::Dm);
        // A hex key with no DM and no channel stays a channel: half of all channel ids are keys.
        let pk = Keys::generate().public_key();
        assert_eq!(channel_kind_for(&pk.to_hex()), ChannelKind::Community);
        assert_eq!(dm_id(&pk.to_hex()), pk.to_bech32().unwrap(), "bot.dm(hex) keys the chat by its npub");
        // Not a key, not a held channel → a channel, whose send reports what's wrong.
        assert_eq!(channel_kind_for("not-an-id"), ChannelKind::Community);
    }

    #[test]
    fn a_channel_view_distinguishes_locked_from_readable() {
        // The whole point of issue #82: a bot must be able to tell "granted but
        // awaiting the key" from "not a member" — otherwise a mute bot is
        // indistinguishable from a quiet room.
        let json = serde_json::json!([
            { "channel_id": "aa".repeat(32), "name": "general", "private": false, "readable": true, "epoch": 0 },
            { "channel_id": "bb".repeat(32), "name": "mods", "private": true, "readable": true, "epoch": 3 },
            { "channel_id": "cc".repeat(32), "name": "vault", "private": true, "readable": false, "epoch": 0 },
        ]);
        let chans: Vec<CommunityChannel> = serde_json::from_value(json).unwrap();

        assert!(!chans[0].is_private() && chans[0].is_readable(), "a public channel reads");
        assert!(chans[1].is_private() && chans[1].is_readable(), "a keyed private channel reads");
        assert_eq!(chans[1].epoch(), 3, "its key generation is visible");

        let locked = &chans[2];
        assert!(locked.is_private() && !locked.is_readable(), "a keyless private channel is enumerable but locked");
        assert_eq!(locked.name(), "vault", "and still nameable, so it can be reported");
        assert_eq!(locked.id(), "cc".repeat(32), "and addressable, so access can be requested for it");
    }

    /// A DM stamps no author (it is 1:1, so the chat implies it), which makes
    /// `message.npub` `None` on every DM ever received. `author()` is the one
    /// question a bot actually asks, so it resolves all three cases.
    #[test]
    fn author_resolves_for_a_dm_as_well_as_a_channel() {
        fn msg(chat_id: &str, is_group: bool, npub: Option<&str>, mine: bool) -> IncomingMessage {
            let mut m = Message::default();
            m.npub = npub.map(String::from);
            m.mine = mine;
            IncomingMessage { chat_id: chat_id.into(), is_group, is_file: false, message: m }
        }

        let channel = msg(&"aa".repeat(32), true, Some("npub1author"), false);
        assert_eq!(channel.author().as_deref(), Some("npub1author"), "a channel message stamps its author");

        let dm = msg("npub1counterparty", false, None, false);
        assert_eq!(
            dm.author().as_deref(),
            Some("npub1counterparty"),
            "a received DM's author is the chat it arrived in, not the missing stamp"
        );
        assert_eq!(dm.message.npub, None, "and reading the raw field would have answered nothing");
    }

    /// Hiding is a moderator's act on someone ELSE's message, and a DM has no
    /// moderator. Refusing here keeps `hide` from reading as a second `delete`.
    #[tokio::test]
    async fn a_dm_cannot_be_moderation_hidden() {
        let dm = Channel { core: VectorCore, id: "npub1example".into(), kind: ChannelKind::Dm };
        let err = dm.hide("aa".repeat(32).as_str()).await.expect_err("a DM has no moderator");
        assert!(err.to_string().contains("not DMs"), "the error must say why: {err}");
    }

    #[test]
    fn a_legacy_channel_without_the_readable_field_is_assumed_readable() {
        // A summary without `readable` must not render the channel as locked.
        let json = serde_json::json!([{ "channel_id": "aa".repeat(32), "name": "general" }]);
        let chans: Vec<CommunityChannel> = serde_json::from_value(json).unwrap();
        assert!(chans[0].is_readable() && !chans[0].is_private());
    }
}

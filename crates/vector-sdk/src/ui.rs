//! Embeds, buttons, selects, modals and Components V2, in Discord's shapes and limits, and the
//! interactions they bring back.
//!
//! A message carries them through [`PostOptions`](crate::PostOptions):
//!
//! ```no_run
//! # async fn f(channel: vector_sdk::Channel) -> vector_sdk::Result<()> {
//! use vector_sdk::ui::{Button, Embed};
//! use vector_sdk::PostOptions;
//! let opts = PostOptions::default()
//!     .embed(Embed::new().title("Deploy?").description("main @ 3f2a").color(0x5865F2))
//!     .row([Button::success("deploy:yes", "Ship it").into(), Button::danger("deploy:no", "Cancel").into()]);
//! channel.post("", opts).await?;
//! # Ok(()) }
//! ```
//!
//! A click arrives as [`BotEvent::Interaction`](crate::BotEvent::Interaction). Clicks travel to the
//! bot privately and are never stored: only the bot and the member who clicked ever see one.
//!
//! ```no_run
//! # use vector_sdk::{BotEvent, ui::Embed};
//! # async fn f(event: BotEvent) -> vector_sdk::Result<()> {
//! if let BotEvent::Interaction(ix) = event {
//!     match ix.custom_id() {
//!         "deploy:yes" => ix.update("Deploying…", None).await?,
//!         "deploy:no" => ix.ephemeral("Cancelled, nothing changed.", None).await?,
//!         _ => {}
//!     }
//! }
//! # Ok(()) }
//! ```
//!
//! An interaction not answered within two seconds is deferred for you (the member sees it
//! working), and one dropped without an answer fails at once rather than leaving them waiting.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

pub use vector_core::components::interaction::{Choice, FailReason, Field, FieldValue, FileRef, InteractionKind};
pub use vector_core::components::{
    Button, ButtonStyle, ChoiceOption, Component, Components, DefaultKind, DefaultValue, Embed, EmbedAuthor, EmbedField,
    EmbedFooter, Emoji, EntityKind, EntitySelect, GalleryItem, MenuGroup, MenuItem, MenuItemStyle, Modal, CollapsibleItem, SelectOption, Spacing, StringSelect, TextInput, ThumbnailSize,
    TextInputStyle, Wire, FLAG_COMPONENTS_V2,
};

use vector_core::components::bot::{self, Origin, Received};
use vector_core::components::interaction::{Response, AUTO_DEFER_MS};

use crate::{Channel, ChannelKind, Error, Message, PostOptions, Result, VectorCore};

const OPEN: u8 = 0;
const DEFERRED: u8 = 1;
const ANSWERED: u8 = 2;

struct Pending {
    received: Received,
    state: AtomicU8,
}

impl Drop for Pending {
    // Dropped unanswered: tell the member now, not when their client gives up.
    fn drop(&mut self) {
        if *self.state.get_mut() == ANSWERED {
            return;
        }
        let Ok(rt) = tokio::runtime::Handle::try_current() else { return };
        let received = self.received.clone();
        let session = vector_core::db::current_session();
        rt.spawn(async move {
            let fail = Response::Fail { reason: FailReason::Error, text: None };
            if session.is_live() {
                let _ = bot::respond(&received, fail).await;
            }
        });
    }
}

/// A member used one of this bot's components or private commands. Answer with one of
/// [`update`](Self::update), [`reply`](Self::reply), [`ephemeral`](Self::ephemeral),
/// [`modal`](Self::modal), [`autocomplete`](Self::autocomplete) or [`fail`](Self::fail);
/// [`defer`](Self::defer) first when the work takes a while.
#[derive(Clone)]
pub struct Interaction {
    inner: Arc<Pending>,
}

impl std::fmt::Debug for Interaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Interaction").field("kind", &self.kind()).field("custom_id", &self.custom_id()).field("user", &self.user()).finish()
    }
}

impl Interaction {
    pub(crate) fn new(received: Received) -> Self {
        let ix = Interaction { inner: Arc::new(Pending { received, state: AtomicU8::new(OPEN) }) };
        let weak = Arc::downgrade(&ix.inner);
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(AUTO_DEFER_MS)).await;
            if let Some(p) = weak.upgrade() {
                let update = p.received.interaction.kind == InteractionKind::Component;
                if p.state.compare_exchange(OPEN, DEFERRED, Ordering::AcqRel, Ordering::Acquire).is_ok() {
                    let _ = bot::respond(&p.received, Response::Defer { update }).await;
                }
            }
        });
        ix
    }

    fn rx(&self) -> &Received {
        &self.inner.received
    }

    pub fn kind(&self) -> InteractionKind {
        self.rx().interaction.kind
    }

    /// The component's or modal's `custom_id`; a command's name.
    pub fn custom_id(&self) -> &str {
        &self.rx().interaction.custom_id
    }

    /// Who acted (npub).
    pub fn user(&self) -> String {
        nostr_sdk::prelude::ToBech32::to_bech32(&self.rx().user).unwrap_or_default()
    }

    /// A menu command's target kind: a member or a message.
    pub fn menu_target(&self) -> Option<vector_core::bot_interface::MenuTarget> {
        use vector_core::bot_interface::MenuTarget;
        match (self.kind(), self.rx().interaction.component_type) {
            (InteractionKind::Command, 2) => Some(MenuTarget::User),
            (InteractionKind::Command, 3) => Some(MenuTarget::Message),
            _ => None,
        }
    }

    /// The member a user command was picked on (npub).
    pub fn target_user(&self) -> Option<String> {
        use nostr_sdk::prelude::ToBech32;
        if self.menu_target() != Some(vector_core::bot_interface::MenuTarget::User) {
            return None;
        }
        nostr_sdk::prelude::PublicKey::from_hex(self.rx().interaction.values.first()?).ok()?.to_bech32().ok()
    }

    /// For suggestions: which of the command's arguments is being typed, by its place.
    pub fn focused(&self) -> Option<u8> {
        self.rx().interaction.focused
    }

    /// When they acted (unix secs).
    pub fn at(&self) -> u64 {
        self.rx().at
    }

    /// A select's chosen values.
    pub fn values(&self) -> Vec<&str> {
        self.rx().interaction.values.iter().map(|v| &**v).collect()
    }

    /// A submitted modal's answers; a command's arguments, by name.
    pub fn fields(&self) -> &[Field] {
        &self.rx().interaction.fields
    }

    /// The text typed into a modal's text input.
    pub fn text(&self, custom_id: &str) -> Option<&str> {
        self.fields().iter().find(|f| &*f.custom_id == custom_id).and_then(|f| match &f.value {
            FieldValue::Text(t) => Some(&**t),
            _ => None,
        })
    }

    /// What was picked in a modal's select, radio or checkbox group (empty when nothing was).
    pub fn picked(&self, custom_id: &str) -> Vec<&str> {
        self.fields().iter().find(|f| &*f.custom_id == custom_id).map_or_else(Vec::new, |f| match &f.value {
            FieldValue::Values(v) => v.iter().map(|x| &**x).collect(),
            _ => Vec::new(),
        })
    }

    /// Whether a modal's checkbox was ticked.
    pub fn checked(&self, custom_id: &str) -> bool {
        self.fields().iter().any(|f| &*f.custom_id == custom_id && f.value == FieldValue::Checked(true))
    }

    /// The colour a form's picker sent, `0xRRGGBB`; `None` when an optional one was left unset.
    pub fn color(&self, custom_id: &str) -> Option<u32> {
        self.fields().iter().find(|f| &*f.custom_id == custom_id).and_then(|f| match f.value {
            FieldValue::Color(c) => Some(c),
            _ => None,
        })
    }

    /// The files attached to a form's file upload, already checked against it. Fetch one with
    /// [`VectorBot::download_file`](crate::VectorBot::download_file).
    pub fn files(&self, custom_id: &str) -> &[FileRef] {
        self.fields().iter().find(|f| &*f.custom_id == custom_id).map_or(&[], |f| match &f.value {
            FieldValue::Files(files) => files.as_slice(),
            _ => &[],
        })
    }

    /// The message the component sits on, as it is now; the one a message command was picked on.
    /// `None` for an ephemeral message.
    pub fn message(&self) -> Option<&Message> {
        self.rx().message.as_ref()
    }

    /// The components the clicked one sits among.
    pub fn components(&self) -> Option<&Components> {
        self.rx().components.as_ref()
    }

    /// The component came from one of this bot's ephemeral answers.
    pub fn from_ephemeral(&self) -> bool {
        self.rx().interaction.ephemeral_source
    }

    /// Where it happened: the member's DM, or the Community channel.
    pub fn channel(&self) -> Channel {
        let kind = match self.rx().origin {
            Origin::Dm => ChannelKind::Dm,
            Origin::Community { .. } => ChannelKind::Community,
        };
        Channel { core: VectorCore, id: self.rx().chat_id.clone(), kind }
    }

    /// The Community's id (hex) when it happened in one.
    pub fn community_id(&self) -> Option<String> {
        match &self.rx().origin {
            Origin::Community { id, .. } => Some(vector_core::simd::hex::bytes_to_hex_32(id)),
            Origin::Dm => None,
        }
    }

    fn answered(&self) -> bool {
        self.inner.state.swap(ANSWERED, Ordering::AcqRel) == ANSWERED
    }

    async fn send(&self, resp: Response) -> Result<()> {
        if self.answered() {
            return Err(Error::Other("this interaction was already answered".into()));
        }
        bot::respond(self.rx(), resp).await.map(|_| ()).map_err(Error::Other)
    }

    /// Show the member it's working: "thinking" for a command, a spinner on the component.
    /// They then wait up to 15 minutes for the answer.
    pub async fn defer(&self) -> Result<()> {
        if self.inner.state.compare_exchange(OPEN, DEFERRED, Ordering::AcqRel, Ordering::Acquire).is_err() {
            return Ok(());
        }
        let update = self.kind() == InteractionKind::Component;
        bot::respond(self.rx(), Response::Defer { update }).await.map(|_| ()).map_err(Error::Other)
    }

    /// Change the message the component sits on, in place and with no "(edited)" mark: its text
    /// and its embeds and components (`None` removes them). On an ephemeral message, only the
    /// member sees the change.
    pub async fn update(&self, text: &str, ui: Option<Components>) -> Result<()> {
        let wire = match ui.filter(|u| !u.is_empty()) {
            Some(u) => Some(Wire::encode(&u).map_err(Error::Other)?),
            None => None,
        };
        if self.from_ephemeral() {
            return self.send(Response::Ephemeral { content: text.into(), components: wire, replace: true }).await;
        }
        let Some(message) = self.message() else {
            return Err(Error::Other("only a component's message can be updated".into()));
        };
        if self.answered() {
            return Err(Error::Other("this interaction was already answered".into()));
        }
        let channel = self.channel();
        match channel.kind {
            ChannelKind::Dm => VectorCore.update_dm(&channel.id, &message.id, text, wire.as_ref()).await.map(|_| ())?,
            ChannelKind::Community => VectorCore.update_community_message(&channel.id, &message.id, text, wire.as_ref()).await?,
        }
        bot::respond(self.rx(), Response::Ack { edit_id: None }).await.map(|_| ()).map_err(Error::Other)
    }

    /// Answer in the chat for everyone, as a reply to the component's message when there is one.
    /// Returns the new message's id.
    pub async fn reply(&self, text: &str, mut opts: PostOptions) -> Result<String> {
        if self.answered() {
            return Err(Error::Other("this interaction was already answered".into()));
        }
        if opts.reply_to.is_none() {
            opts.reply_to = self.message().map(|m| m.id.clone());
        }
        let id = self.channel().post(text, opts).await?;
        bot::respond(self.rx(), Response::Ack { edit_id: None }).await.map_err(Error::Other)?;
        Ok(id)
    }

    /// Answer only the member who acted. Never stored, and gone when they close the chat.
    pub async fn ephemeral(&self, text: &str, ui: Option<Components>) -> Result<()> {
        let components = match ui.filter(|u| !u.is_empty()) {
            Some(u) => Some(Wire::encode(&u).map_err(Error::Other)?),
            None => None,
        };
        self.send(Response::Ephemeral { content: text.into(), components, replace: false }).await
    }

    /// Send the member another private message after answering, like Discord's follow-ups. Before
    /// an answer it is the answer. Vector hears them for 15 minutes; with many interactions open
    /// at once, the oldest stop listening.
    pub async fn follow_up(&self, text: &str, ui: Option<Components>) -> Result<()> {
        if self.kind() == InteractionKind::Autocomplete {
            return Err(Error::Other("suggestions take no follow-up".into()));
        }
        let components = match ui.filter(|u| !u.is_empty()) {
            Some(u) => Some(Wire::encode(&u).map_err(Error::Other)?),
            None => None,
        };
        self.answered();
        bot::respond(self.rx(), Response::Ephemeral { content: text.into(), components, replace: false }).await.map(|_| ()).map_err(Error::Other)
    }

    /// Open your [activity](crate::VectorBot::activity): Vector offers the member to play it
    /// alone or with the chat, and posts nothing until they choose.
    pub async fn launch_activity(&self) -> Result<()> {
        if self.kind() == InteractionKind::Autocomplete {
            return Err(Error::Other("suggestions can't launch an activity".into()));
        }
        self.send(Response::Launch).await
    }

    /// Open a form; its answers come back as an interaction of kind [`InteractionKind::ModalSubmit`].
    pub async fn modal(&self, modal: Modal) -> Result<()> {
        vector_core::components::validate_modal(&modal).map_err(Error::Other)?;
        if self.kind() == InteractionKind::ModalSubmit {
            return Err(Error::Other("a modal can't open another modal".into()));
        }
        self.send(Response::Modal(modal)).await
    }

    /// Suggestions for the argument being typed (at most 25).
    pub async fn autocomplete(&self, choices: impl IntoIterator<Item = (String, String)>) -> Result<()> {
        let choices: Vec<Choice> = choices.into_iter().take(25).map(|(name, value)| Choice { name: name.into(), value: value.into() }).collect();
        self.send(Response::Autocomplete(choices)).await
    }

    /// Refuse, with an optional reason the member sees.
    pub async fn fail(&self, text: Option<&str>) -> Result<()> {
        self.send(Response::Fail { reason: FailReason::Error, text: text.map(Into::into) }).await
    }
}

//! Slash commands for bots — the SDK face of `vector_core::bot_interface`.
//!
//! Register commands with [`VectorBot::command`]; the SDK derives the Bot
//! Interface Manifest from the registrations and publishes it at listen start
//! (login relays + discovery indexers + every held community's relays), and
//! intercepts inbound messages whose content parses as a registered command —
//! matched commands run their handler and are CONSUMED (they never reach
//! `on_message`/`on_event`, mirroring how interaction frameworks separate
//! commands from chat).
//!
//! The wire format is just message content ("/roll 20") parsed against the
//! manifest — any client, no matter how old, can invoke a command by typing.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, RwLock};

use vector_core::bot_interface::{
    self, ArgSpec, ArgType, ArgValue, BotManifest, CommandSpec,
};
use vector_core::components::interaction::FileRef;

use crate::{IncomingMessage, VectorBot};

type CommandFuture = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;
type CommandHandler = Arc<dyn Fn(CommandCtx) -> CommandFuture + Send + Sync>;
type SuggestFuture = Pin<Box<dyn Future<Output = Vec<(String, String)>> + Send + 'static>>;
type SuggestHandler = Arc<dyn Fn(SuggestCtx) -> SuggestFuture + Send + Sync>;
type MenuHandler = Arc<dyn Fn(crate::ui::Interaction) -> CommandFuture + Send + Sync>;

/// One registered command: its manifest spec, the handler, and its arguments' suggesters.
struct Registration {
    /// `name`, `name sub` or `name group sub`; `spec` is named for its last word.
    path: String,
    spec: CommandSpec,
    handler: CommandHandler,
    suggest: Vec<(String, SuggestHandler)>,
}

/// A member is typing an argument that [suggests](CommandBuilder::autocomplete) values.
pub struct SuggestCtx {
    pub bot: VectorBot,
    /// Who is typing (npub).
    pub user: String,
    /// The argument being typed, and what's typed so far.
    pub arg: String,
    pub typed: String,
    args: HashMap<String, String>,
    channel: crate::Channel,
}

impl SuggestCtx {
    /// Another argument as typed so far, if any.
    pub fn str(&self, name: &str) -> Option<&str> {
        self.args.get(name).map(String::as_str).filter(|s| !s.is_empty())
    }

    /// Where they're typing: their DM with the bot, or the Community channel.
    pub fn channel(&self) -> crate::Channel {
        self.channel.clone()
    }
}

/// The bot's command table. Shared by every [`VectorBot`] clone. A Vec, not a
/// map: the manifest publishes commands in REGISTRATION order — the
/// arrangement is the bot author's choice and clients render it verbatim.
/// Registration order is code order, so the published event stays
/// deterministic across restarts.
#[derive(Default)]
pub(crate) struct CommandRegistry {
    commands: RwLock<Vec<Registration>>,
    /// What a command with subcommands, or a group, says of itself: path, description and permissions.
    groups: RwLock<Vec<(String, String, u64)>>,
    /// Forms opened straight from a button, by its custom_id.
    modals: RwLock<Vec<(String, crate::ui::Modal)>>,
    /// Commands in a member's or a message's menu.
    menus: RwLock<Vec<(bot_interface::MenuCommand, MenuHandler)>>,
    /// The Mini App a Launch answer opens.
    activity: RwLock<Option<String>>,
}

impl CommandRegistry {
    fn insert(&self, mut spec: CommandSpec, handler: CommandHandler, suggest: Vec<(String, SuggestHandler)>) -> Result<(), String> {
        let path = std::mem::take(&mut spec.name);
        spec.name = path.rsplit(' ').next().unwrap_or_default().to_string();
        let mut list = self.commands.write().unwrap_or_else(|e| e.into_inner());
        let under = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|rest| rest.is_empty() || rest.starts_with(' '));
        if list.iter().any(|r| under(&r.path, &path) || under(&path, &r.path)) {
            return Err("command name already registered".into());
        }
        list.push(Registration { path, spec, handler, suggest });
        let groups = self.groups.read().unwrap_or_else(|e| e.into_inner());
        let probe = BotManifest { v: 1, commands: tree(&list, &groups), modals: vec![], menus: vec![], activity: None };
        if let Err(e) = probe.validate() {
            list.pop();
            return Err(e);
        }
        Ok(())
    }

    fn insert_group(&self, path: &str, description: &str, permissions: u64) {
        let mut groups = self.groups.write().unwrap_or_else(|e| e.into_inner());
        groups.retain(|(p, ..)| p != path);
        groups.push((path.to_string(), description.to_string(), permissions));
    }

    /// The manifest derived from every registration, in registration order.
    pub(crate) fn manifest(&self) -> BotManifest {
        let list = self.commands.read().unwrap_or_else(|e| e.into_inner());
        let groups = self.groups.read().unwrap_or_else(|e| e.into_inner());
        let modals = self.modals.read().unwrap_or_else(|e| e.into_inner());
        BotManifest {
            v: 1,
            commands: tree(&list, &groups),
            modals: modals
                .iter()
                .filter_map(|(on, m)| Some(bot_interface::StaticModal { on: on.clone(), modal: vector_core::components::modal_to_text(m).ok()? }))
                .collect(),
            menus: self.menus.read().unwrap_or_else(|e| e.into_inner()).iter().map(|(m, _)| m.clone()).collect(),
            activity: self.activity.read().unwrap_or_else(|e| e.into_inner()).clone(),
        }
    }

    /// What the command at `path` asks of a member: its own permissions and its groups'.
    fn permissions_of(&self, path: &str) -> u64 {
        bot_interface::leaves(&self.manifest().commands).iter().find(|l| l.path == path).map_or(0, |l| l.permissions)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.commands.read().unwrap_or_else(|e| e.into_inner()).is_empty()
            && self.modals.read().unwrap_or_else(|e| e.into_inner()).is_empty()
            && self.menus.read().unwrap_or_else(|e| e.into_inner()).is_empty()
            && self.activity.read().unwrap_or_else(|e| e.into_inner()).is_none()
    }

    fn insert_modal(&self, on: &str, modal: crate::ui::Modal) -> Result<(), String> {
        let text = vector_core::components::modal_to_text(&modal)?;
        let mut list = self.modals.write().unwrap_or_else(|e| e.into_inner());
        if list.len() >= bot_interface::MAX_STATIC_MODALS {
            return Err(format!("too many forms (max {})", bot_interface::MAX_STATIC_MODALS));
        }
        if list.iter().any(|(o, _)| o == on) {
            return Err("that button already opens a form".into());
        }
        let probe = BotManifest { v: 1, commands: vec![], modals: vec![bot_interface::StaticModal { on: on.into(), modal: text }], menus: vec![], activity: None };
        probe.validate()?;
        list.push((on.to_string(), modal));
        vector_core::components::bot::set_static_modals(list.iter().map(|(_, m)| m.clone()));
        Ok(())
    }

    fn insert_menu(&self, menu: bot_interface::MenuCommand, handler: MenuHandler) -> Result<(), String> {
        let mut list = self.menus.write().unwrap_or_else(|e| e.into_inner());
        let mut probe = BotManifest { v: 1, commands: vec![], modals: vec![], menus: list.iter().map(|(m, _)| m.clone()).collect(), activity: None };
        probe.menus.push(menu.clone());
        probe.validate()?;
        list.push((menu, handler));
        Ok(())
    }

    /// The form the button `custom_id` opens, if one is registered.
    pub(crate) fn modal_on(&self, custom_id: &str) -> Option<crate::ui::Modal> {
        self.modals.read().unwrap_or_else(|e| e.into_inner()).iter().find(|(o, _)| o == custom_id).map(|(_, m)| m.clone())
    }
}

/// A context menu command just registered.
pub struct MenuRegistration {
    bot: VectorBot,
    name: String,
    target: bot_interface::MenuTarget,
}

impl MenuRegistration {
    /// The permissions a member needs to use it (`vector_core::community::roles::Permissions`
    /// bits), as [`CommandBuilder::default_member_permissions`].
    pub fn default_member_permissions(self, permissions: u64) -> Self {
        let mut menus = self.bot.commands().menus.write().unwrap_or_else(|e| e.into_inner());
        if let Some((m, _)) = menus.iter_mut().find(|(m, _)| m.name == self.name && m.target == self.target) {
            m.default_member_permissions = permissions;
        }
        drop(menus);
        self
    }
}

/// Everything a command handler needs: the triggering message, the typed
/// arguments, and the bot.
pub struct CommandCtx {
    pub bot: VectorBot,
    /// The invocation. A private run has no message in the chat: this one is built from the
    /// command and carries an empty id.
    pub msg: IncomingMessage,
    args: HashMap<String, ArgValue>,
    files: HashMap<String, FileRef>,
    ix: Option<crate::ui::Interaction>,
}

impl CommandCtx {
    /// A string-ish arg (String / User / Choice) by name, if provided.
    pub fn str(&self, name: &str) -> Option<&str> {
        self.args.get(name).map(|v| v.as_str()).filter(|s| !s.is_empty())
    }
    /// An integer arg by name, if provided.
    pub fn int(&self, name: &str) -> Option<i64> {
        self.args.get(name).and_then(|v| v.as_int())
    }
    /// A float arg by name (Int coerces), if provided.
    pub fn number(&self, name: &str) -> Option<f64> {
        self.args.get(name).and_then(|v| v.as_number())
    }
    /// A boolean arg by name, if provided.
    pub fn flag(&self, name: &str) -> Option<bool> {
        self.args.get(name).and_then(|v| v.as_bool())
    }
    /// The file attached to an [`attachment`](CommandBuilder::attachment) option; read it with
    /// [`download_file`](VectorBot::download_file).
    pub fn attachment(&self, name: &str) -> Option<&FileRef> {
        self.files.get(name)
    }
    /// Threaded reply to the invoking message. A private run answers only the member who ran it
    /// and returns an empty id; further replies reach them as follow-ups.
    pub async fn reply(&self, text: impl AsRef<str>) -> crate::Result<String> {
        match &self.ix {
            Some(ix) => ix.follow_up(text.as_ref(), None).await.map(|_| String::new()),
            None => self.msg.reply(text.as_ref()).await,
        }
    }

    /// The member ran it privately (an [`ephemeral`](CommandBuilder::ephemeral) command in a
    /// Vector client): nobody else saw the command, and nobody else sees the answer.
    pub fn is_private(&self) -> bool {
        self.ix.is_some()
    }

    /// A private run's interaction, to answer with components or open a modal instead of text.
    pub fn interaction(&self) -> Option<&crate::ui::Interaction> {
        self.ix.as_ref()
    }
}

/// Builder returned by [`VectorBot::command`]; finish with [`run`](Self::run).
pub struct CommandBuilder {
    bot: VectorBot,
    spec: CommandSpec,
    suggest: Vec<(String, SuggestHandler)>,
}

impl CommandBuilder {
    pub(crate) fn new(bot: VectorBot, name: &str, description: &str) -> Self {
        Self {
            bot,
            spec: CommandSpec { name: name.to_string(), description: description.to_string(), args: vec![], ephemeral: false, ..Default::default() },
            suggest: Vec::new(),
        }
    }

    fn push(mut self, name: &str, arg_type: ArgType, description: &str, required: bool, choices: Vec<String>) -> Self {
        self.spec.args.push(ArgSpec {
            name: name.to_string(),
            arg_type,
            description: description.to_string(),
            required,
            choices,
            autocomplete: false, ..Default::default()
        });
        self
    }

    /// Free-text argument. In trailing position it swallows the rest of the
    /// line ("/say hello there" → one value).
    pub fn string(self, name: &str, description: &str, required: bool) -> Self {
        self.push(name, ArgType::String, description, required, vec![])
    }
    /// Integer argument.
    pub fn int(self, name: &str, description: &str, required: bool) -> Self {
        self.push(name, ArgType::Int, description, required, vec![])
    }
    /// Float argument.
    pub fn number(self, name: &str, description: &str, required: bool) -> Self {
        self.push(name, ArgType::Number, description, required, vec![])
    }
    /// Boolean argument (true/false/yes/no/1/0).
    pub fn flag(self, name: &str, description: &str, required: bool) -> Self {
        self.push(name, ArgType::Bool, description, required, vec![])
    }
    /// An `npub1…` user argument.
    pub fn user(self, name: &str, description: &str, required: bool) -> Self {
        self.push(name, ArgType::User, description, required, vec![])
    }
    /// One-of-a-fixed-set argument (renders as a picker in clients).
    pub fn choice<S: Into<String>>(self, name: &str, description: &str, choices: impl IntoIterator<Item = S>, required: bool) -> Self {
        self.push(name, ArgType::Choice, description, required, choices.into_iter().map(Into::into).collect())
    }

    /// Suggest values for the text or number argument `arg` as the member types it, like
    /// Discord's autocomplete: return up to 25 `(label, value)` pairs. Panics at
    /// [`run`](Self::run) if no such argument comes before.
    ///
    /// ```no_run
    /// # fn ex(bot: vector_sdk::VectorBot) {
    /// bot.command("fruit", "Pick a fruit")
    ///     .string("name", "Which one", true)
    ///     .autocomplete("name", |ctx| async move {
    ///         ["apple", "banana", "cherry"].iter().filter(|f| f.starts_with(&ctx.typed)).map(|f| (f.to_string(), f.to_string())).collect()
    ///     })
    ///     .run(|ctx| async move { let _ = ctx.reply(format!("You picked {}", ctx.str("name").unwrap_or("?"))).await; });
    /// # }
    /// ```
    pub fn autocomplete<F, Fut>(mut self, arg: &str, suggest: F) -> Self
    where
        F: Fn(SuggestCtx) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Vec<(String, String)>> + Send + 'static,
    {
        match self.spec.args.iter_mut().find(|a| a.name == arg) {
            Some(a) => a.autocomplete = true,
            None => panic!("invalid command registration: no argument {arg:?} to suggest for"),
        }
        let handler: SuggestHandler = Arc::new(move |ctx| Box::pin(suggest(ctx)));
        self.suggest.push((arg.to_string(), handler));
        self
    }

    /// A file the member attaches, like Discord's attachment option. It travels encrypted to the
    /// bot alone, so the command turns private. Read it with [`CommandCtx::attachment`].
    pub fn attachment(mut self, name: &str, description: &str, required: bool) -> Self {
        self.spec.ephemeral = true;
        self = self.push(name, ArgType::String, description, required, vec![]);
        if let Some(a) = self.spec.args.last_mut() {
            a.attachment = true;
        }
        self
    }

    /// What the attachment `arg` may be: extensions (`.png`) or types (`image/*`). Panics if no
    /// such attachment comes before.
    pub fn file_types(mut self, arg: &str, types: &[&str]) -> Self {
        match self.spec.args.iter_mut().find(|a| a.name == arg && a.attachment) {
            Some(a) => a.file_types = types.iter().map(|t| t.to_string()).collect(),
            None => panic!("invalid command registration: no attachment {arg:?} to limit"),
        }
        self
    }

    /// The [`Permissions`](vector_core::community::roles::Permissions) bits a member needs in a
    /// Community, like Discord's `default_member_permissions`. Vector hides the command from
    /// members without them and the SDK refuses them. A DM asks for none.
    pub fn default_member_permissions(mut self, permissions: u64) -> Self {
        self.spec.default_member_permissions = permissions;
        self
    }

    /// Run privately: in Vector, nobody but the member sees the command or its answer, wherever
    /// they run it. Clients without private commands still send it as text.
    pub fn ephemeral(mut self) -> Self {
        self.spec.ephemeral = true;
        self
    }

    /// Register the handler. Panics on an invalid spec (bad name, duplicate,
    /// arg-order violation) — registration is developer code, fail loudly at
    /// startup rather than silently drop a command.
    pub fn run<F, Fut>(self, handler: F)
    where
        F: Fn(CommandCtx) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let handler: CommandHandler = Arc::new(move |ctx| Box::pin(handler(ctx)));
        if let Err(e) = self.bot.commands().insert(self.spec, handler, self.suggest) {
            panic!("invalid command registration: {e}");
        }
    }
}

impl VectorBot {
    /// Register a slash command. Chain typed args, then attach the handler:
    ///
    /// ```no_run
    /// # async fn ex(bot: vector_sdk::VectorBot) {
    /// bot.command("roll", "Roll a die")
    ///     .int("sides", "How many sides", false)
    ///     .run(|ctx| async move {
    ///         let sides = ctx.int("sides").unwrap_or(6);
    ///         let _ = ctx.reply(format!("🎲 you rolled a d{sides}")).await;
    ///     });
    /// # }
    /// ```
    ///
    /// The manifest publishes automatically at listen start; a matched inbound
    /// command runs its handler and never reaches `on_message`/`on_event`.
    ///
    /// A name with spaces is a subcommand, `"mod ban"`, or one in a group, `"mod roles add"`;
    /// describe what holds it with [`command_group`](Self::command_group).
    pub fn command(&self, name: &str, description: &str) -> CommandBuilder {
        CommandBuilder::new(self.clone(), name, description)
    }

    /// Describe a command that has subcommands (`"mod"`), or a group inside one (`"mod roles"`),
    /// and the permissions everything under it asks for (0 for everyone).
    ///
    /// ```no_run
    /// # fn ex(bot: vector_sdk::VectorBot) {
    /// bot.command_group("mod", "Moderation", vector_core::community::roles::Permissions::BAN);
    /// bot.command("mod ban", "Ban a member")
    ///     .user("member", "Who", true)
    ///     .run(|ctx| async move { let _ = ctx.reply(format!("Banning {}", ctx.str("member").unwrap_or("?"))).await; });
    /// # }
    /// ```
    pub fn command_group(&self, path: &str, description: &str, default_member_permissions: u64) {
        self.commands().insert_group(path, description, default_member_permissions);
    }

    /// Your Mini App, like a Discord Activity: an `https` link to its `.xdc`, published in the
    /// manifest. Answer an interaction with
    /// [`launch_activity`](crate::ui::Interaction::launch_activity) and Vector offers the member
    /// to play it alone or with the chat. Panics on a link that isn't `https` or `.xdc`.
    ///
    /// ```no_run
    /// # fn ex(bot: vector_sdk::VectorBot) {
    /// bot.activity("https://example.org/poker.xdc");
    /// bot.command("poker", "Start a table").ephemeral().run(|ctx| async move {
    ///     if let Some(ix) = ctx.interaction() {
    ///         let _ = ix.launch_activity().await;
    ///     }
    /// });
    /// # }
    /// ```
    pub fn activity(&self, url: &str) {
        if !bot_interface::activity_link_ok(url) {
            panic!("invalid activity: {url:?} is not an https link to an .xdc");
        }
        *self.commands().activity.write().unwrap_or_else(|e| e.into_inner()) = Some(url.to_string());
    }

    /// Open `modal` straight from the button `button_id`, with no round trip: Vector reads the
    /// form from the bot's manifest. Its answers arrive as an interaction of kind
    /// [`ModalSubmit`](crate::ui::InteractionKind::ModalSubmit); a client without the manifest
    /// still gets the form, opened for you when it presses the button. Panics on an invalid form,
    /// a button that already opens one, or more than 25.
    ///
    /// ```no_run
    /// # fn ex(bot: vector_sdk::VectorBot) {
    /// use vector_sdk::ui::{Modal, TextInput};
    /// bot.static_modal("feedback", Modal::new("feedback:form", "Feedback").input("What should we fix?", TextInput::paragraph("text")));
    /// # }
    /// ```
    pub fn static_modal(&self, button_id: &str, modal: crate::ui::Modal) {
        if let Err(e) = self.commands().insert_modal(button_id, modal) {
            panic!("invalid form registration: {e}");
        }
    }

    /// Add `name` to every message's menu in Vector, like Discord's message commands: the
    /// handler gets the interaction, whose [`message`](crate::ui::Interaction::message) is the
    /// one picked. Answer it as any interaction. Panics on a bad or repeated name, or past 15.
    ///
    /// ```no_run
    /// # fn ex(bot: vector_sdk::VectorBot) {
    /// bot.message_command("Count words", |ix| async move {
    ///     let words = ix.message().map_or(0, |m| m.content.split_whitespace().count());
    ///     let _ = ix.ephemeral(&format!("{words} words"), None).await;
    /// });
    /// # }
    /// ```
    pub fn message_command<F, Fut>(&self, name: &str, handler: F) -> MenuRegistration
    where
        F: Fn(crate::ui::Interaction) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.menu_command(name, bot_interface::MenuTarget::Message, handler)
    }

    /// Add `name` to every member's menu in Vector, like Discord's user commands: the handler
    /// gets the interaction, whose [`target_user`](crate::ui::Interaction::target_user) is the
    /// member picked. Panics on a bad or repeated name, or past 15.
    pub fn user_command<F, Fut>(&self, name: &str, handler: F) -> MenuRegistration
    where
        F: Fn(crate::ui::Interaction) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.menu_command(name, bot_interface::MenuTarget::User, handler)
    }

    fn menu_command<F, Fut>(&self, name: &str, target: bot_interface::MenuTarget, handler: F) -> MenuRegistration
    where
        F: Fn(crate::ui::Interaction) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let handler: MenuHandler = Arc::new(move |ix| Box::pin(handler(ix)));
        if let Err(e) = self.commands().insert_menu(bot_interface::MenuCommand { name: name.to_string(), target, default_member_permissions: 0 }, handler) {
            panic!("invalid menu command registration: {e}");
        }
        MenuRegistration { bot: self.clone(), name: name.to_string(), target }
    }

    /// The member aimed this slash command at a different bot, so it isn't yours to answer.
    /// [`on_message`](Self::on_message) never delivers one; [`on_event`](Self::on_event) does,
    /// since a moderator bot has to see everything, so check this before parsing `/` text there.
    /// A command typed without picking a bot is for whoever has it, and answers `false`.
    pub fn is_for_another_bot(&self, incoming: &IncomingMessage) -> bool {
        let addressed = &incoming.message.addressed_bots;
        !addressed.is_empty() && !addressed.iter().any(|n| n == self.npub()) && incoming.text().trim_start().starts_with('/')
    }

    /// Intercept `incoming` as a command if its content matches a registration.
    /// Returns true when consumed. A parse against the manifest that matches a
    /// NAME but fails typing/required checks replies with the error and still
    /// consumes — half-valid invocations shouldn't leak into chat handlers.
    pub(crate) fn try_command(&self, incoming: &IncomingMessage) -> bool {
        if incoming.is_mine() || self.commands().is_empty() {
            return false;
        }
        // Two bots may share a command name.
        if self.is_for_another_bot(incoming) {
            return false;
        }
        let content = incoming.text().trim();
        if !content.starts_with('/') {
            return false;
        }
        let manifest = self.commands().manifest();
        let Some(parsed) = bot_interface::parse_command_text(&manifest, content) else {
            return false; // unknown command → ordinary chat (may be for another bot)
        };
        let registry = self.commands();
        let list = registry.commands.read().unwrap_or_else(|e| e.into_inner());
        let Some(reg) = list.iter().find(|r| r.path == parsed.name) else { return false };
        let spec = reg.spec.clone();
        let handler = reg.handler.clone();
        drop(list);
        let permissions = registry.permissions_of(&parsed.name);

        let bot = self.clone();
        let incoming = incoming.clone();
        let mut parsed = parsed;
        // Typed text can't attach a file.
        parsed.args.retain(|(name, _)| !spec.args.iter().any(|a| a.attachment && a.name == *name));
        tokio::spawn(async move {
            if incoming.is_group && !holds(&incoming.channel(), &incoming.message.npub, permissions) {
                let _ = incoming.reply(NOT_ALLOWED).await;
                return;
            }
            match bot_interface::typed_args(&spec, &parsed) {
                Ok(args) => {
                    vector_core::log_info!("[CMD] /{} {:?}", parsed.name, parsed.args);
                    let ctx = CommandCtx { bot, msg: incoming, args, files: HashMap::new(), ix: None };
                    handler(ctx).await;
                }
                Err(e) => {
                    vector_core::log_info!("[CMD] /{} REJECTED ({e}) raw={:?}", parsed.name, parsed.args);
                    let usage = usage_line(&parsed.name, &spec);
                    // Canonical two-line error: `{arg}: {reason}` then `usage: {line}`.
                    // ASCII-only and split-on-first-newline parsable, so every
                    // implementation emits byte-identical text.
                    let _ = incoming.reply(&format!("{e}\nusage: {usage}")).await;
                }
            }
        });
        true
    }

    /// Run a private command, or open the form a button opens: answered here. Anything else is
    /// handed back for the event stream.
    pub(crate) fn try_private_command(&self, ix: crate::ui::Interaction) -> Option<crate::ui::Interaction> {
        use crate::ui::{FieldValue, InteractionKind};
        let form = (ix.kind() == InteractionKind::Component).then(|| self.commands().modal_on(ix.custom_id())).flatten();
        if let Some(modal) = form {
            tokio::spawn(async move {
                if let Err(e) = ix.modal(modal).await {
                    vector_core::log_warn!("[vector-sdk] form not opened: {e}");
                }
            });
            return None;
        }
        if ix.kind() == InteractionKind::Autocomplete {
            return self.suggest(ix);
        }
        if ix.kind() != InteractionKind::Command {
            return Some(ix);
        }
        if let Some(target) = ix.menu_target() {
            let found = {
                let list = self.commands().menus.read().unwrap_or_else(|e| e.into_inner());
                list.iter().find(|(m, _)| m.target == target && m.name == ix.custom_id()).map(|(m, h)| (m.default_member_permissions, h.clone()))
            };
            let Some((permissions, handler)) = found else { return Some(ix) };
            tokio::spawn(async move {
                if !allowed(&ix, permissions) {
                    let _ = ix.fail(Some(NOT_ALLOWED)).await;
                    return;
                }
                handler(ix).await
            });
            return None;
        }
        let found = {
            let list = self.commands().commands.read().unwrap_or_else(|e| e.into_inner());
            list.iter().find(|r| r.spec.ephemeral && r.path == ix.custom_id()).map(|r| (r.path.clone(), r.spec.clone(), r.handler.clone()))
        };
        let Some((path, spec, handler)) = found else { return Some(ix) };
        let permissions = self.commands().permissions_of(&path);
        let mut files = HashMap::new();
        let mut args = Vec::new();
        for f in ix.fields() {
            let Some(arg) = spec.args.iter().find(|a| *a.name == *f.custom_id) else { continue };
            match &f.value {
                FieldValue::Text(t) if !arg.attachment => args.push((arg.name.clone(), t.to_string())),
                FieldValue::Files(v) if arg.attachment => {
                    let types: Vec<Box<str>> = arg.file_types.iter().map(|t| t.as_str().into()).collect();
                    if let Some(file) = v.first().filter(|file| vector_core::components::bot::file_ok(file, &types)) {
                        args.push((arg.name.clone(), file.name.to_string()));
                        files.insert(arg.name.clone(), file.clone());
                    }
                }
                _ => {}
            }
        }
        let parsed = bot_interface::ParsedCommand { name: path, args };
        let bot = self.clone();
        tokio::spawn(async move {
            if !allowed(&ix, permissions) {
                let _ = ix.fail(Some(NOT_ALLOWED)).await;
                return;
            }
            match bot_interface::typed_args(&spec, &parsed) {
                Ok(args) => {
                    vector_core::log_info!("[CMD] private /{} {:?}", parsed.name, parsed.args);
                    let channel = ix.channel();
                    let message = crate::Message {
                        content: bot_interface::command_text(&parsed.name, &parsed.args),
                        npub: Some(ix.user()),
                        at: ix.at() * 1000,
                        ..Default::default()
                    };
                    let is_group = channel.kind() == crate::ChannelKind::Community;
                    let msg = IncomingMessage { chat_id: channel.id().to_string(), is_group, is_file: false, message };
                    handler(CommandCtx { bot, msg, args, files, ix: Some(ix) }).await;
                }
                Err(e) => {
                    let _ = ix.fail(Some(&format!("{e}\nusage: {}", usage_line(&parsed.name, &spec)))).await;
                }
            }
        });
        None
    }

    /// Answer a request for suggestions with the argument's suggester, if it has one.
    fn suggest(&self, ix: crate::ui::Interaction) -> Option<crate::ui::Interaction> {
        use crate::ui::FieldValue;
        let found = {
            let list = self.commands().commands.read().unwrap_or_else(|e| e.into_inner());
            list.iter().find(|r| r.path == ix.custom_id()).and_then(|r| {
                let arg = r.spec.args.get(ix.focused()? as usize)?;
                r.suggest.iter().find(|(n, _)| *n == arg.name).map(|(n, h)| (n.clone(), h.clone()))
            })
        };
        let Some((arg, handler)) = found else { return Some(ix) };
        // Suggestions can give away what the command guards.
        if !allowed(&ix, self.commands().permissions_of(ix.custom_id())) {
            return None;
        }
        let args: HashMap<String, String> = ix
            .fields()
            .iter()
            .filter_map(|f| match &f.value {
                FieldValue::Text(t) => Some((f.custom_id.to_string(), t.to_string())),
                _ => None,
            })
            .collect();
        let ctx = SuggestCtx { bot: self.clone(), user: ix.user(), typed: args.get(&arg).cloned().unwrap_or_default(), arg, args, channel: ix.channel() };
        tokio::spawn(async move {
            let choices = handler(ctx).await;
            if let Err(e) = ix.autocomplete(choices).await {
                vector_core::log_warn!("[vector-sdk] suggestions not sent: {e}");
            }
        });
        None
    }

    /// Build + publish the interface manifest over the widest useful reach:
    /// the connected (login) relays, the public discovery indexers, and every
    /// held community's relays — the same triple the bot-profile lesson taught
    /// (community relays are pool-isolated and Ditto drops stranger events, so
    /// the indexers are the reliable discovery path).
    pub(crate) async fn publish_interface_manifest(&self) {
        if self.commands().is_empty() {
            return;
        }
        let manifest = self.commands().manifest();
        let event = match vector_core::state::MY_SECRET_KEY.with_keys(|keys| manifest.to_event(keys)) {
            Some(Ok(event)) => event,
            Some(Err(e)) => return eprintln!("[vector-sdk] manifest signing failed: {e}"),
            None => return, // bunker identities sign remotely — manifest publish is a follow-up there
        };
        let mut relays: Vec<String> = DISCOVERY_RELAYS.iter().map(|s| s.to_string()).collect();
        if let Some(client) = vector_core::state::nostr_client() {
            relays.extend(client.relays().await.keys().map(|r| r.to_string()));
        }
        relays.extend(vector_core::db::community::held_community_relays().unwrap_or_default());
        relays.sort();
        relays.dedup();
        match bot_interface::publish_manifest_event(&event, &relays).await {
            Ok(n) => vector_core::log_info!("[vector-sdk] interface manifest ({} command(s)) stored on {n} relay(s)", manifest.commands.len()),
            Err(e) => eprintln!("[vector-sdk] manifest publish failed: {e}"),
        }
    }
}

/// Public relays that index addressable/replaceable events network-wide — the
/// reliable discovery path for a bot's manifest (and profile). One list shared
/// with the reader side (clients query these beside a chat's own relays), so
/// publish reach and lookup reach can't drift apart.
pub use vector_core::bot_interface::DISCOVERY_RELAYS;

const NOT_ALLOWED: &str = "You don't have permission to use this command.";

/// Whether `npub` holds every bit of `permissions` in `channel`. A roster that can't be read refuses.
fn holds(channel: &crate::Channel, npub: &Option<String>, permissions: u64) -> bool {
    permissions == 0 || npub.as_deref().is_some_and(|n| channel.permissions_of(n).is_ok_and(|p| p.0 & permissions == permissions))
}

/// [`holds`] for whoever acted; a DM asks for nothing.
fn allowed(ix: &crate::ui::Interaction, permissions: u64) -> bool {
    let channel = ix.channel();
    channel.kind() != crate::ChannelKind::Community || holds(&channel, &Some(ix.user()), permissions)
}

/// The registrations as the manifest's tree, in registration order.
fn tree(list: &[Registration], groups: &[(String, String, u64)]) -> Vec<CommandSpec> {
    let mut roots: Vec<CommandSpec> = Vec::new();
    for reg in list {
        let words: Vec<&str> = reg.path.split(' ').collect();
        let mut level = &mut roots;
        for depth in 1..words.len() {
            let path = words[..depth].join(" ");
            let name = words[depth - 1];
            let at = level.iter().position(|c| c.name == name).unwrap_or_else(|| {
                let (description, permissions) = groups.iter().find(|g| g.0 == path).map_or((name, 0), |g| (g.1.as_str(), g.2));
                level.push(CommandSpec { name: name.into(), description: description.into(), default_member_permissions: permissions, ..Default::default() });
                level.len() - 1
            });
            level = &mut level[at].subcommands;
        }
        level.push(reg.spec.clone());
    }
    roots
}

/// "/name <a:int> [b]" — the one-line usage hint for error replies.
fn usage_line(path: &str, spec: &CommandSpec) -> String {
    let mut out = format!("/{path}");
    for a in &spec.args {
        let ty = match a.arg_type {
            ArgType::String if a.attachment => "file",
            ArgType::String => "text",
            ArgType::Int => "int",
            ArgType::Number => "number",
            ArgType::Bool => "true|false",
            ArgType::User => "npub",
            ArgType::Choice => "choice",
        };
        if a.required {
            out.push_str(&format!(" <{}:{}>", a.name, ty));
        } else {
            out.push_str(&format!(" [{}:{}]", a.name, ty));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_builds_the_manifest_in_registration_order() {
        let reg = CommandRegistry::default();
        let noop: CommandHandler = Arc::new(|_| Box::pin(async {}));
        reg.insert(
            CommandSpec { name: "zeta".into(), description: "z".into(), args: vec![], ephemeral: false, ..Default::default() },
            noop.clone(),
            vec![],
        )
        .unwrap();
        reg.insert(
            CommandSpec {
                ephemeral: false,
                name: "alpha".into(),
                description: "a".into(),
                args: vec![ArgSpec {
                    name: "n".into(),
                    arg_type: ArgType::Int,
                    description: String::new(),
                    required: true,
                    choices: vec![],
                    autocomplete: false, ..Default::default()
                }],
                ..Default::default()
            },
            noop.clone(),
            vec![],
        )
        .unwrap();

        // The author registered zeta FIRST — the manifest keeps that arrangement
        // (clients render it verbatim; ordering is the creator's choice).
        let m = reg.manifest();
        m.validate().unwrap();
        assert_eq!(m.commands[0].name, "zeta");
        assert_eq!(m.commands[1].name, "alpha");

        // Duplicate name refused.
        assert!(reg
            .insert(CommandSpec { name: "alpha".into(), description: String::new(), args: vec![], ephemeral: false, ..Default::default() }, noop, vec![])
            .is_err());
    }

    #[test]
    fn subcommands_build_a_tree_and_parse_by_path() {
        let reg = CommandRegistry::default();
        let noop: CommandHandler = Arc::new(|_| Box::pin(async {}));
        let spec = |name: &str| CommandSpec { name: name.into(), description: "d".into(), ..Default::default() };
        reg.insert_group("mod", "Moderation", 16);
        for path in ["mod ban", "mod roles add", "mod roles remove", "ping"] {
            reg.insert(spec(path), noop.clone(), vec![]).unwrap();
        }
        // A command can't be both run and hold subcommands.
        assert!(reg.insert(spec("mod"), noop.clone(), vec![]).is_err());
        assert!(reg.insert(spec("ping pong"), noop.clone(), vec![]).is_err());
        assert!(reg.insert(spec("a b c d"), noop, vec![]).is_err());

        let m = reg.manifest();
        m.validate().unwrap();
        assert_eq!(m.commands.len(), 2);
        assert_eq!((m.commands[0].description.as_str(), m.commands[0].subcommands.len()), ("Moderation", 2));
        assert_eq!(reg.permissions_of("mod roles add"), 16);
        assert_eq!(reg.permissions_of("ping"), 0);
        assert!(m.command("mod").is_none() && m.command("mod roles").is_none());
        let parsed = bot_interface::parse_command_text(&m, "/Mod Roles ADD").unwrap();
        assert_eq!(parsed.name, "mod roles add");
        assert!(bot_interface::parse_command_text(&m, "/mod nope").is_none());
    }

    #[tokio::test]
    async fn recipient_tag_routes_commands() {
        use std::sync::atomic::{AtomicBool, Ordering};

        let ran = Arc::new(AtomicBool::new(false));
        let me = "npub1me000000000000000000000000000000000000000000000000000000".to_string();
        let bot = VectorBot { npub: me.clone(), ..VectorBot::test_stub() };
        let flag = ran.clone();
        bot.command("ping", "test").run(move |_ctx| {
            let flag = flag.clone();
            async move {
                flag.store(true, Ordering::SeqCst);
            }
        });

        let incoming = |bots: Vec<String>| crate::IncomingMessage {
            chat_id: "chan".into(),
            is_group: true,
            is_file: false,
            message: vector_core::Message {
                content: "/ping".into(),
                addressed_bots: bots,
                ..Default::default()
            },
        };

        // Tagged for another bot: neither run nor ours, even among several.
        assert!(!bot.try_command(&incoming(vec!["npub1other".into()])));
        assert!(bot.is_for_another_bot(&incoming(vec!["npub1other".into()])));
        assert!(!bot.is_for_another_bot(&incoming(vec!["npub1other".into(), me.clone()])));
        assert!(!bot.is_for_another_bot(&incoming(vec![])));
        // A tag alone doesn't hide ordinary chat.
        let mut chat = incoming(vec!["npub1other".into()]);
        chat.message.content = "ping".into();
        assert!(!bot.is_for_another_bot(&chat));
        // Tagged for us: consumed + handler runs.
        assert!(bot.try_command(&incoming(vec![me.clone()])));
        // Untagged broadcast: consumed.
        assert!(bot.try_command(&incoming(vec![])));
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert!(ran.load(Ordering::SeqCst));
    }

    #[test]
    fn usage_line_renders_required_and_optional() {
        let spec = CommandSpec {
            ephemeral: false,
            name: "roll".into(),
            description: String::new(),
            args: vec![
                ArgSpec { name: "sides".into(), arg_type: ArgType::Int, description: String::new(), required: true, choices: vec![], autocomplete: false, ..Default::default() },
                ArgSpec { name: "label".into(), arg_type: ArgType::String, description: String::new(), required: false, choices: vec![], autocomplete: false, ..Default::default() },
            ],
            ..Default::default()
        };
        assert_eq!(usage_line("roll", &spec), "/roll <sides:int> [label:text]");
    }
}

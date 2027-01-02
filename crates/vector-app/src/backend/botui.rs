//! A member's presses on a bot's components: sent privately, answered privately.

use vector_core::components::client::{self, Answered};
use vector_core::components::interaction::{FailReason, Interaction, InteractionKind, Response};
use vector_core::components::{Modal, Wire};

/// What a press came to, once the bot has finished answering.
pub enum Outcome {
    /// Done: any public change arrives as an update to the message.
    Done,
    /// A message only this member sees; `replace` swaps the private message pressed in.
    Ephemeral { id: String, content: String, wire: Option<Wire>, replace: bool },
    Modal(Modal),
    /// The bot's activity, by the link its manifest names.
    Launch(String),
    Failed(Option<String>),
}

/// What was pressed, picked or submitted, and where.
pub struct Press {
    pub chat: String,
    /// The message the component sits on: a public one, or a private answer's id.
    pub message: String,
    pub bot: String,
    pub ephemeral: bool,
    pub kind: InteractionKind,
    pub custom_id: String,
    pub component_type: u8,
    pub values: Vec<String>,
    pub fields: Vec<vector_core::components::interaction::Field>,
    /// Files to encrypt and upload before sending, each list one field.
    pub uploads: Vec<(Box<str>, Vec<(std::path::PathBuf, String)>)>,
}

/// A press's outcome, and where its follow-ups arrive when the bot may send some.
pub struct Pressed {
    pub outcome: Outcome,
    pub more: Option<tokio::sync::mpsc::Receiver<Answered>>,
}

impl From<Outcome> for Pressed {
    fn from(outcome: Outcome) -> Self {
        Pressed { outcome, more: None }
    }
}

/// A follow-up's private message.
pub fn follow_up(a: Answered) -> Option<(String, String, Option<Wire>)> {
    let Answered::Answer(a) = a else { return None };
    match a.response {
        Response::Ephemeral { content, components, .. } => Some((a.id.to_hex(), content.into(), components)),
        _ => None,
    }
}

pub async fn press(p: Press) -> Pressed {
    let Ok(bot) = nostr_sdk::prelude::PublicKey::parse(&p.bot) else { return Outcome::Failed(None).into() };
    // A form in the bot's manifest opens at once; only its answers go to the bot.
    if p.kind == InteractionKind::Component
        && matches!(p.component_type, 2 | 26)
        && let Some(form) = vector_core::bot_interface::stored_modal(&bot.to_hex(), &p.custom_id)
    {
        return Outcome::Modal(form).into();
    }
    let mut ix = Interaction::new(p.kind, &p.custom_id);
    ix.component_type = p.component_type;
    ix.message_id = vector_core::simd::hex::hex_to_bytes_32_checked(&p.message);
    ix.ephemeral_source = p.ephemeral;
    ix.values = p.values.into_iter().map(Into::into).collect();
    ix.fields = p.fields;
    if !p.uploads.is_empty() {
        match upload_files(p.uploads).await {
            Ok(files) => ix.fields.extend(files),
            Err(e) => return Outcome::Failed(Some(e)).into(),
        }
    }
    let mut rx = match client::send_in(&p.chat, ix, bot).await {
        Ok(rx) => rx,
        Err(e) => return Outcome::Failed(Some(e)).into(),
    };
    while let Some(a) = rx.recv().await {
        let Answered::Answer(answer) = a else { return Outcome::Failed(None).into() };
        let followable = matches!(answer.response, Response::Ack { .. } | Response::Ephemeral { .. });
        let outcome = match answer.response {
            Response::Defer { .. } => continue,
            Response::Ack { .. } => Outcome::Done,
            Response::Ephemeral { content, components, replace } => {
                Outcome::Ephemeral { id: answer.id.to_hex(), content: content.into(), wire: components, replace }
            }
            Response::Modal(m) => Outcome::Modal(m),
            Response::Fail { reason, text } => Outcome::Failed(text.map(Into::into).or_else(|| why(reason))),
            Response::Autocomplete(_) => Outcome::Done,
            Response::Launch => vector_core::bot_interface::stored_activity(&bot.to_hex()).map_or(Outcome::Failed(None), Outcome::Launch),
        };
        return Pressed { outcome, more: followable.then_some(rx) };
    }
    Outcome::Failed(None).into()
}

/// The bot's suggestions for argument `focused` of `/command`, given what is typed so far:
/// `(label, value)` pairs, none when it doesn't answer.
pub async fn suggest(chat: String, bot: String, command: String, args: Vec<(String, String)>, focused: u8) -> Vec<(String, String)> {
    let Ok(bot) = nostr_sdk::prelude::PublicKey::parse(&bot) else { return Vec::new() };
    let mut ix = Interaction::new(InteractionKind::Autocomplete, &command);
    ix.focused = Some(focused);
    ix.fields = args
        .into_iter()
        .map(|(k, v)| vector_core::components::interaction::Field { custom_id: k.into(), value: vector_core::components::interaction::FieldValue::Text(v.into()) })
        .collect();
    let Ok(mut rx) = client::send_in(&chat, ix, bot).await else { return Vec::new() };
    while let Some(Answered::Answer(answer)) = rx.recv().await {
        match answer.response {
            Response::Defer { .. } => continue,
            Response::Autocomplete(choices) => return choices.into_iter().map(|c| (c.name.into(), c.value.into())).collect(),
            _ => break,
        }
    }
    Vec::new()
}

/// Each upload's files, encrypted and on Blossom, as the fields a form sends.
pub async fn upload_files(uploads: Vec<(Box<str>, Vec<(std::path::PathBuf, String)>)>) -> Result<Vec<vector_core::components::interaction::Field>, String> {
    use vector_core::components::interaction::{Field, FieldValue};
    let mut out = Vec::with_capacity(uploads.len());
    for (custom_id, files) in uploads {
        let mut refs = Vec::with_capacity(files.len());
        for (path, name) in files {
            let bytes = super::pasted::read(&path).map_err(|e| e.to_string())?;
            refs.push(vector_core::components::client::upload_file(&name, bytes.to_vec()).await?);
        }
        out.push(Field { custom_id, value: FieldValue::Files(refs) });
    }
    Ok(out)
}

fn why(reason: FailReason) -> Option<String> {
    match reason {
        FailReason::RateLimited => Some(crate::t::bot_rate_limited().to_string()),
        FailReason::Gone | FailReason::Stale => Some(crate::t::bot_gone().to_string()),
        _ => None,
    }
}

/// Whether a bot's pictures load on sight: only where the fetch hides the member from the
/// bot's host, through their media proxy or an anonymity network that really reaches clearnet.
pub async fn pictures_proxied() -> bool {
    if vector_core::proxy::enabled() && vector_core::proxy::server_offering(vector_core::proxy::PROXY_EXT).await.is_some() {
        return true;
    }
    use vector_core::transport::{self, Kind};
    matches!(transport::preference(), Some(Kind::Tor | Kind::I2p))
        && matches!(transport::state(), transport::TransportState::Active { .. })
        && transport::route_view("https://example.com/").class == "exit"
}

/// A host that lives inside the chosen anonymity network, so fetching it reveals nothing.
pub fn inside_network(url: &str) -> bool {
    use vector_core::transport;
    matches!(transport::state(), transport::TransportState::Active { .. })
        && matches!(transport::route_view(url).class.as_str(), "native" | "twin")
}

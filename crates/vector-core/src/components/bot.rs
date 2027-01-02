//! A bot's side of interactions: the addresses members reach it on, the checks each one passes
//! before a handler sees it, and the private answers.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use nostr_sdk::prelude::*;

use super::interaction::{self, FailReason, FieldValue, Interaction, InteractionKind, Response, DEFER_WINDOW_SECS, MAX_AGE_SECS};
use super::{Component, Components, Modal, Wire};
use crate::community::v2::community::CommunityV2;
use crate::event_handler::InboundEventHandler;
use crate::types::Message;

static ENABLED: AtomicBool = AtomicBool::new(false);

/// Take interactions from here on. A bot runtime turns this on before anything loads a
/// Community, so the addresses it listens on include its own.
pub fn enable() {
    ENABLED.store(true, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Per user: at most this many interactions in [`RATE_WINDOW_MS`].
pub const RATE_LIMIT: usize = 5;
/// Suggestions as a member types have their own budget, so typing never blocks a press.
pub const AUTOCOMPLETE_LIMIT: usize = 20;
pub const RATE_WINDOW_MS: u64 = 5_000;
/// A clock this far ahead of ours is still believed.
const SKEW_SECS: u64 = 60;
/// Ephemeral messages and open modals remembered per account.
const REMEMBERED: usize = 4_096;

/// This account's interaction address in `c`, when it takes interactions.
pub fn community_keys(c: &CommunityV2) -> Option<Keys> {
    if !enabled() {
        return None;
    }
    let me = crate::state::my_public_key()?;
    Some(crate::community::v2::derive::interaction_group_key(&c.community_root, c.id(), &me.to_bytes(), c.root_epoch).keys().clone())
}

/// Where an interaction came from, and where its answers go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    Dm,
    Community { id: [u8; 32], relays: Vec<String> },
}

/// An interaction that passed every check.
#[derive(Clone, Debug)]
pub struct Received {
    pub user: PublicKey,
    /// When the user acted (unix secs).
    pub at: u64,
    pub interaction: Interaction,
    pub origin: Origin,
    /// The user's npub for a DM, the Channel id (hex) in a Community.
    pub chat_id: String,
    /// The message the component sits on, as it is now; `None` for an ephemeral one.
    pub message: Option<Message>,
    /// The tree the component was found in.
    pub components: Option<Components>,
}

struct Shown {
    user: [u8; 32],
    wire: Wire,
    at: u64,
}

#[derive(Default)]
struct Memory {
    /// Request ids seen, with when: a replayed wrap is dropped.
    seen: HashMap<[u8; 16], u64>,
    /// Recent interactions by user, and whether they were suggestions.
    rate: HashMap<([u8; 32], bool), VecDeque<u64>>,
    /// Ephemeral messages with components, by the answer's rumor id.
    ephemeral: HashMap<[u8; 32], Shown>,
    /// Modals open on a user's screen, by user and custom_id.
    modals: HashMap<([u8; 32], Box<str>), (Modal, u64)>,
}

impl Memory {
    fn prune(&mut self, now: u64) {
        self.seen.retain(|_, at| *at + MAX_AGE_SECS + SKEW_SECS >= now);
        self.ephemeral.retain(|_, s| s.at + DEFER_WINDOW_SECS >= now);
        self.modals.retain(|_, (_, at)| *at + DEFER_WINDOW_SECS >= now);
        let window = RATE_WINDOW_MS / 1000 + 1;
        self.rate.retain(|_, q| q.back().is_some_and(|ms| ms / 1000 + window >= now));
    }
}

struct BotMemory;
fn memory() -> Arc<Mutex<Memory>> {
    crate::db::current_session().scoped::<BotMemory, _>()
}

struct StaticModals;
fn static_modals() -> Arc<Mutex<HashMap<Box<str>, Modal>>> {
    crate::db::current_session().scoped::<StaticModals, _>()
}

/// The forms this bot's manifest opens with no round trip: a submit of one is checked against it.
pub fn set_static_modals(forms: impl IntoIterator<Item = Modal>) {
    let map = static_modals();
    let mut map = map.lock().unwrap_or_else(|e| e.into_inner());
    map.clear();
    map.extend(forms.into_iter().map(|m| (m.custom_id.clone(), m)));
}

/// Open and check an interaction wrap, then hand it to `handler`. A failed check is answered with
/// why; a wrap that cannot be opened, is too old, or replays one already seen is dropped.
pub async fn receive(wrap: Event, community: Option<&CommunityV2>, handler: &dyn InboundEventHandler) {
    let Some(me) = crate::state::my_public_key() else { return };
    let Ok((user, at, ix)) = interaction::open_interaction(&wrap, &me).await else { return };
    let origin = match community {
        Some(c) => Origin::Community { id: c.id().0, relays: c.relays.clone() },
        None => Origin::Dm,
    };
    match check(user, at, ix.clone(), origin.clone(), community).await {
        Ok(Some(received)) => handler.on_interaction(received),
        Ok(None) => {}
        Err(reason) => {
            let refused = Received { user, at, interaction: ix, origin, chat_id: String::new(), message: None, components: None };
            if let Err(e) = respond(&refused, Response::Fail { reason, text: None }).await {
                crate::log_warn!("[components] refusal not sent: {e}");
            }
        }
    }
}

async fn check(user: PublicKey, at: u64, ix: Interaction, origin: Origin, community: Option<&CommunityV2>) -> Result<Option<Received>, FailReason> {
    let now = crate::clock::now_secs();
    if at + MAX_AGE_SECS < now || at > now + SKEW_SECS {
        return Ok(None);
    }
    {
        let mem = memory();
        let mut mem = mem.lock().unwrap_or_else(|e| e.into_inner());
        if mem.seen.len() > REMEMBERED {
            mem.prune(now);
        }
        if mem.seen.insert(ix.request_id, at).is_some() {
            return Ok(None);
        }
        let now_ms = crate::clock::now_ms();
        let suggest = ix.kind == InteractionKind::Autocomplete;
        let q = mem.rate.entry((user.to_bytes(), suggest)).or_default();
        while q.front().is_some_and(|t| t + RATE_WINDOW_MS <= now_ms) {
            q.pop_front();
        }
        if q.len() >= if suggest { AUTOCOMPLETE_LIMIT } else { RATE_LIMIT } {
            return Err(FailReason::RateLimited);
        }
        q.push_back(now_ms);
    }

    let chat_id = match community {
        None => {
            if ix.community.is_some() || ix.channel.is_some() {
                return Err(FailReason::Invalid);
            }
            user.to_bech32().map_err(|_| FailReason::Invalid)?
        }
        Some(c) => {
            if ix.community != Some(c.id().0) {
                return Err(FailReason::Invalid);
            }
            if crate::db::community::is_author_banned_in(&c.id().0, &user) {
                return Err(FailReason::Forbidden);
            }
            let channel = ix.channel.filter(|ch| c.channels.iter().any(|x| x.id.0 == *ch)).ok_or(FailReason::Invalid)?;
            crate::simd::hex::bytes_to_hex_32(&channel)
        }
    };

    let (message, components) = match ix.kind {
        InteractionKind::Component => {
            let id = ix.message_id.ok_or(FailReason::Invalid)?;
            let (message, tree) = if ix.ephemeral_source {
                let mem = memory();
                let mem = mem.lock().unwrap_or_else(|e| e.into_inner());
                let shown = mem.ephemeral.get(&id).filter(|s| s.user == user.to_bytes()).ok_or(FailReason::Gone)?;
                (None, shown.wire.tree())
            } else {
                let message = find_message(&crate::simd::hex::bytes_to_hex_32(&id), &chat_id, true).await?;
                let tree = message.components.as_ref().ok_or(FailReason::Gone)?.tree();
                (Some(message), tree)
            };
            check_component(&tree, &ix)?;
            (message, Some(tree))
        }
        InteractionKind::ModalSubmit => {
            let remembered = {
                let mem = memory();
                let mut mem = mem.lock().unwrap_or_else(|e| e.into_inner());
                mem.modals.remove(&(user.to_bytes(), ix.custom_id.clone())).map(|(m, _)| m)
            };
            let modal = remembered.or_else(|| static_modals().lock().unwrap_or_else(|e| e.into_inner()).get(&ix.custom_id).cloned());
            check_modal(&modal.ok_or(FailReason::Gone)?, &ix)?;
            let message = match ix.message_id.filter(|_| !ix.ephemeral_source) {
                Some(id) => find_message(&crate::simd::hex::bytes_to_hex_32(&id), &chat_id, true).await.ok(),
                None => None,
            };
            (message, None)
        }
        InteractionKind::Command => {
            check_command(&ix)?;
            let message = match ix.message_id {
                Some(id) => Some(find_message(&crate::simd::hex::bytes_to_hex_32(&id), &chat_id, false).await?),
                None => None,
            };
            (message, None)
        }
        InteractionKind::Autocomplete => {
            check_command(&ix)?;
            if ix.focused.is_none_or(|f| f as usize >= crate::bot_interface::MAX_ARGS) {
                return Err(FailReason::Invalid);
            }
            (None, None)
        }
    };
    Ok(Some(Received { user, at, interaction: ix, origin, chat_id, message, components }))
}

/// A message in `chat_id` as it is now; `own` asks for one of this account's.
async fn find_message(id: &str, chat_id: &str, own: bool) -> Result<Message, FailReason> {
    let resident = crate::state::STATE.lock().await.find_message(id).map(|(c, m)| (c.id.clone(), m));
    let (chat, message) = match resident {
        Some(found) => found,
        None => crate::db::events::get_message_by_id(id).await.ok().flatten().ok_or(FailReason::Gone)?,
    };
    if chat != chat_id || (own && !message.mine) {
        return Err(FailReason::Invalid);
    }
    Ok(message)
}

fn bounded(n: usize, min: u8, max: u8) -> bool {
    n >= min as usize && n <= max as usize
}

fn entity_id(v: &str) -> bool {
    v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The component fired exists, is enabled, and the values are ones it offers.
pub fn check_component(tree: &Components, ix: &Interaction) -> Result<(), FailReason> {
    let c = tree.find(&ix.custom_id).ok_or(FailReason::Gone)?;
    if c.kind() != ix.component_type {
        return Err(FailReason::Invalid);
    }
    if c.is_disabled() {
        return Err(FailReason::Gone);
    }
    let unique = |v: &[Box<str>]| v.iter().enumerate().all(|(i, a)| !v[..i].contains(a));
    let ok = match c {
        Component::Button(_) | Component::MenuItem(_) => ix.values.is_empty(),
        Component::StringSelect(s) => {
            bounded(ix.values.len(), s.min_values, s.max_values)
                && unique(&ix.values)
                && ix.values.iter().all(|v| s.options.iter().any(|o| o.value == *v))
        }
        Component::EntitySelect(s) => bounded(ix.values.len(), s.min_values, s.max_values) && unique(&ix.values) && ix.values.iter().all(|v| entity_id(v)),
        _ => false,
    };
    ok.then_some(()).ok_or(FailReason::Invalid)
}

/// A private command, or a request for suggestions, carries its arguments as named text fields,
/// each at most once; the bot's own manifest types them. A menu command names its target: a
/// member, or a message.
pub fn check_command(ix: &Interaction) -> Result<(), FailReason> {
    use crate::bot_interface::{MAX_ARGS, MAX_ARG_VALUE_LEN, MAX_COMMAND_PATH, MAX_NAME_LEN};
    // Discord's command types: 1 typed, 2 from a member's menu, 3 from a message's.
    let target = match ix.component_type {
        0 | 1 => ix.values.is_empty() && ix.message_id.is_none(),
        2 => ix.kind == InteractionKind::Command && ix.values.len() == 1 && entity_id(&ix.values[0]) && ix.message_id.is_none() && ix.fields.is_empty(),
        3 => ix.kind == InteractionKind::Command && ix.values.is_empty() && ix.message_id.is_some() && ix.fields.is_empty(),
        _ => false,
    };
    let ok = target
        && ix.custom_id.chars().count() <= if ix.component_type < 2 { MAX_COMMAND_PATH } else { MAX_NAME_LEN }
        && ix.fields.len() <= MAX_ARGS
        && ix.fields.iter().enumerate().all(|(i, f)| {
            !ix.fields[..i].iter().any(|g| g.custom_id == f.custom_id)
                && match &f.value {
                    FieldValue::Text(t) => t.len() <= MAX_ARG_VALUE_LEN,
                    // An attachment option: one file, only on a command that is run.
                    FieldValue::Files(v) => ix.kind == InteractionKind::Command && v.len() == 1 && file_ok(&v[0], &[]),
                    _ => false,
                }
        });
    ok.then_some(()).ok_or(FailReason::Invalid)
}

/// Whether a file upload that names `types` (`.pdf`, `image/png`, `image/*`) takes this file;
/// one that names none takes any.
pub fn file_type_ok(name: &str, mime: &str, types: &[Box<str>]) -> bool {
    types.is_empty()
        || types.iter().any(|t| match t.strip_suffix("/*") {
            Some(family) => mime.split('/').next().is_some_and(|m| m.eq_ignore_ascii_case(family)),
            None if t.starts_with('.') => name.len() > t.len() && name.get(name.len() - t.len()..).is_some_and(|e| e.eq_ignore_ascii_case(t)),
            None => mime.eq_ignore_ascii_case(t),
        })
}

/// A form's file: an `https` Blossom link, a plain name and type, within the size cap, and of a
/// type the upload takes.
pub fn file_ok(f: &crate::components::interaction::FileRef, types: &[Box<str>]) -> bool {
    let name = f.name.chars().count();
    let typed = file_type_ok(&f.name, &f.mime, types);
    f.url.len() <= 1024
        && f.url.starts_with("https://")
        && crate::blossom::blob_hash(&f.url).is_some()
        && (1..=255).contains(&name)
        && !f.name.chars().any(|c| c.is_control() || c == '/' || c == '\\')
        && f.mime.len() <= 127
        && f.size <= crate::components::MAX_FORM_FILE_BYTES
        && typed
}

/// Every answer belongs to an input the modal has, within its bounds, and none required is missing.
pub fn check_modal(modal: &Modal, ix: &Interaction) -> Result<(), FailReason> {
    let tree = Components { components: modal.components.clone(), ..Default::default() };
    let unique = |v: &[Box<str>]| v.iter().enumerate().all(|(i, a)| !v[..i].contains(a));
    for (i, f) in ix.fields.iter().enumerate() {
        if ix.fields[..i].iter().any(|g| g.custom_id == f.custom_id) {
            return Err(FailReason::Invalid);
        }
        let input = tree.find(&f.custom_id).ok_or(FailReason::Invalid)?;
        let ok = match (input, &f.value) {
            (Component::TextInput(t), FieldValue::Text(s)) => {
                let n = s.chars().count();
                n >= t.min_length.unwrap_or(0) as usize && n <= t.max_length.unwrap_or(4_000) as usize && !(t.required && n == 0)
            }
            (Component::StringSelect(s), FieldValue::Values(v)) => {
                bounded(v.len(), s.min_values, s.max_values) && unique(v) && v.iter().all(|x| s.options.iter().any(|o| o.value == *x))
            }
            (Component::EntitySelect(s), FieldValue::Values(v)) => bounded(v.len(), s.min_values, s.max_values) && unique(v) && v.iter().all(|x| entity_id(x)),
            (Component::RadioGroup { options, required, .. }, FieldValue::Values(v)) => {
                v.len() <= 1 && !(*required && v.is_empty()) && v.iter().all(|x| options.iter().any(|o| o.value == *x))
            }
            (Component::CheckboxGroup { options, min_values, max_values, .. }, FieldValue::Values(v)) => {
                bounded(v.len(), *min_values, *max_values) && unique(v) && v.iter().all(|x| options.iter().any(|o| o.value == *x))
            }
            (Component::FileUpload { min_values, max_values, file_types, .. }, FieldValue::Files(v)) => {
                bounded(v.len(), *min_values, *max_values) && v.iter().all(|f| file_ok(f, file_types))
            }
            (Component::Checkbox { .. }, FieldValue::Checked(_)) => true,
            (Component::ColorPicker { .. }, FieldValue::Color(c)) => *c <= 0xFF_FFFF,
            _ => false,
        };
        if !ok {
            return Err(FailReason::Invalid);
        }
    }
    let mut missing = false;
    for c in &modal.components {
        c.walk(&mut |c| {
            let required = match c {
                Component::TextInput(t) => t.required,
                Component::StringSelect(s) => s.required,
                Component::EntitySelect(s) => s.required,
                Component::RadioGroup { required, .. }
                | Component::CheckboxGroup { required, .. }
                | Component::FileUpload { required, .. }
                | Component::ColorPicker { required, .. } => *required,
                _ => false,
            };
            if required && !ix.fields.iter().any(|f| Some(&*f.custom_id) == c.custom_id()) {
                missing = true;
            }
        });
    }
    if missing {
        return Err(FailReason::Invalid);
    }
    Ok(())
}

/// Answer `to` privately: only the user who acted can open it. Returns the answer's id, which
/// names an ephemeral message when a later click on it comes back.
pub async fn respond(to: &Received, resp: Response) -> Result<EventId, String> {
    let client = crate::state::nostr_client().ok_or("not connected")?;
    let (wrap, id) = interaction::response_wrap(&resp, &to.interaction).await?;
    {
        let now = crate::clock::now_secs();
        let mem = memory();
        let mut mem = mem.lock().unwrap_or_else(|e| e.into_inner());
        let full = mem.ephemeral.len() + mem.modals.len() > REMEMBERED;
        if full {
            mem.prune(now);
        }
        let user = to.user.to_bytes();
        match &resp {
            Response::Ephemeral { components: Some(wire), .. } if mem.ephemeral.len() < REMEMBERED => {
                mem.ephemeral.insert(id.to_bytes(), Shown { user, wire: wire.clone(), at: now });
            }
            Response::Modal(m) if mem.modals.len() < REMEMBERED => {
                mem.modals.insert((user, m.custom_id.clone()), (m.clone(), now));
            }
            _ => {}
        }
    }
    let relays = match &to.origin {
        Origin::Dm => crate::inbox_relays::inbox_of(&client, &crate::state::my_public_key().ok_or("not logged in")?).await,
        Origin::Community { relays, .. } => relays.clone(),
    };
    let urls: Vec<RelayUrl> = relays.iter().filter_map(|r| RelayUrl::parse(r).ok()).collect();
    // A member waits on this answer, so a refusal (a relay's burst cap, a dropped socket) is
    // tried again a few times inside their wait rather than lost.
    let mut wait = std::time::Duration::from_millis(250);
    for attempt in 0..ANSWER_ATTEMPTS {
        let out = crate::inbox_relays::send_event_first_ok(&client, urls.clone(), &wrap).await.map_err(|e| e.to_string());
        if out.as_ref().is_ok_and(|o| !o.success.is_empty()) {
            return Ok(id);
        }
        if attempt + 1 == ANSWER_ATTEMPTS {
            return Err(out.err().unwrap_or_else(|| "no relay took the answer".into()));
        }
        let jitter = std::time::Duration::from_millis(rand::random::<u64>() % 250);
        crate::rt::time::sleep(wait + jitter).await;
        wait *= 3;
    }
    unreachable!("the last attempt returns")
}

/// Tries to publish an answer: spaced 0.25 s, 0.75 s and 2.25 s (plus jitter), inside the 6 s a
/// member waits for a first answer.
const ANSWER_ATTEMPTS: usize = 4;

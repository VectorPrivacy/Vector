//! What a message we sent rings, and reading one that rang here.

use std::collections::HashMap;
use std::time::Duration;

use nostr_sdk::prelude::*;
use vector_push::bell::keys::{cut, K};
use vector_push::bell::member::{self, Kept, Saying};
use vector_push::bell::wire::{Answer, Op, Refusal, Whom, MAX_NAMED, SAID_FILE, SAID_TEXT};

use super::{authority, link, phone, Which};
use crate::community::roles::Permissions;
use crate::community::v2::chat::ChatEvent;
use crate::community::v2::community::CommunityV2;
use crate::community::ChannelId;
use crate::simd::hex::{bytes_to_hex_32, bytes_to_hex_string, hex_to_bytes_32_checked};
use crate::types::Message;

/// Upper bound of the wait between a message reaching its relays and its ring, as DMs have, so
/// the two aren't paired by when they arrive.
const JITTER_MS: u64 = 4_000;
/// How long the pusher's word that nobody wants every message is taken for.
const BOARD: Duration = Duration::from_secs(600);
/// The most Roles one message rings.
const MAX_ROLES: usize = 50;

struct Boards;
type Board = std::sync::Mutex<HashMap<K, (web_time::Instant, bool)>>;

/// What the pusher said of an address: whether anyone there wants every message.
pub(super) fn note_board(addr: K, all: bool) {
    let boards = crate::db::current_session().scoped::<Boards, Board>();
    let mut b = boards.lock().unwrap_or_else(|e| e.into_inner());
    b.retain(|_, (at, _)| at.elapsed() < BOARD);
    b.insert(addr, (web_time::Instant::now(), all));
}

/// Whether an ordinary message at `addr` is worth sending: unless told otherwise lately, yes.
fn wants_all(addr: &K) -> bool {
    let boards = crate::db::current_session().scoped::<Boards, Board>();
    let b = boards.lock().unwrap_or_else(|e| e.into_inner());
    b.get(addr).filter(|(at, _)| at.elapsed() < BOARD).is_none_or(|(_, all)| *all)
}

/// Whom a message calls, before a line's own names for them.
#[derive(Debug, Default, PartialEq, Eq)]
struct Called {
    people: Vec<PublicKey>,
    roles: Vec<String>,
    everyone: bool,
}

fn called(c: &CommunityV2, m: &Message, me: &PublicKey) -> Called {
    let cid = bytes_to_hex_32(&c.id().0);
    let owner = c.owner().ok().map(|o| o.to_hex());
    let roster = crate::db::community::get_community_roles(&cid).unwrap_or_default();
    let author_of = |id: &str| crate::db::events::event_author(id).ok().flatten();
    let answered = (!m.replied_to.is_empty()).then(|| m.replied_to_npub.clone().or_else(|| author_of(&m.replied_to))).flatten();
    let opened = m.thread.as_deref().and_then(author_of);
    let named = m.mentioned_npubs();
    let mut people: Vec<PublicKey> = Vec::new();
    // Who it answers comes first: a long list of names is what gets cut.
    for npub in answered.iter().chain(opened.iter()).map(String::as_str).chain(named) {
        let Ok(p) = PublicKey::parse(npub) else { continue };
        if p != *me && !people.contains(&p) {
            people.push(p);
        }
    }
    people.truncate(MAX_NAMED);
    let text = crate::types::outside_code(&m.content);
    let standing = |id: &&String| {
        roster.role(id).is_some_and(|r| text.contains(&format!("@{}", r.name))) && crate::community::mentions::stands(&roster, owner.as_deref(), &me.to_hex(), id)
    };
    Called {
        people,
        roles: m.role_mentions.iter().filter(standing).take(MAX_ROLES).cloned().collect(),
        everyone: m.mentions_everyone() && roster.is_authorized(&me.to_hex(), owner.as_deref(), Permissions::MENTION_EVERYONE),
    }
}

/// What the notification says: the words, or what was sent.
fn words(m: &Message) -> (u8, String) {
    if let Some(a) = m.attachments.first() {
        let mime = crate::crypto::mime_from_extension(&a.extension);
        return (SAID_FILE, format!("Sent {}", crate::push::file_label(mime)));
    }
    let text = match &m.title {
        Some(t) if !m.content.is_empty() => format!("{t}: {}", m.content),
        Some(t) => t.clone(),
        None => m.content.clone(),
    };
    (SAID_TEXT, crate::push::preview_text(&text))
}

/// A message of ours reached its Channel: ring whoever it should.
pub(crate) fn sent(community: &CommunityV2, channel: &ChannelId, event: &ChatEvent, as_writer: bool, me: &PublicKey) {
    let ChatEvent::Message { opened, reply_to, emoji } = event else { return };
    let m = crate::community::v2::inbound::chat_message_to_message(opened, reply_to, emoji, me);
    soon(community.clone(), *channel, m, as_writer, *me);
}

/// [`sent`], for one that reached its relays only on a later try.
pub(crate) fn landed(channel: &str, m: &Message) {
    let Some(me) = crate::state::my_public_key() else { return };
    let Some(id) = crate::community::id32_from_hex(channel).map(ChannelId) else { return };
    let community = crate::db::community::community_id_for_channel(channel).ok().flatten().and_then(|c| crate::community::id32_from_hex(&c));
    let Some(c) = community.and_then(|c| crate::db::community::load_community_v2(&crate::community::CommunityId(c)).ok().flatten()) else { return };
    soon(c, id, m.clone(), m.writer, me);
}

fn soon(community: CommunityV2, channel: ChannelId, m: Message, as_writer: bool, me: PublicKey) {
    if m.xdc_invite.is_some() || crate::push::pusher().1.is_empty() {
        return;
    }
    #[cfg(test)]
    if link::pusher::clock().is_some() {
        WAITING.lock().unwrap_or_else(|e| e.into_inner()).push((community, channel, m, as_writer, me));
        return;
    }
    crate::db::spawn_bound(async move {
        let wait = rand::Rng::gen_range(&mut rand::thread_rng(), 0..JITTER_MS);
        crate::rt::time::sleep(Duration::from_millis(wait)).await;
        if let Err(e) = ring(&community, &channel, &m, as_writer, &me).await {
            crate::log_net_fail!("[Bells {}] ringing: {}", &bytes_to_hex_32(&community.id().0)[..8], e);
        }
    });
}

/// What a test sent and hasn't rung.
#[cfg(test)]
static WAITING: std::sync::Mutex<Vec<(CommunityV2, ChannelId, Message, bool, PublicKey)>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
pub(crate) async fn ring_waiting() -> Result<(), String> {
    let waiting = std::mem::take(&mut *WAITING.lock().unwrap_or_else(|e| e.into_inner()));
    for (c, ch, m, as_writer, me) in waiting {
        ring(&c, &ch, &m, as_writer, &me).await?;
    }
    Ok(())
}

async fn ring(c: &CommunityV2, channel: &ChannelId, m: &Message, as_writer: bool, me: &PublicKey) -> Result<(), String> {
    let id = c.id();
    let ch = c.channel(channel).ok_or("no such Channel")?;
    let (reading, secret) = super::ringing(c, ch, as_writer).ok_or("this device can't ring there")?;
    let line = reading.which.line(id);
    let auth = authority::held(id).authority;
    let scope = reading.scope(id, &auth.auth(&reading.which, id));
    let called = called(c, m, me);
    let whom = Whom {
        people: called.people.iter().map(|p| line.person(&p.to_bytes())).collect(),
        roles: called.roles.iter().map(|r| line.role(r)).collect(),
        everyone: called.everyone,
    };
    // A thread's followers are known to the pusher alone.
    if whom.nobody() && m.thread.is_none() && !wants_all(&scope.addr) {
        return Ok(());
    }
    // Answering in a thread follows it, which this account's phones say for themselves.
    if m.thread.is_some() {
        super::changed(id, false);
    }
    let account = super::account(false).await?;
    let everyone: Vec<secp256k1::SecretKey> = match whom.everyone || !whom.roles.is_empty() {
        true => auth.everyone_secret(&me.to_bytes()).await.held().iter().map(|s| line.everyone_secret(s)).collect(),
        false => vec![],
    };
    let hex = bytes_to_hex_32(&channel.0);
    let msg: K = hex_to_bytes_32_checked(&m.id).ok_or("a message with no id")?;
    let (kind, text) = words(m);
    let once = cut(&crate::community::random_32());
    for attempt in 0..3 {
        let now = link::now().await;
        let saying = Saying { chan: line.channel(&hex), thread: m.thread.as_deref().map(|t| line.thread(t)), whom: whom.clone(), ring: once, id: cut(&msg), at: now, kind, text: &text };
        let older = auth.past(&reading.which, id, now);
        let r = member::ring(&account.bell, &account.card, &scope, &older, &secret, &everyone, saying);
        match link::ask(vec![Op::Ring(r)]).await?.pop() {
            Some(Answer::Board { all, .. }) => {
                note_board(scope.addr, all);
                return Ok(());
            }
            Some(Answer::Refused(Refusal::Nobody)) => {
                note_board(scope.addr, false);
                return Ok(());
            }
            // The answer brought the pusher's clock with it.
            Some(Answer::Refused(Refusal::Old)) => {}
            Some(Answer::Refused(Refusal::Later)) => crate::rt::time::sleep(Duration::from_secs(3 << attempt)).await,
            Some(Answer::Refused(Refusal::Repeat)) => return Ok(()),
            Some(Answer::Refused(r)) => return Err(format!("{r:?}")),
            _ => return Ok(()),
        }
    }
    Ok(())
}

// ── Heard here ───────────────────────────────────────────────────────────────

/// A Community message that woke this phone, proven to be its author's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    pub community: String,
    pub channel: String,
    pub npub: String,
    /// The first 32 hex digits of the message's id.
    pub message: String,
    pub at_ms: u64,
    pub file: bool,
    pub text: String,
    /// It names this account, a Role of theirs or everyone, or answers them.
    pub called: bool,
    /// How many more this one stands for.
    pub more: u32,
}

/// Whether `message` is a Community's push, readable or not.
pub fn is_bell(message: &[u8]) -> bool {
    member::payload(message).is_some()
}

/// What became of a push that reached this phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Push {
    Heard(Heard),
    /// Read, and nothing this account wants to hear: its author is blocked, banned, timed out,
    /// or wrote where it isn't looking. The pusher has only their word for who they are.
    Unwanted,
    /// For no line it holds, or not what it says.
    Unread,
}

/// Read a push that reached this phone.
pub async fn receive(message: &[u8]) -> Push {
    let Some((hint, more, note)) = member::payload(message) else { return Push::Unread };
    let Ok(account) = super::account(true).await else { return Push::Unread };
    let Some(heard) = read(&hint, more, &note, &account) else {
        return if phone::is_leaving(&hint, &account) { Push::Unwanted } else { Push::Unread };
    };
    let core = crate::VectorCore;
    let who = [heard.npub.clone()];
    // It doesn't say whether it was a comment, so only somebody who may write neither is silenced.
    let silenced = core.timed_out(&heard.community, &heard.npub)
        || core.channel_hidden(&heard.community, &heard.channel)
        || (core.channel_send_denied(&heard.community, &heard.channel, &who).is_ok_and(|d| !d.is_empty())
            && core.channel_comment_denied(&heard.community, &heard.channel, &who).is_ok_and(|d| !d.is_empty()));
    let banned = PublicKey::parse(&heard.npub).is_ok_and(|p| crate::db::community::get_community_banlist(&heard.community).unwrap_or_default().contains(&p.to_hex()));
    if silenced || banned || !crate::notify::may_ring(&heard.channel, &heard.npub, heard.called).await {
        return Push::Unwanted;
    }
    Push::Heard(heard)
}

fn read(hint: &[u8; 8], more: u32, note: &vector_push::bell::wire::Note, account: &super::Account) -> Option<Heard> {
    let placed = phone::place(hint, account)?;
    let line = placed.which.line(&placed.community);
    let heard = placed.reads.iter().find_map(|read| {
        let body = super::Scope::new(&line, read, None, &Default::default()).body;
        member::read(&account.bell, &Kept { line, body }, more, note)
    })?;
    let community = bytes_to_hex_32(&placed.community.0);
    let c = crate::db::community::load_community_v2(&placed.community).ok()??;
    let ours = |id: &[u8; 32]| match placed.which {
        Which::Community => true,
        Which::Channel(w) | Which::Posts(w) => w == *id,
    };
    let channel = c.channels.iter().filter(|ch| ours(&ch.id.0)).map(|ch| bytes_to_hex_32(&ch.id.0)).find(|hex| line.channel(hex) == heard.chan)?;
    let author = PublicKey::from_byte_array(heard.npub);
    Some(Heard {
        community,
        channel,
        npub: author.to_bech32().ok()?,
        message: bytes_to_hex_string(&heard.id),
        at_ms: heard.at * 1000,
        file: heard.kind == SAID_FILE,
        text: heard.text,
        called: note.why < 2,
        more: heard.more,
    })
}

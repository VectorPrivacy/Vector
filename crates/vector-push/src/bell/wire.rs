//! What travels between a member and the pusher, and between members through it.

use nostr::nips::nip44::v2::{self, ConversationKey};
use nostr::nips::nip44::{self, Version};
use nostr::prelude::{Event, EventBuilder, EventId, FinalizeEvent, Keys, Kind, Tag as NostrTag, Tags, Timestamp};
use secp256k1::{PublicKey, SecretKey};
use serde::{Deserialize, Serialize};

use super::keys::*;
use crate::rules::NotifyLevel;
use crate::{Error, Result};

/// The version of the envelope a bell's operations travel in. A pusher from before bells
/// refuses it unread.
pub const VERSION: u8 = 2;
/// Ephemeral range, beside [`request::KIND`](crate::request::KIND): the pusher's answer.
pub const ANSWER_KIND: u16 = 24591;
/// Plaintext every envelope pads to, so a ring looks like a DM's push to the relay.
const ENVELOPE: usize = 5600;
/// The most one message names. Past this, @everyone or a Role says it better.
pub const MAX_NAMED: usize = 100;
/// The most moderators one address lists.
pub const MAX_MODS: usize = 64;
/// Wrapped keys per [`Move`], so its event stays under what relays take.
pub const MOVE_CHUNK: usize = 300;
/// How far a request's own time may be from the pusher's.
pub const FRESH_SECS: u64 = 600;

// ── Addresses ────────────────────────────────────────────────────────────────

/// Who may moderate an address, the one of them who may fill it, and the key @everyone is
/// signed with.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
pub struct Auth {
    /// By rank, highest first: nobody can take off someone above them.
    pub mods: Vec<K>,
    pub mover: K,
    pub everyone: K,
}

impl Auth {
    pub fn hash(&self) -> K {
        crew(&self.mods, &self.mover)
    }
}

pub fn crew(mods: &[K], mover: &K) -> K {
    let parts: Vec<&[u8]> = std::iter::once(mover).chain(mods).map(|k| &k[..]).collect();
    h("crew", &parts)
}

pub fn address(reg: &K, ring: &K, crew: &K, everyone: &K) -> K {
    h("addr", &[reg, ring, crew, everyone])
}

/// An address opened up: what proves who may do what there.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub reg: K,
    pub ring: K,
    pub crew: K,
    pub everyone: K,
}

impl Head {
    pub fn addr(&self) -> K {
        address(&self.reg, &self.ring, &self.crew, &self.everyone)
    }
}

/// What a member derives from a line's current secret, plus who the Community says moderates it.
#[derive(Clone)]
pub struct Scope {
    pub line: Line,
    /// Held by every reader: registering proves membership.
    pub reg: SecretKey,
    pub ring: K,
    /// Opens registrations' settings. A ring carries it.
    pub lock: K,
    /// Opens what a message says. The pusher never has it.
    pub body: K,
    /// Opens who a registration belongs to. Only moderators are served what it opens.
    pub cards: K,
    pub auth: Auth,
    pub addr: K,
}

impl Scope {
    /// `poster` is the posting key's public half where only some may post: readers derive the
    /// ring key's public half from it, and only posters its secret.
    pub fn new(line: &Line, read: &K, poster: Option<&PublicKey>, auth: &Auth) -> Self {
        let reg = to_secret(h("reg", &[read]));
        let ring = match poster {
            Some(p) => x_only(&tweak_public(p, &h("ring", &[read]))),
            None => x_only(&public(&to_secret(h("ring", &[read])))),
        };
        let addr = address(&x_only(&public(&reg)), &ring, &auth.hash(), &auth.everyone);
        Scope { line: *line, reg, ring, lock: h("lock", &[read]), body: h("body", &[read]), cards: h("cards", &[read]), auth: auth.clone(), addr }
    }

    pub fn ring_secret(read: &K, poster: Option<&SecretKey>) -> SecretKey {
        match poster {
            Some(p) => tweak_secret(p, &h("ring", &[read])),
            None => to_secret(h("ring", &[read])),
        }
    }

    pub fn head(&self) -> Head {
        Head { reg: x_only(&public(&self.reg)), ring: self.ring, crew: self.auth.hash(), everyone: self.auth.everyone }
    }
}

// ── A registration ───────────────────────────────────────────────────────────

/// One Channel's own level and mute.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub tag: Tag,
    pub level: Option<u8>,
    pub mute: i64,
}

/// Where and how to push to one phone.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Endpoint {
    pub url: String,
    /// The subscription's VAPID secret, base64url.
    pub vapid: String,
    pub p256dh: Bytes,
    pub auth: Id,
    /// Where the notification opens.
    pub origin: String,
    /// [`Bell::busy`]: another of this account's devices can hold what isn't urgent.
    pub busy: Id,
}

impl Endpoint {
    /// Whether it is no longer than any push service or app of ours makes one.
    pub fn is_plausible(&self) -> bool {
        self.url.len() <= 2_048 && self.vapid.len() <= 64 && self.p256dh.len() <= 65 && self.origin.len() <= 256
    }
}

/// A phone's settings and push address. Sealed under the line's lock, so what the pusher stores
/// opens for nobody but a member.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Prefs {
    /// [`Line::person`]: what a mention names this account by.
    pub me: Id,
    pub level: u8,
    pub mute: i64,
    pub everyone: bool,
    pub role_pings: bool,
    pub channels: Vec<Rule>,
    pub hidden: Vec<Tag>,
    /// The account's Roles, and whether anyone may mention each.
    pub roles: Vec<(Tag, bool)>,
    /// Threads it follows (`true`) or muted.
    pub threads: Vec<(Tag, bool)>,
    /// Who never rings it: blocked, DMs muted, and itself.
    pub blocked: Vec<Id>,
    /// Tells the phone which line a push is for, and means nothing to anyone else.
    pub hint: Tag,
    pub end: Endpoint,
}

/// Settings pad to a multiple of this, so a stored one's size says little.
const PREFS_STEP: usize = 512;
/// The most settings a registration carries.
pub const MAX_PREFS: usize = 8192;
/// The same, padded and sealed.
pub const MAX_SEALED_PREFS: usize = MAX_PREFS + PREFS_STEP + 28;

/// `[version][length][postcard][zeros]`.
fn padded(plain: &[u8], step: usize) -> Bytes {
    let mut out = vec![1u8];
    out.extend((plain.len() as u32).to_be_bytes());
    out.extend(plain);
    out.resize(out.len().next_multiple_of(step), 0);
    out
}

fn unpadded(b: &[u8]) -> Option<&[u8]> {
    if *b.first()? != 1 {
        return None;
    }
    let len = u32::from_be_bytes(b.get(1..5)?.try_into().ok()?) as usize;
    b.get(5..5usize.checked_add(len)?)
}

impl Prefs {
    pub fn seal(&self, lock: &K) -> Bytes {
        seal(lock, &padded(&enc(self), PREFS_STEP))
    }

    pub fn open(lock: &K, sealed: &[u8]) -> Option<Prefs> {
        Prefs::read(&open(lock, sealed)?)
    }

    /// From the bytes [`seal`](Self::seal) sealed.
    #[cfg(feature = "server")]
    pub(super) fn read_padded(plain: &[u8]) -> Option<Prefs> {
        Prefs::read(plain)
    }

    fn read(plain: &[u8]) -> Option<Prefs> {
        dec(unpadded(plain)?)
    }

    /// Bytes before sealing, which [`MAX_PREFS`] limits.
    pub fn size(&self) -> usize {
        enc(self).len()
    }

    /// Whether any Channel of the line rings for every message.
    pub fn wants_all(&self) -> bool {
        self.level == NotifyLevel::All.as_u8() || self.channels.iter().any(|c| c.level == Some(NotifyLevel::All.as_u8()))
    }
}

/// An npub's word that a bell key is its own: an app-data event it signs once and never
/// publishes, so an account on a remote signer can make one too.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub npub: K,
    pub bell: Bytes,
    pub at: u64,
    pub sig: Bytes,
}

/// The kind and `d` tag of the event behind a [`Card`].
pub const CARD_KIND: u16 = 30078;
pub const CARD_D: &str = "vector/bell";

impl Card {
    /// The unsigned event to have the npub sign: this content, one `d` tag, this kind.
    pub fn content(bell: &PublicKey) -> String {
        crate::hex(&bell.serialize())
    }

    pub fn from_event(e: &Event) -> Option<Card> {
        let c = Card { npub: e.pubkey.to_bytes(), bell: crate::unhex(&e.content).ok()?, at: e.created_at.as_secs(), sig: e.sig.to_bytes().to_vec() };
        (c.id() == e.id.to_bytes() && c.valid()).then_some(c)
    }

    pub fn id(&self) -> K {
        use sha2::Digest;
        let json = format!(
            r#"[0,"{}",{},{CARD_KIND},[["d","{CARD_D}"]],"{}"]"#,
            crate::hex(&self.npub),
            self.at,
            crate::hex(&self.bell)
        );
        sha2::Sha256::digest(json.as_bytes()).into()
    }

    pub fn valid(&self) -> bool {
        self.key().is_some() && verify(&self.npub, &self.id(), &self.sig)
    }

    pub fn key(&self) -> Option<PublicKey> {
        PublicKey::from_slice(&self.bell).ok()
    }
}

/// A phone registering at an address, or leaving it. `seq` is its clock in milliseconds.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Register {
    pub head: Head,
    pub owner: K,
    pub dev: Id,
    pub seq: u64,
    pub wants_all: bool,
    pub gone: bool,
    pub prefs: Bytes,
    pub card: Bytes,
    pub reg_sig: Bytes,
    pub own_sig: Bytes,
}

// ── A ring ───────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq, Eq)]
pub struct Whom {
    /// [`Line::person`] of everyone it names or answers.
    pub people: Vec<Id>,
    pub roles: Vec<Tag>,
    pub everyone: bool,
}

impl Whom {
    pub fn nobody(&self) -> bool {
        self.people.is_empty() && self.roles.is_empty() && !self.everyone
    }
}

/// One message, to everyone it should ring.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub reg: K,
    pub ring: K,
    /// The current authority first, then older ones under the same secret whose phones may not
    /// have been brought along yet: each its crew and its @everyone key.
    pub auths: Vec<(K, K)>,
    /// Random, and the same on every try: only its sender can know it, so nobody can use it up.
    pub id: Id,
    pub at: u64,
    pub lock: K,
    pub chan: Tag,
    pub thread: Option<Tag>,
    pub whom: Whom,
    /// A salted hash of who wrote it, which a phone's block list matches and nothing else reads.
    pub author: (Tag, Id),
    pub body: Bytes,
    pub sig: Bytes,
    /// Per authority, the @everyone key's signature.
    pub every_sigs: Vec<Bytes>,
}

pub fn author_hash(person: &Id, salt: &Tag) -> Id {
    cut(&h("author", &[person, salt]))
}

/// What a message says, sealed under the line's body key. Its author's bell key signs all of it,
/// so none of it can be used anywhere else.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub card: Card,
    pub line: Tag,
    pub chan: Tag,
    pub everyone: bool,
    pub at: u64,
    /// The [`Ring::id`] these words go with: the pusher takes it once, so they can't ring again.
    pub ring: Id,
    /// The first half of the message's id.
    pub id: Id,
    pub kind: u8,
    pub text: String,
    pub sig: Bytes,
}

/// [`Said::kind`].
pub const SAID_TEXT: u8 = 0;
pub const SAID_FILE: u8 = 1;

/// What reaches a phone inside the push's own encryption.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The [`Ring::id`].
    pub id: Id,
    pub at: u64,
    /// A key this phone hasn't seen, wrapped to its bell key: the ephemeral key, then the wrap.
    pub wrap: Option<(Bytes, Bytes)>,
    /// 0 @everyone, 1 a mention, 2 an ordinary message.
    pub why: u8,
    pub body: Bytes,
}

// ── Moderation ───────────────────────────────────────────────────────────────

/// Brings one address's phones to another. Only the moderator the target names can.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub head: Head,
    pub mods: Vec<K>,
    pub mover: K,
    pub by: K,
    pub at: u64,
    pub to: Head,
    pub to_mods: Vec<K>,
    /// Rings at the old address no longer reach who moved.
    pub cut: bool,
    /// Moderators this takes off the list, none of them above the one doing it.
    pub fire: Vec<K>,
    pub eph: Bytes,
    /// The old address's keys under the new one's, so the pusher holds neither.
    pub lock: Bytes,
    pub cards: Bytes,
    /// Everyone banned, restated: a ban holds only while its moderator is listed.
    pub out: Vec<Tag>,
    /// Who comes along, each with the new body key wrapped to them. `None` keeps the secret, so
    /// everyone comes and nothing is wrapped.
    pub keep: Option<Vec<(Tag, Bytes)>>,
    pub sig: Bytes,
}

/// A moderator's word on who is out: `bar` is `None` for a kick, `true` to keep them out,
/// `false` to let them back.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Out {
    pub head: Head,
    pub mods: Vec<K>,
    pub mover: K,
    pub by: K,
    pub at: u64,
    pub who: Vec<Tag>,
    pub bar: Option<bool>,
    pub sig: Bytes,
}

/// A moderator asking who is registered, or only how many (`brief`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub head: Head,
    pub mods: Vec<K>,
    pub mover: K,
    pub by: K,
    pub at: u64,
    pub brief: bool,
    pub sig: Bytes,
}

/// Holds an account's phones while another of its devices is in use. The id is known to its
/// own devices alone.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Busy {
    pub id: Id,
    pub until: u64,
}

macro_rules! signed {
    ($t:ty, $label:literal, $($f:ident),+) => {
        impl $t {
            /// What its signatures cover: everything but themselves.
            pub fn digest(&self) -> K {
                let mut bare = self.clone();
                $(bare.$f = Default::default();)+
                h($label, &[&enc(&bare)])
            }
        }
    };
}
signed!(Register, "sig/register", reg_sig, own_sig);
signed!(Ring, "sig/ring", sig, every_sigs);
signed!(Said, "sig/said", sig);
signed!(Move, "sig/move", sig);
signed!(Out, "sig/out", sig);
signed!(Ask, "sig/ask", sig);

/// The short name an owner's registrations go by in moves and bans.
pub fn slot(owner: &K) -> Tag {
    cut(owner)
}

/// Everyone registered at an address, with the cards only members can open.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq, Eq)]
pub struct List {
    /// Slot, the address it registered at, and its sealed card.
    pub slots: Vec<(Tag, K, Bytes)>,
    /// Older address, newer address, and the older's cards key under the newer's.
    pub links: Vec<(K, K, Bytes)>,
    /// Kicked and banned, as `slots`: what a moderator needs to let one back.
    pub outs: Vec<(Tag, K, Bytes)>,
}

// ── The envelope ─────────────────────────────────────────────────────────────

/// Append only: a variant's place is its number on the wire.
#[allow(clippy::large_enum_variant)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Register(Register),
    Ring(Ring),
    Move(Move),
    Out(Out),
    Ask(Ask),
    Busy(Busy),
}

/// Why the pusher did nothing. Append only.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Nobody is registered there.
    Nobody,
    /// Its time is too far from the pusher's, which the answer carries.
    Old,
    /// Already handled.
    Repeat,
    MayNotPost,
    NotMember,
    NotYours,
    /// A newer registration from the same device stands.
    Stale,
    Barred,
    TooManyDevices,
    NotMod,
    /// The target doesn't name whoever is moving, or isn't one this could lead to.
    Address,
    Nowhere,
    Full,
    /// The pusher is overloaded: worth another try.
    Later,
}

/// Append only.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Done,
    /// After a register or a ring: whether anyone is there, and whether anyone wants every message.
    Board { anyone: bool, all: bool },
    Refused(Refusal),
    /// One part of a [`List`], which is `parts` answers long.
    List { part: u32, parts: u32, list: List },
    /// A brief ask: how many phones a ring there would consider, and every address they came through.
    Reach { phones: u32, addrs: Vec<K> },
}

/// The pusher's answer to one envelope: its clock, then one answer per operation.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Answers {
    pub now: u64,
    pub answers: Vec<(u16, Answer)>,
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    v: u8,
    b: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    p: String,
}

/// The envelope, padded.
fn envelope<T: Serialize + ?Sized>(v: &T) -> Result<String> {
    let mut e = Envelope { v: VERSION, b: crate::b64url(&enc(v)), p: String::new() };
    let len = serde_json::to_string(&e).map_err(|e| Error::Format(e.to_string()))?.len();
    // `,"p":""` costs 7 bytes before the filler.
    if len + 7 < ENVELOPE {
        e.p = "0".repeat(ENVELOPE - len - 7);
    }
    serde_json::to_string(&e).map_err(|e| Error::Format(e.to_string()))
}

/// A request already decrypted: `None` when it isn't a bell's envelope.
pub(crate) fn read_request(json: &str) -> Option<Result<Vec<Op>>> {
    let e: Envelope = serde_json::from_str(json).ok()?;
    (e.v == VERSION).then(|| read_envelope(&e))
}

fn read_envelope<T: serde::de::DeserializeOwned>(e: &Envelope) -> Result<T> {
    dec(&crate::unb64url(&e.b)?).ok_or_else(|| Error::Format("bad bell".into()))
}

fn open_json<T: serde::de::DeserializeOwned>(key: &nostr::prelude::SecretKey, from: &nostr::prelude::PublicKey, content: &str) -> Result<T> {
    let json = nip44::decrypt(key, from, content).map_err(|_| Error::Crypto("bell decryption failed"))?;
    let e: Envelope = serde_json::from_str(&json).map_err(|e| Error::Format(e.to_string()))?;
    if e.v != VERSION {
        return Err(Error::Format(format!("bell version {}", e.v)));
    }
    read_envelope(&e)
}

/// The event carrying `ops` to `pusher`, and the throwaway key its answer comes back to.
pub fn request(pusher: &nostr::prelude::PublicKey, ops: &[Op]) -> Result<(Event, Keys)> {
    let keys = Keys::generate();
    let content = nip44::encrypt(keys.secret_key(), pusher, envelope(&ops)?, Version::V2).map_err(|_| Error::Crypto("bell encryption failed"))?;
    let event = EventBuilder::new(Kind::Custom(crate::request::KIND), content)
        .tag(NostrTag::public_key(*pusher))
        .finalize(&keys)
        .map_err(|e| Error::Format(e.to_string()))?;
    Ok((event, keys))
}

pub fn open_request(pusher: &Keys, event: &Event) -> Result<Vec<Op>> {
    if event.kind != Kind::Custom(crate::request::KIND) {
        return Err(Error::Format("not a push request".into()));
    }
    open_json(pusher.secret_key(), &event.pubkey, &event.content)
}

/// The key the pusher and one request's sender share: derived once, it reads the request and
/// seals the answer.
pub struct Conversation(ConversationKey);

impl Conversation {
    pub fn new(mine: &nostr::prelude::SecretKey, theirs: &nostr::prelude::PublicKey) -> Result<Self> {
        ConversationKey::derive(mine, theirs).map(Conversation).map_err(|_| Error::Crypto("bell encryption failed"))
    }

    /// NIP-44's plaintext of an event's content.
    pub(crate) fn open(&self, content: &str) -> Result<String> {
        let fail = || Error::Crypto("bell decryption failed");
        let payload = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, content).map_err(|_| fail())?;
        if payload.first() != Some(&2) {
            return Err(fail());
        }
        String::from_utf8(v2::decrypt_to_bytes(&self.0, &payload).map_err(|_| fail())?).map_err(|_| fail())
    }
}

pub fn answer(pusher: &Keys, to: &nostr::prelude::PublicKey, answers: &Answers) -> Result<Event> {
    answer_with(&Conversation::new(pusher.secret_key(), to)?, pusher, to, answers)
}

/// [`answer`] over a conversation already opened. Signed here rather than built, which would
/// check the signature it had just made.
pub fn answer_with(shared: &Conversation, pusher: &Keys, to: &nostr::prelude::PublicKey, answers: &Answers) -> Result<Event> {
    let json = envelope(answers)?;
    let payload = v2::encrypt_to_bytes_with_nonce(&shared.0, json.as_bytes(), crate::random()).map_err(|_| Error::Crypto("bell encryption failed"))?;
    let content = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, payload);
    let (author, at, kind) = (pusher.public_key(), Timestamp::now(), Kind::Custom(ANSWER_KIND));
    let tags = Tags::from_list(vec![NostrTag::public_key(*to)]);
    let id = EventId::compute(&author, &at, &kind, &tags, &content);
    let signature = pusher.sign_schnorr(id.as_bytes());
    Ok(Event::new(id, author, at, kind, tags, content, signature))
}

/// An answer to one of our requests, `None` when it isn't from `pusher` to `me`.
pub fn open_answer(me: &Keys, pusher: &nostr::prelude::PublicKey, event: &Event) -> Option<Answers> {
    if event.kind != Kind::Custom(ANSWER_KIND) || event.pubkey != *pusher {
        return None;
    }
    open_json(me.secret_key(), pusher, &event.content).ok()
}

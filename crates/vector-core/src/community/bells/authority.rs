//! Who moderates a Community's bells: one Control Plane entry (vsk 19) any member who may ban or
//! manage Channels can write. It carries each moderator's push card, who of them fills each
//! line's address, the @everyone key wrapped to those who may use it, and the authorities before
//! it, whose phones may not have been brought along yet.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use vector_push::bell::keys::{dec, enc, public, random_secret, K};
use vector_push::bell::wire::{Card, MAX_MODS};
use vector_push::bell::{Auth, Line};

use super::Which;
use crate::community::roles::{CommunityRoles, Permissions};
use crate::community::v2::community::CommunityV2;
use crate::community::v2::derive::{banlist_locator, bells_locator};
use crate::community::CommunityId;
use crate::db::settings::{get_sql_setting, remove_setting, set_sql_setting};
use crate::simd::hex::{bytes_to_hex_32, bytes_to_hex_string, hex_to_bytes_32_checked};

type Bytes = Vec<u8>;

/// Holders the @everyone key is wrapped to, highest first.
const MAX_HOLDERS: usize = 64;
/// Earlier authorities a ring still names.
const MAX_PAST: usize = 3;
/// How long phones have to be brought along, or to open, before a ring stops naming the
/// authority they registered under.
const PAST_SECS: u64 = 14 * 86_400;
const MAX_CONTENT: usize = 36_864;

/// The permissions that make a moderator of bells: either will do.
pub const MODERATES: [u64; 2] = [Permissions::BAN, Permissions::MANAGE_CHANNELS];

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub enum Everyone {
    /// Nobody with the permission has set one yet.
    #[default]
    None,
    /// Every member may use it.
    Open(K),
    /// Wrapped to each holder's npub (NIP-44 from `eph`), under the first bytes of it.
    Held { key: Bytes, eph: K, to: Vec<([u8; 8], Bytes)> },
}

impl Everyone {
    fn key(&self) -> Option<secp256k1::PublicKey> {
        match self {
            Everyone::None => None,
            Everyone::Open(s) => secp256k1::SecretKey::from_byte_array(s).ok().map(|s| public(&s)),
            Everyone::Held { key, .. } => secp256k1::PublicKey::from_slice(key).ok(),
        }
    }
}

/// The parts of an authority an address commits to, by bell key.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
struct Crew {
    /// By rank, highest first.
    mods: Vec<Bytes>,
    /// Who fills an address, as a place in `mods`, and the lines somebody else fills.
    mover: u8,
    movers: Vec<(String, u8)>,
    everyone: Bytes,
}

impl Crew {
    fn auth(&self, which: &Which, line: &Line) -> Auth {
        let key = |b: &Bytes| secp256k1::PublicKey::from_slice(b).ok();
        let mods: Vec<K> = self.mods.iter().filter_map(key).map(|b| line.moderator(&b)).collect();
        let name = which.key();
        let at = self.movers.iter().find(|(l, _)| *l == name).map_or(self.mover, |(_, m)| *m);
        Auth {
            mover: mods.get(at as usize).copied().unwrap_or_default(),
            mods,
            everyone: key(&self.everyone).map(|k| line.everyone(&k)).unwrap_or_default(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
struct Doc {
    /// Every moderator who has said what their bell key is, listed or not.
    cards: Vec<Card>,
    /// Who is in force, by rank: npubs, each with a card.
    mods: Vec<K>,
    mover: u8,
    movers: Vec<(String, u8)>,
    everyone: Everyone,
    past: Vec<(Crew, u64)>,
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    v: u8,
    b: String,
}

/// A Community's authority over its bells, read and checked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Authority(Doc);

impl Authority {
    pub fn parse(content: &str) -> Option<Authority> {
        if content.len() > MAX_CONTENT {
            return None;
        }
        let e: Envelope = serde_json::from_str(content).ok()?;
        if e.v != 1 {
            return None;
        }
        let d: Doc = dec(&vector_push::unb64url(&e.b).ok()?)?;
        let who: HashSet<K> = d.cards.iter().map(|c| c.npub).collect();
        let listed: HashSet<&K> = d.mods.iter().collect();
        let places = std::iter::once(&d.mover).chain(d.movers.iter().map(|(_, m)| m));
        let sound = d.cards.len() <= 2 * MAX_MODS
            && who.len() == d.cards.len()
            && d.mods.len() <= MAX_MODS
            && listed.len() == d.mods.len()
            && d.mods.iter().all(|m| who.contains(m))
            && places.into_iter().all(|m| d.mods.is_empty() || (*m as usize) < d.mods.len())
            && d.past.len() <= MAX_PAST
            && (matches!(d.everyone, Everyone::None) || d.everyone.key().is_some())
            && d.cards.iter().all(Card::valid);
        sound.then_some(Authority(d))
    }

    pub fn to_content(&self) -> Result<String, String> {
        let mut d = self.0.clone();
        loop {
            let s = serde_json::to_string(&Envelope { v: 1, b: vector_push::b64url(&enc(&d)) }).map_err(|e| e.to_string())?;
            if s.len() <= MAX_CONTENT {
                return Ok(s);
            }
            // Only the oldest authorities can be done without.
            d.past.pop().ok_or("too many moderators to list")?;
        }
    }

    fn card(&self, npub: &K) -> Option<&Card> {
        self.0.cards.iter().find(|c| c.npub == *npub)
    }

    fn crew(&self) -> Crew {
        Crew {
            mods: self.0.mods.iter().filter_map(|m| Some(self.card(m)?.bell.clone())).collect(),
            mover: self.0.mover,
            movers: self.0.movers.clone(),
            everyone: self.0.everyone.key().map(|k| k.serialize().to_vec()).unwrap_or_default(),
        }
    }

    /// Nobody moderates yet: phones register, and messages ring, at the address with no one on it.
    pub fn is_unset(&self) -> bool {
        self.0.mods.is_empty()
    }

    /// Who moderates, highest first.
    pub fn mods(&self) -> &[K] {
        &self.0.mods
    }

    pub fn lists(&self, npub: &K) -> bool {
        self.0.mods.contains(npub)
    }

    pub fn has_card(&self, npub: &K) -> bool {
        self.card(npub).is_some()
    }

    pub fn auth(&self, which: &Which, community: &CommunityId) -> Auth {
        self.crew().auth(which, &which.line(community))
    }

    /// Who fills `which`'s address.
    pub fn mover(&self, which: &Which) -> Option<K> {
        let name = which.key();
        let at = self.0.movers.iter().find(|(l, _)| *l == name).map_or(self.0.mover, |(_, m)| *m);
        self.0.mods.get(at as usize).copied()
    }

    /// The authorities before this one that phones may still stand at, newest first.
    pub fn past(&self, which: &Which, community: &CommunityId, now: u64) -> Vec<Auth> {
        let line = which.line(community);
        let mut out: Vec<Auth> = Vec::new();
        for a in self.0.past.iter().filter(|(_, until)| *until > now).map(|(c, _)| c.auth(which, &line)) {
            if !out.contains(&a) {
                out.push(a);
            }
        }
        let current = self.auth(which, community);
        out.retain(|a| *a != current);
        out
    }

    /// The @everyone secret, when `me` holds it. Asks the signer once per key.
    pub async fn everyone_secret(&self, me: &K) -> Option<secp256k1::SecretKey> {
        let secret = |s: &K| secp256k1::SecretKey::from_byte_array(s).ok();
        match &self.0.everyone {
            Everyone::None => None,
            Everyone::Open(s) => secret(s),
            Everyone::Held { key, eph, to } => {
                struct Opened;
                let cell = crate::db::current_session().scoped::<Opened, tokio::sync::Mutex<HashMap<Bytes, K>>>();
                let mut opened = cell.lock().await;
                if let Some(s) = opened.get(key) {
                    return secret(s);
                }
                let (_, wrap) = to.iter().find(|(t, _)| *t == me[..8])?;
                let signer = crate::signer::active_signer().ok()?;
                let from = PublicKey::from_byte_array(*eph);
                let wrap = crate::simd::base64::STANDARD.encode_to_string(wrap);
                let hex = crate::signer::unprompted(signer.nip44_decrypt_async(&from, &wrap)).await.ok()?;
                let s = hex_to_bytes_32_checked(&hex)?;
                let sk = secret(&s).filter(|s| public(s).serialize()[..] == key[..])?;
                opened.insert(key.clone(), s);
                Some(sk)
            }
        }
    }

    /// Whether `self` may follow `held`: a moderator who still outranks its author, and was
    /// listed, still is, in the same order. So nobody writes out someone above them.
    fn follows(&self, held: &Authority, author: &K, staff: &Staff) -> bool {
        let Some(rank) = staff.rank(author) else { return false };
        let above = |a: &Authority| -> Vec<K> { a.0.mods.iter().filter(|m| staff.rank(m).is_some_and(|r| r < rank)).copied().collect() };
        let (before, after) = (above(held), above(self));
        let kept: Vec<&K> = after.iter().filter(|m| before.contains(m)).collect();
        kept == before.iter().collect::<Vec<_>>()
    }
}

/// Everyone who may moderate bells, by rank, and who may use @everyone.
#[derive(Clone, Debug, Default)]
pub struct Staff {
    ranked: Vec<K>,
    places: HashMap<K, usize>,
    /// `None` when every member may.
    holders: Option<Vec<K>>,
}

impl Staff {
    pub fn of(community: &CommunityV2, roster: &CommunityRoles, banned: &[String]) -> Staff {
        let owner = community.owner().ok().map(|o| o.to_hex());
        let ranked = |bits: &[u64]| -> Vec<K> {
            let mut who: HashSet<&str> = bits.iter().flat_map(|b| roster.authorized_grantees(owner.as_deref(), *b)).collect();
            who.extend(owner.as_deref());
            let mut who: Vec<(u32, &str)> = who
                .into_iter()
                .filter(|m| owner.as_deref() == Some(*m) || !banned.iter().any(|b| b == m))
                .map(|m| (if owner.as_deref() == Some(m) { 0 } else { roster.highest_position(m).map_or(u32::MAX, |p| p.max(1)) }, m))
                .collect();
            who.sort_unstable();
            who.into_iter().filter_map(|(_, m)| hex_to_bytes_32_checked(m)).collect()
        };
        let everyone = roster.everyone.is_some_and(|p| p.contains(Permissions::MENTION_EVERYONE));
        let mods = ranked(&MODERATES);
        Staff {
            places: mods.iter().enumerate().map(|(i, m)| (*m, i)).collect(),
            ranked: mods,
            holders: (!everyone).then(|| ranked(&[Permissions::MENTION_EVERYONE])),
        }
    }

    /// As this device's stored Roster has it.
    pub fn stored(community: &CommunityV2) -> Result<Staff, String> {
        let cid = bytes_to_hex_32(&community.id().0);
        let roster = crate::db::community::get_community_roles(&cid)?;
        let banned = crate::db::community::get_community_banlist(&cid)?;
        Ok(Staff::of(community, &roster, &banned))
    }

    /// 0 is highest. Two never share one, so exactly one of any pair may write the other out.
    pub fn rank(&self, npub: &K) -> Option<usize> {
        self.places.get(npub).copied()
    }

    /// Every moderator, highest first.
    pub fn ranked(&self) -> &[K] {
        &self.ranked
    }

    pub fn may_say_everyone(&self, npub: &K) -> bool {
        self.holders.as_ref().is_none_or(|h| h.contains(npub))
    }
}

/// What a moderator is about to publish an authority for.
pub struct Plan<'a> {
    pub me: &'a Card,
    pub staff: &'a Staff,
    /// Lines this device just changed, or takes over: it fills their addresses.
    pub fill: &'a [Which],
    /// Every line it can read, which it fills when the whole crew changes.
    pub readable: &'a [Which],
    /// The lines it has no key for: somebody else has to fill those.
    pub unreadable: &'a [Which],
    /// The highest moderator who can read a line.
    pub reader_of: &'a dyn Fn(&Which) -> Option<K>,
    /// The @everyone secret, when it holds it.
    pub secret: Option<K>,
    pub now: u64,
}

/// The authority that should follow `held`, or `None` when it stands as it is.
pub fn next(held: &Authority, p: &Plan) -> Result<Option<Authority>, String> {
    let me = p.me.npub;
    if p.staff.rank(&me).is_none() {
        return Ok(None);
    }
    let old = &held.0;
    let mut new = old.clone();
    let alive = |npub: &K| p.staff.rank(npub).is_some();
    let mut movers: HashMap<String, K> = HashMap::new();
    for (line, at) in &old.movers {
        if let Some(m) = old.mods.get(*at as usize) {
            movers.insert(line.clone(), *m);
        }
    }
    let was_default = old.mods.get(old.mover as usize).copied();
    let default;

    // Only someone the current addresses name can bring phones on from them.
    let can_move = held.lists(&me) && held.card(&me) == Some(p.me);
    let others = || old.mods.iter().filter(|m| **m != me && alive(m)).copied();
    if !can_move && others().next().is_some() {
        if held.card(&me) == Some(p.me) {
            return Ok(None);
        }
        new.cards.retain(|c| c.npub != me);
        if new.cards.len() >= 2 * MAX_MODS {
            new.cards.retain(|c| alive(&c.npub));
        }
        if new.cards.len() >= 2 * MAX_MODS {
            return Ok(None);
        }
        new.cards.push(p.me.clone());
        // Listed, with a new key: every address changes, and somebody else has to fill them.
        let heir = |w: Option<&Which>| w.and_then(p.reader_of).filter(|k| others().any(|o| o == *k)).or_else(|| others().next());
        default = was_default.filter(|d| *d != me).or_else(|| heir(None)).unwrap_or(me);
        for w in p.readable.iter().chain(p.unreadable) {
            if movers.get(&w.key()) == Some(&me) {
                movers.insert(w.key(), heir(Some(w)).unwrap_or(me));
            }
        }
    } else {
        new.cards.retain(|c| c.npub != me && alive(&c.npub));
        new.cards.push(p.me.clone());
        new.cards.sort_by_key(|c| p.staff.rank(&c.npub));
        new.cards.truncate(MAX_MODS);
        if !new.cards.iter().any(|c| c.npub == me) {
            return Ok(None);
        }
        new.mods = new.cards.iter().map(|c| c.npub).collect();
        new.everyone = everyone_after(&old.everyone, p)?;

        let moved = Authority(new.clone()).crew();
        let was = held.crew();
        let whole = moved.mods != was.mods || moved.everyone != was.everyone;
        let takes: Vec<&Which> = p.fill.iter().chain(if whole { p.readable } else { &[] }).collect();
        let kept = |k: &K| new.mods.contains(k);
        default = match was_default.filter(kept) {
            Some(d) if !takes.contains(&&Which::Community) => d,
            _ => me,
        };
        for w in p.unreadable {
            let from = movers.get(&w.key()).copied().or(was_default).filter(kept).or_else(|| (p.reader_of)(w).filter(kept));
            if let Some(k) = from {
                movers.insert(w.key(), k);
            }
        }
        for w in takes.into_iter().filter(|w| **w != Which::Community) {
            movers.insert(w.key(), me);
        }
    }

    let lines: HashSet<String> = p.readable.iter().chain(p.unreadable).chain(p.fill).map(Which::key).collect();
    let place = |k: &K| new.mods.iter().position(|m| m == k).map(|i| i as u8);
    new.mover = place(&default).unwrap_or(0);
    let mut listed: Vec<(String, u8)> = movers
        .into_iter()
        .filter(|(l, k)| lines.contains(l) && *k != default)
        .filter_map(|(l, k)| Some((l, place(&k)?)))
        .collect();
    listed.sort();
    new.movers = listed;

    let mut next = Authority(new);
    let (was, is) = (held.crew(), next.crew());
    if was == is && next.0.cards == old.cards && next.0.everyone == old.everyone {
        return Ok(None);
    }
    next.0.past.retain(|(_, until)| *until > p.now);
    if was != is {
        next.0.past.retain(|(c, _)| *c != was && *c != is);
        next.0.past.insert(0, (was, p.now + PAST_SECS));
        next.0.past.truncate(MAX_PAST);
    }
    Ok(Some(next))
}

/// The @everyone key for those who may use it now: the same one while everyone who has it still
/// may, a new one when somebody can't any more.
fn everyone_after(old: &Everyone, p: &Plan) -> Result<Everyone, String> {
    let me = p.me.npub;
    let holders = p.staff.holders.as_deref();
    let tag = |h: &K| -> [u8; 8] { std::array::from_fn(|i| h[i]) };
    let fresh = || match p.staff.may_say_everyone(&me) {
        true => hand_out(random_secret().secret_bytes(), holders),
        // None, until a moderator who may have it is here to make one.
        false => Ok(Everyone::None),
    };
    let same = |s: Option<K>, wrapped: bool| match s {
        Some(s) => hand_out(s, holders),
        // Its wrap is there, only the signer isn't.
        None if wrapped => Ok(old.clone()),
        None => fresh(),
    };
    match (old, holders) {
        (Everyone::None, _) | (Everyone::Open(_), Some(_)) => fresh(),
        (Everyone::Open(_), None) => Ok(old.clone()),
        (Everyone::Held { to, .. }, None) => same(p.secret, to.iter().any(|(t, _)| *t == tag(&me))),
        (Everyone::Held { to, .. }, Some(h)) => {
            if to.iter().any(|(t, _)| !h.iter().any(|h| tag(h) == *t)) {
                return fresh();
            }
            let has = |k: &K| to.iter().any(|(t, _)| *t == tag(k));
            let first = &h[..h.len().min(MAX_HOLDERS)];
            if first.iter().all(has) || (p.secret.is_none() && !first.contains(&me)) {
                return Ok(old.clone());
            }
            same(p.secret, has(&me))
        }
    }
}

fn hand_out(secret: K, holders: Option<&[K]>) -> Result<Everyone, String> {
    let Some(holders) = holders else { return Ok(Everyone::Open(secret)) };
    let s = secp256k1::SecretKey::from_byte_array(&secret).map_err(|e| e.to_string())?;
    let eph = Keys::generate();
    let hex = bytes_to_hex_string(&secret);
    let mut to = Vec::new();
    for h in holders.iter().take(MAX_HOLDERS) {
        let wrap = nip44::encrypt(eph.secret_key(), &PublicKey::from_byte_array(*h), &hex, nip44::Version::V2).map_err(|e| e.to_string())?;
        to.push((std::array::from_fn(|i| h[i]), crate::simd::base64::STANDARD.decode_to_vec(&wrap).map_err(|_| "wrapping @everyone")?));
    }
    Ok(Everyone::Held { key: public(&s).serialize().to_vec(), eph: eph.public_key().to_bytes(), to })
}

// ── What this device holds ───────────────────────────────────────────────────

/// The entry this device goes by, and the newest it has seen.
#[derive(Serialize, Deserialize, Clone, Default)]
struct Row {
    content: String,
    version: u64,
    epoch: u64,
    author: String,
    /// A newer one that writes out someone above its author: a moderator puts it right.
    #[serde(default)]
    refused: u64,
}

/// An authority this device goes by.
#[derive(Clone, Default)]
pub struct Held {
    pub authority: Arc<Authority>,
    pub epoch: u64,
    pub author: Option<K>,
    /// The Control Plane's newest says something else, and shouldn't.
    pub refused: bool,
}

struct HeldKey;
type Kept = std::sync::Mutex<HashMap<[u8; 32], Held>>;

fn kept() -> Arc<Kept> {
    crate::db::current_session().scoped::<HeldKey, _>()
}

fn row_key(id: &CommunityId) -> String {
    format!("bells_auth:{}", bytes_to_hex_32(&id.0))
}

fn read_row(id: &CommunityId) -> Option<Row> {
    let raw = get_sql_setting(row_key(id)).ok()??;
    serde_json::from_str(&crate::crypto::maybe_decrypt_text(&raw)).ok()
}

fn write_row(id: &CommunityId, row: &Row) -> Result<(), String> {
    let json = serde_json::to_string(row).map_err(|e| e.to_string())?;
    set_sql_setting(row_key(id), crate::crypto::maybe_encrypt_text(&json)?)?;
    kept().lock().unwrap_or_else(|e| e.into_inner()).remove(&id.0);
    Ok(())
}

pub fn held(id: &CommunityId) -> Held {
    if let Some(h) = kept().lock().unwrap_or_else(|e| e.into_inner()).get(&id.0) {
        return h.clone();
    }
    let h = read_row(id)
        .map(|r| Held {
            authority: Arc::new(Authority::parse(&r.content).unwrap_or_default()),
            epoch: r.epoch,
            author: hex_to_bytes_32_checked(&r.author),
            refused: r.refused > r.version,
        })
        .unwrap_or_default();
    kept().lock().unwrap_or_else(|e| e.into_inner()).insert(id.0, h.clone());
    h
}

/// A Control Plane fold settled on this entry. Returns whether it changed anything here.
pub fn folded(community: &CommunityV2, content: &str, version: u64, author: &PublicKey) -> Result<bool, String> {
    let id = community.id();
    let epoch = community.root_epoch.0;
    let row = read_row(id).unwrap_or_default();
    if row.content == content && (row.epoch, row.version) == (epoch, version) {
        return Ok(false);
    }
    // A fold that stepped back from an edition whose author lost their Role: what replaces it is
    // a moderator's to publish.
    if (epoch, version) < (row.epoch, row.version.max(row.refused)) {
        return Ok(false);
    }
    if row.epoch == epoch && row.refused == version {
        return Ok(false);
    }
    let Some(new) = Authority::parse(content) else { return Ok(false) };
    let by = author.to_bytes();
    let staff = Staff::stored(community)?;
    if staff.rank(&by).is_none() {
        // The Roster this entry stands on may not be stored yet: a later fold brings it again.
        return Ok(false);
    }
    let old = Authority::parse(&row.content).unwrap_or_default();
    if row.content != content && !new.follows(&old, &by, &staff) {
        crate::log_warn!("[Bells {}] v{version} drops someone above its author, so v{} stands", &bytes_to_hex_32(&id.0)[..8], row.version);
        write_row(id, &Row { refused: version, ..row })?;
        return Ok(true);
    }
    write_row(id, &Row { content: content.into(), version, epoch, author: author.to_hex(), refused: 0 })?;
    Ok(true)
}

type Head = (u64, u64, [u8; 32], Option<[u8; 32]>, Option<[u8; 32]>, Option<crate::db::community::FloorFamily>);

fn head_of(community: &CommunityV2, entity: &[u8; 32]) -> Result<Option<Head>, String> {
    let heads = crate::db::community::get_all_edition_heads_full(&bytes_to_hex_32(&community.id().0))?;
    Ok(heads.into_iter().find(|(e, _)| *e == bytes_to_hex_32(entity)).map(|(_, h)| h))
}

/// Whether the Control Plane as it is now, not one before a Refounding, holds an authority.
pub fn on_plane(community: &CommunityV2) -> Result<bool, String> {
    Ok(head_of(community, &bells_locator(community.id()))?.is_some_and(|h| h.0 == community.root_epoch.0))
}

/// Who wrote the ban list in force.
pub fn banlist_author(community: &CommunityV2) -> Result<Option<K>, String> {
    Ok(head_of(community, &banlist_locator(community.id()))?.and_then(|h| h.4))
}

pub(crate) fn forget(id: &CommunityId) {
    let _ = remove_setting(&row_key(id));
    kept().lock().unwrap_or_else(|e| e.into_inner()).remove(&id.0);
}

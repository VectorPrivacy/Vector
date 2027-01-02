//! Who moderates a Community's bells: one Control Plane entry (vsk 19) any member who may ban or
//! manage Channels can write. It carries each moderator's push card, who of them fills each
//! line's address, the @everyone key wrapped to those who may use it, and the authorities before
//! it, whose phones may not have been brought along yet.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use vector_push::bell::keys::{dec, enc, h, public, random_secret, sign, verify, K};
use vector_push::bell::wire::{Card, MAX_MODS};
use vector_push::bell::{Auth, Line};

use super::Which;
use crate::community::roles::{CommunityRoles, Permissions};
use crate::community::v2::community::CommunityV2;
use crate::community::v2::derive::{banlist_locator, bells_locator};
use crate::community::CommunityId;
use crate::db::settings::remove_setting;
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
/// How far clocks may differ.
const AHEAD: u64 = 86_400;

/// The permissions that make a moderator of bells: either will do.
pub const MODERATES: [u64; 2] = [Permissions::BAN, Permissions::MANAGE_CHANNELS];

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub enum Everyone {
    /// Nobody with the permission has set one yet.
    #[default]
    None,
    /// Every member may use it.
    Open(K, Maker),
    /// Wrapped to each holder's npub (NIP-44 from `eph`), under the first bytes of it.
    Held { key: Bytes, eph: K, to: Vec<([u8; 8], Bytes)>, by: Maker },
}

/// Who made the @everyone key. Moderators who may not use it pass it on with each entry, and
/// this is how a reader who sees only the newest tells that from one they made up.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Maker {
    card: Card,
    at: u64,
    sig: Bytes,
}

impl Maker {
    fn says(id: &CommunityId, key: &secp256k1::PublicKey, at: u64) -> K {
        h("vector/bell/everyone", &[&id.0, &key.serialize(), &at.to_be_bytes()])
    }

    fn new(p: &Plan, key: &secp256k1::PublicKey, at: u64) -> Maker {
        Maker { card: p.me.clone(), at, sig: sign(&p.bell.secret(), &Self::says(p.id, key, at)) }
    }

    fn made(&self, id: &CommunityId, key: &secp256k1::PublicKey) -> bool {
        let bell = self.card.key().map(|k| k.x_only_public_key().0.serialize());
        self.card.valid() && bell.is_some_and(|b| verify(&b, &Self::says(id, key, self.at), &self.sig))
    }
}

impl Everyone {
    fn key(&self) -> Option<secp256k1::PublicKey> {
        match self {
            Everyone::None => None,
            Everyone::Open(s, _) => secp256k1::SecretKey::from_byte_array(s).ok().map(|s| public(&s)),
            Everyone::Held { key, .. } => secp256k1::PublicKey::from_slice(key).ok(),
        }
    }

    fn by(&self) -> Option<&Maker> {
        match self {
            Everyone::None => None,
            Everyone::Open(_, by) | Everyone::Held { by, .. } => Some(by),
        }
    }

    /// Whether it was made by somebody who may use it still, and not in days to come.
    fn stands(&self, id: &CommunityId, staff: &Staff, now: u64) -> bool {
        match (self.key(), self.by()) {
            (Some(key), Some(by)) => by.at <= now + AHEAD && staff.may_say_everyone(&by.card.npub) && by.made(id, &key),
            _ => true,
        }
    }

    /// When it was made, for one that [`stands`](Self::stands).
    fn made_at(&self, id: &CommunityId, staff: &Staff, now: u64) -> u64 {
        self.by().filter(|_| self.stands(id, staff, now)).map_or(0, |b| b.at)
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

/// Whether an entry is one a newer Vector writes, which this one can only leave alone.
fn is_newer(content: &str) -> bool {
    #[derive(Deserialize)]
    struct Version {
        v: u8,
    }
    serde_json::from_str::<Version>(content).is_ok_and(|e| e.v > 1)
}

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
    pub async fn everyone_secret(&self, me: &K) -> Secret {
        let secret = |s: &K| secp256k1::SecretKey::from_byte_array(s).ok();
        match &self.0.everyone {
            Everyone::None => Secret::None,
            Everyone::Open(s, _) => secret(s).map_or(Secret::Broken, Secret::Held),
            Everyone::Held { key, eph, to, .. } => {
                struct Opened;
                let cell = crate::db::current_session().scoped::<Opened, tokio::sync::Mutex<HashMap<Bytes, K>>>();
                let mut opened = cell.lock().await;
                if let Some(s) = opened.get(key).and_then(secret) {
                    return Secret::Held(s);
                }
                let Some((_, wrap)) = to.iter().find(|(t, _)| *t == me[..8]) else { return Secret::None };
                let Ok(signer) = crate::signer::active_signer() else { return Secret::Away };
                let from = PublicKey::from_byte_array(*eph);
                let wrap = crate::simd::base64::STANDARD.encode_to_string(wrap);
                let hex = match crate::signer::unprompted(signer.nip44_decrypt_async(&from, &wrap)).await {
                    Ok(hex) => hex,
                    Err(e) if e.undecided() => return Secret::Away,
                    Err(_) => return Secret::Broken,
                };
                let Some(s) = hex_to_bytes_32_checked(&hex) else { return Secret::Broken };
                let Some(sk) = secret(&s).filter(|s| public(s).serialize()[..] == key[..]) else { return Secret::Broken };
                opened.insert(key.clone(), s);
                Secret::Held(sk)
            }
        }
    }

    /// Whether `self` may follow `held`: a moderator who outranks its author, and was listed,
    /// still is; everyone stands by rank, which is what the pusher goes by; and the @everyone
    /// key is one somebody who may use it made, no older than the last.
    fn follows(&self, held: &Authority, author: &K, by: &Judge) -> bool {
        let staff = by.staff;
        let Some(rank) = staff.rank(author) else { return false };
        // The first this device sees has nothing to answer to.
        if *held == Authority::default() {
            return true;
        }
        let kept = held.0.mods.iter().filter(|m| staff.rank(m).is_some_and(|r| r < rank)).all(|m| self.lists(m));
        // One who lost their Role since keeps their place until somebody writes them out.
        let known = self.0.mods.iter().all(|m| staff.rank(m).is_some() || held.lists(m));
        let ranked = self.0.mods == held.0.mods || self.0.mods.iter().filter_map(|m| staff.rank(m)).is_sorted();
        let everyone = self.0.everyone == held.0.everyone || by.takes(&self.0.everyone);
        kept && known && ranked && everyone
    }
}

/// What an entry is judged by.
#[derive(Clone, Copy)]
struct Judge<'a> {
    staff: &'a Staff,
    id: &'a CommunityId,
    /// When the newest @everyone key this device ever took was made: an older one is one that
    /// was replaced, whatever was in between.
    floor: u64,
    now: u64,
}

impl Judge<'_> {
    fn takes(&self, e: &Everyone) -> bool {
        *e == Everyone::None || (e.stands(self.id, self.staff, self.now) && e.by().is_some_and(|b| b.at >= self.floor))
    }
}

/// The @everyone secret, as this account finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Secret {
    Held(secp256k1::SecretKey),
    /// Not given to this account.
    None,
    /// Given, and the signer that opens it isn't there.
    Away,
    /// Given, and not what it says it is.
    Broken,
}

impl Secret {
    pub fn held(self) -> Option<secp256k1::SecretKey> {
        match self {
            Secret::Held(s) => Some(s),
            _ => None,
        }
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
    pub id: &'a CommunityId,
    pub me: &'a Card,
    pub bell: &'a super::Bell,
    pub staff: &'a Staff,
    /// Lines this device just changed, or takes over: it fills their addresses.
    pub fill: &'a [Which],
    /// Every line it can read, which it fills when the whole crew changes.
    pub readable: &'a [Which],
    /// The lines it has no key for: somebody else has to fill those.
    pub unreadable: &'a [Which],
    /// The highest moderator who can read a line.
    pub reader_of: &'a dyn Fn(&Which) -> Option<K>,
    pub secret: Secret,
    /// As [`Held::floor`].
    pub floor: u64,
    pub now: u64,
}

impl Plan<'_> {
    fn judge(&self) -> Judge<'_> {
        Judge { staff: self.staff, id: self.id, floor: self.floor, now: self.now }
    }
}

/// What puts right an entry this device refused: everyone either names who still moderates, so
/// no two moderators go on undoing each other's, and the newer @everyone key that stands.
/// [`next`] goes on from it. `None` when it isn't this account's to say.
pub fn merged(held: &Authority, refused: &Authority, p: &Plan) -> Option<Authority> {
    let me = p.me.npub;
    if p.staff.rank(&me).is_none() || !(held.lists(&me) || refused.lists(&me)) {
        return None;
    }
    let mut all = Doc::default();
    for (a, m) in [refused, held].iter().flat_map(|a| a.0.mods.iter().map(move |m| (a, m))) {
        if p.staff.rank(m).is_some() && !all.cards.iter().any(|c| c.npub == *m) {
            all.cards.extend(a.card(m).cloned());
        }
    }
    all.cards.sort_by_key(|c| p.staff.rank(&c.npub));
    all.cards.truncate(MAX_MODS);
    all.mods = all.cards.iter().map(|c| c.npub).collect();
    let place = |k: &K| all.mods.iter().position(|m| m == k).map(|i| i as u8);
    all.mover = place(&me).unwrap_or(0);
    // Lines this account can't read stay with whoever filled them.
    all.movers = p.unreadable.iter().filter_map(|w| Some((w.key(), refused.mover(w).and_then(|m| place(&m)).or_else(|| place(&held.mover(w)?))?))).collect();
    all.movers.retain(|(_, m)| *m != all.mover);
    all.movers.sort();
    let judge = p.judge();
    let newest = |a: &&Authority| a.0.everyone.made_at(p.id, p.staff, p.now);
    all.everyone = [held, refused].into_iter().filter(|a| judge.takes(&a.0.everyone)).max_by_key(newest).map(|a| a.0.everyone.clone()).unwrap_or_default();
    // Phones stand wherever their devices went by.
    for c in [held.crew(), refused.crew()] {
        if !c.mods.is_empty() && !all.past.iter().any(|(x, _)| *x == c) {
            all.past.push((c, p.now + PAST_SECS));
        }
    }
    let older = held.0.past.iter().filter(|(c, until)| *until > p.now && !all.past.iter().any(|(x, _)| x == c)).cloned().collect::<Vec<_>>();
    all.past.extend(older);
    all.past.truncate(MAX_PAST);
    let merged = Authority(all);
    merged.follows(held, &me, &judge).then_some(merged)
}

/// The authority that should follow `held`, or `None` when it stands as it is.
pub fn next(held: &Authority, p: &Plan) -> Result<Option<Authority>, String> {
    let me = p.me.npub;
    if p.staff.rank(&me).is_none() {
        return Ok(None);
    }
    let old = &held.0;
    // Another of its devices may have had the same key signed for another time: one card will do.
    let card = held.card(&me).filter(|c| c.bell == p.me.bell).unwrap_or(p.me);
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
    let can_move = held.lists(&me) && held.card(&me) == Some(card);
    let others = || old.mods.iter().filter(|m| **m != me && alive(m)).copied();
    if !can_move && others().next().is_some() {
        if held.card(&me) == Some(card) {
            return Ok(None);
        }
        new.cards.retain(|c| c.npub != me);
        if new.cards.len() >= 2 * MAX_MODS {
            new.cards.retain(|c| alive(&c.npub));
        }
        if new.cards.len() >= 2 * MAX_MODS {
            return Ok(None);
        }
        new.cards.push(card.clone());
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
        new.cards.push(card.clone());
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
    // One nobody would take is never said: whoever may is next.
    Ok(next.follows(held, &me, &p.judge()).then_some(next))
}

/// The @everyone key for those who may use it now: the same one while everyone who has it still
/// may, a new one when somebody can't any more.
fn everyone_after(old: &Everyone, p: &Plan) -> Result<Everyone, String> {
    let me = p.me.npub;
    let holders = p.staff.holders.as_deref();
    let tag = |h: &K| -> [u8; 8] { std::array::from_fn(|i| h[i]) };
    let fresh = || match p.staff.may_say_everyone(&me) {
        true => {
            let s = random_secret();
            let by = Maker::new(p, &public(&s), p.now.max(p.floor).max(old.made_at(p.id, p.staff, p.now)));
            hand_out(s.secret_bytes(), holders, by)
        }
        // None, until a moderator who may have it is here to make one.
        false => Ok(Everyone::None),
    };
    let same = || match (p.secret, old.by()) {
        (Secret::Held(s), Some(by)) => hand_out(s.secret_bytes(), holders, by.clone()),
        (Secret::Away, _) => Ok(old.clone()),
        _ => fresh(),
    };
    if !old.stands(p.id, p.staff, p.now) || (p.secret == Secret::Broken && p.staff.may_say_everyone(&me)) {
        return fresh();
    }
    match (old, holders) {
        (Everyone::None, _) | (Everyone::Open(..), Some(_)) => fresh(),
        (Everyone::Open(..), None) => Ok(old.clone()),
        (Everyone::Held { .. }, None) => same(),
        (Everyone::Held { to, .. }, Some(h)) => {
            if to.iter().any(|(t, _)| !h.iter().any(|h| tag(h) == *t)) {
                return fresh();
            }
            let has = |k: &K| to.iter().any(|(t, _)| *t == tag(k));
            let first = &h[..h.len().min(MAX_HOLDERS)];
            if first.iter().all(has) || (p.secret == Secret::None && !first.contains(&me)) {
                return Ok(old.clone());
            }
            same()
        }
    }
}

fn hand_out(secret: K, holders: Option<&[K]>, by: Maker) -> Result<Everyone, String> {
    let Some(holders) = holders else { return Ok(Everyone::Open(secret, by)) };
    let s = secp256k1::SecretKey::from_byte_array(&secret).map_err(|e| e.to_string())?;
    let eph = Keys::generate();
    let hex = bytes_to_hex_string(&secret);
    let mut to = Vec::new();
    for h in holders.iter().take(MAX_HOLDERS) {
        let wrap = nip44::encrypt(eph.secret_key(), &PublicKey::from_byte_array(*h), &hex, nip44::Version::V2).map_err(|e| e.to_string())?;
        to.push((std::array::from_fn(|i| h[i]), crate::simd::base64::STANDARD.decode_to_vec(&wrap).map_err(|_| "wrapping @everyone")?));
    }
    Ok(Everyone::Held { key: public(&s).serialize().to_vec(), eph: eph.public_key().to_bytes(), to, by })
}

// ── What this device holds ───────────────────────────────────────────────────

/// The entry this device goes by, and the newest it has seen.
#[derive(Serialize, Deserialize, Clone, Default)]
struct Row {
    content: String,
    version: u64,
    epoch: u64,
    author: String,
    /// The epoch and version of a newer one that can't be read, or wasn't its author's to say:
    /// a moderator puts it right.
    #[serde(default)]
    refused: (u64, u64),
    /// What it says, when it can be read.
    #[serde(default)]
    other: String,
    #[serde(default)]
    floor: u64,
}

/// An authority this device goes by.
#[derive(Clone, Default)]
pub struct Held {
    pub authority: Arc<Authority>,
    pub epoch: u64,
    pub author: Option<K>,
    /// The Control Plane's newest says something else, and shouldn't.
    pub refused: bool,
    /// What that is, when it can be read.
    pub other: Option<Arc<Authority>>,
    /// When the newest @everyone key this device took was made, and never a time to come: that
    /// would turn away the one that replaces it.
    pub floor: u64,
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
    super::kept(row_key(id))
}

fn write_row(id: &CommunityId, row: &Row) -> Result<(), String> {
    super::keep(row_key(id), row)?;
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
            refused: r.refused > (r.epoch, r.version),
            other: Authority::parse(&r.other).map(Arc::new),
            floor: r.floor,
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
    if (epoch, version) < (row.epoch, row.version).max(row.refused) {
        return Ok(false);
    }
    if is_newer(content) {
        return Ok(false);
    }
    let again = row.refused == (epoch, version);
    let refuse = |why: &str, other: &str| {
        if again {
            return Ok(false);
        }
        crate::log_warn!("[Bells {}] v{version} {why}, so v{} stands", &bytes_to_hex_32(&id.0)[..8], row.version);
        write_row(id, &Row { refused: (epoch, version), other: other.into(), ..row.clone() })?;
        Ok(true)
    };
    let Some(new) = Authority::parse(content) else { return refuse("can't be read", "") };
    let by = author.to_bytes();
    let staff = Staff::stored(community)?;
    if staff.rank(&by).is_none() {
        // The Roster this entry stands on may not be stored yet: a later fold brings it again.
        return Ok(false);
    }
    let old = Authority::parse(&row.content).unwrap_or_default();
    let now = crate::clock::now_secs();
    if row.content != content && !new.follows(&old, &by, &Judge { staff: &staff, id, floor: row.floor, now }) {
        // Judged again with each fold: the Roster it stands on may come after it.
        return refuse("isn't its author's to say", content);
    }
    let floor = row.floor.max(new.0.everyone.made_at(id, &staff, now).min(now));
    write_row(id, &Row { content: content.into(), version, epoch, author: author.to_hex(), refused: (0, 0), other: String::new(), floor })?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::bells::Bell;

    struct Person {
        npub: K,
        keys: Keys,
        bell: Bell,
        card: Card,
    }

    fn person() -> Person {
        let keys = Keys::generate();
        let bell = Bell::from_secret(crate::community::random_32());
        let card = signed(&keys, &bell, 1);
        Person { npub: keys.public_key().to_bytes(), keys, bell, card }
    }

    fn signed(keys: &Keys, bell: &Bell, at: u64) -> Card {
        use vector_push::bell::wire::{CARD_D, CARD_KIND};
        let e = EventBuilder::new(Kind::Custom(CARD_KIND), Card::content(&bell.public())).tag(Tag::identifier(CARD_D)).custom_created_at(Timestamp::from(at)).finalize(keys).unwrap();
        Card::from_event(&e).unwrap()
    }

    fn staff(ranked: &[&Person], holders: Option<&[&Person]>) -> Staff {
        let npubs = |p: &[&Person]| p.iter().map(|p| p.npub).collect::<Vec<K>>();
        let ranked = npubs(ranked);
        Staff { places: ranked.iter().enumerate().map(|(i, m)| (*m, i)).collect(), ranked, holders: holders.map(npubs) }
    }

    const ID: CommunityId = CommunityId([7; 32]);

    fn plan_with<'a>(p: &'a Person, card: &'a Card, staff: &'a Staff, secret: Secret) -> Plan<'a> {
        Plan { id: &ID, me: card, bell: &p.bell, staff, fill: &[], readable: &[Which::Community], unreadable: &[], reader_of: &|_| None, secret, floor: 0, now: 100 }
    }

    fn judge(staff: &Staff) -> Judge<'_> {
        Judge { staff, id: &ID, floor: 0, now: 100 }
    }

    fn say(held: &Authority, p: &Person, staff: &Staff, secret: Secret) -> Option<Authority> {
        next(held, &plan_with(p, &p.card, staff, secret)).unwrap()
    }

    /// Everyone in `ranked`, listed: the first says it, the rest add their cards.
    fn listed(ranked: &[&Person], s: &Staff) -> Authority {
        let mut a = say(&Authority::default(), ranked[0], s, Secret::None).unwrap();
        for p in &ranked[1..] {
            a = say(&a, p, s, Secret::None).unwrap();
        }
        let secret = open_secret(&a).map_or(Secret::Away, Secret::Held);
        say(&a, ranked[0], s, secret).unwrap_or(a)
    }

    fn open_secret(a: &Authority) -> Option<secp256k1::SecretKey> {
        match &a.0.everyone {
            Everyone::Open(s, _) => secp256k1::SecretKey::from_byte_array(s).ok(),
            _ => None,
        }
    }

    #[test]
    fn two_devices_of_one_moderator_settle_on_one_card() {
        let (o, m) = (person(), person());
        let s = staff(&[&o, &m], None);
        let held = listed(&[&o, &m], &s);
        assert_eq!(held.mods(), [o.npub, m.npub]);
        for p in [&o, &m] {
            let other = signed(&p.keys, &p.bell, 2);
            assert_ne!(other, p.card);
            assert_eq!(next(&held, &plan_with(p, &other, &s, Secret::Away)).unwrap(), None);
        }
    }

    #[test]
    fn nobody_places_themselves_or_a_stranger_above_their_rank() {
        let (o, m, alt) = (person(), person(), person());
        let s = staff(&[&o, &m], None);
        let held = listed(&[&o, &m], &s);
        assert!(held.follows(&held, &m.npub, &judge(&s)));
        let with = |mods: Vec<K>| {
            let mut a = held.clone();
            a.0.cards.push(alt.card.clone());
            a.0.mods = mods;
            a
        };
        for mods in [vec![m.npub, o.npub], vec![m.npub], vec![alt.npub, o.npub, m.npub], vec![o.npub, m.npub, alt.npub]] {
            assert!(!with(mods).follows(&held, &m.npub, &judge(&s)));
        }
        assert!(with(vec![o.npub]).follows(&held, &o.npub, &judge(&s)), "from above, it may");
    }

    #[test]
    fn a_change_of_rank_is_one_everybody_takes() {
        let (o, a, b) = (person(), person(), person());
        let held = listed(&[&o, &a, &b], &staff(&[&o, &a, &b], None));
        let now = staff(&[&o, &b, &a], None);
        for p in [&o, &a, &b] {
            let next = say(&held, p, &now, Secret::Held(open_secret(&held).unwrap())).unwrap();
            assert_eq!(next.mods(), [o.npub, b.npub, a.npub]);
            assert!(next.follows(&held, &p.npub, &judge(&now)));
        }
        // Until then the old order stands for whoever only passes it on.
        assert!(held.follows(&held, &b.npub, &judge(&now)));
    }

    #[test]
    fn only_a_holder_makes_the_everyone_key() {
        let (o, m) = (person(), person());
        let s = staff(&[&o, &m], Some(&[&o]));
        let held = listed(&[&o, &m], &s);
        let key = held.0.everyone.key().expect("its owner made one");
        let forge = |by: Maker, secret: K| {
            let mut a = held.clone();
            a.0.everyone = hand_out(secret, Some(&[o.npub]), by).unwrap();
            a
        };
        let mine = random_secret();
        let p = plan_with(&m, &m.card, &s, Secret::None);
        assert!(!forge(Maker::new(&p, &public(&mine), 100), mine.secret_bytes()).follows(&held, &m.npub, &judge(&s)), "made by one who may not");
        assert!(!forge(held.0.everyone.by().unwrap().clone(), mine.secret_bytes()).follows(&held, &m.npub, &judge(&s)), "vouched for another key");

        // Passed on by one who may not use it, and taken by a device that missed who made it.
        let extra = person();
        let grown = staff(&[&o, &m, &extra], Some(&[&o]));
        let passed = say(&say(&held, &extra, &grown, Secret::None).unwrap(), &m, &grown, Secret::None).unwrap();
        assert_eq!(passed.0.everyone.key(), Some(key));
        let mut missed = held.clone();
        missed.0.everyone = Everyone::None;
        assert!(passed.follows(&missed, &m.npub, &judge(&grown)));

        // An older one its maker replaced.
        let later = staff(&[&o, &m], Some(&[&o, &m]));
        let mut q = plan_with(&o, &o.card, &later, Secret::Broken);
        q.now = 200;
        let newer = next(&held, &q).unwrap().unwrap();
        assert_ne!(newer.0.everyone.key(), Some(key), "a wrap that opens to something else is replaced");
        let mut back = newer.clone();
        back.0.everyone = held.0.everyone.clone();
        let floor = newer.0.everyone.made_at(&ID, &later, 200);
        let since = |now| Judge { floor, now, ..judge(&later) };
        assert!(!back.follows(&newer, &m.npub, &since(200)));
        // Nor by way of no key at all.
        let mut none = newer.clone();
        none.0.everyone = Everyone::None;
        assert!(none.follows(&newer, &m.npub, &since(200)) && !back.follows(&none, &m.npub, &since(200)));
    }

    #[test]
    fn a_signer_that_is_away_costs_nobody_their_everyone_key() {
        let (o, m) = (person(), person());
        let s = staff(&[&o], Some(&[&o]));
        let held = listed(&[&o], &s);
        let more = staff(&[&o, &m], Some(&[&o, &m]));
        assert_eq!(everyone_after(&held.0.everyone, &plan_with(&o, &o.card, &more, Secret::Away)).unwrap(), held.0.everyone);
        let gone = staff(&[&m], Some(&[&m]));
        let after = everyone_after(&held.0.everyone, &plan_with(&m, &m.card, &gone, Secret::None)).unwrap();
        assert_ne!(after.key(), held.0.everyone.key(), "its maker may not any more");
        assert!(after.stands(&ID, &gone, 100));
    }

    #[test]
    fn a_key_from_the_future_blocks_nobody() {
        let (o, m, new) = (person(), person(), person());
        let s = staff(&[&o, &m, &new], None);
        let held = listed(&[&o, &m], &s);
        // The first entry somebody new sees is a rogue's, dated for ever.
        let mut rogue = held.clone();
        let k = random_secret();
        rogue.0.everyone = hand_out(k.secret_bytes(), None, Maker::new(&plan_with(&m, &m.card, &s, Secret::None), &public(&k), u64::MAX / 2)).unwrap();
        assert!(!rogue.follows(&held, &m.npub, &judge(&s)));
        assert!(rogue.follows(&Authority::default(), &m.npub, &judge(&s)));
        assert_eq!(rogue.0.everyone.made_at(&ID, &s, 100), 0, "it sets no floor");
        assert!(held.follows(&rogue, &o.npub, &judge(&s)));
    }

    /// The Role is taken from one and given back while another's device is away: both go on from
    /// what they last took, and neither may undo the other for ever.
    #[test]
    fn devices_that_saw_different_histories_settle_on_one() {
        let (o, x, l, m) = (person(), person(), person(), person());
        let all = staff(&[&o, &x, &l, &m], Some(&[&o, &x, &l]));
        let v5 = listed(&[&o, &x, &l, &m], &all);
        let fewer = staff(&[&o, &l, &m], Some(&[&o, &l]));
        let v6 = say(&v5, &l, &fewer, Secret::None).unwrap();
        assert!(!v6.lists(&x.npub) && v6.0.everyone.key() != v5.0.everyone.key());

        // Each device: whose, what it holds, its floor.
        let mut devices = [(&l, v6.clone(), v6.0.everyone.made_at(&ID, &all, 100)), (&m, v5.clone(), v5.0.everyone.made_at(&ID, &all, 100))];
        let mut said = v6;
        let mut by = l.npub;
        let mut entries = 0;
        for turn in 0..20 {
            let (p, held, floor) = &mut devices[(turn + 1) % 2];
            let plan = |secret| Plan { floor: *floor, ..plan_with(p, &p.card, &all, secret) };
            if said == *held {
                continue;
            }
            if said.follows(held, &by, &Judge { floor: *floor, ..judge(&all) }) {
                *floor = (*floor).max(said.0.everyone.made_at(&ID, &all, 100));
                *held = said.clone();
                continue;
            }
            let both = merged(held, &said, &plan(Secret::Away)).unwrap();
            let next = next(&both, &plan(Secret::Away)).unwrap().unwrap_or(both);
            (*held, by, said) = (next.clone(), p.npub, next);
            entries += 1;
        }
        assert_eq!(devices[0].1, devices[1].1);
        assert!(entries <= 2, "{entries}");
        assert_eq!(said.mods(), [o.npub, x.npub, l.npub, m.npub]);
        assert!(said.0.past.iter().any(|(c, _)| *c == v5.crew()), "phones are still where they were");
    }

    #[test]
    fn a_newer_kind_of_entry_is_left_alone() {
        assert!(is_newer(r#"{"v":2,"b":"","c":1}"#) && !is_newer(r#"{"v":1,"b":""}"#) && !is_newer("{}"));
    }
}

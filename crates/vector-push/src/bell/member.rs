//! What a member's app builds: a registration, a ring, a moderator's moves, and how a phone
//! reads what reaches it.

use std::collections::HashMap;

use secp256k1::{PublicKey, SecretKey};

use super::keys::*;
use super::wire::*;
use crate::webpush::MAX_PLAINTEXT;

/// The words a push carries, in bytes. The rest of a push takes about a kilobyte.
pub const MAX_TEXT: usize = 700;

/// Register a phone, or with `gone` take it away.
pub fn register(bell: &Bell, card: &Card, scope: &Scope, prefs: &Prefs, dev: Id, seq: u64, gone: bool) -> Register {
    let own = bell.owner(&scope.line);
    let mut r = Register {
        head: scope.head(),
        owner: x_only(&public(&own)),
        dev,
        seq,
        wants_all: !gone && prefs.wants_all(),
        gone,
        prefs: if gone { vec![] } else { prefs.seal(&scope.lock) },
        card: if gone { vec![] } else { seal(&scope.cards, &enc(card)) },
        reg_sig: vec![],
        own_sig: vec![],
    };
    let m = r.digest();
    r.reg_sig = sign(&scope.reg, &m);
    r.own_sig = sign(&own, &m);
    r
}

/// A message about to ring.
pub struct Saying<'a> {
    pub chan: Tag,
    pub thread: Option<Tag>,
    pub whom: Whom,
    /// Random, and kept when the same message is tried again.
    pub ring: Id,
    /// The first 16 bytes of the message's id.
    pub id: Id,
    pub at: u64,
    pub kind: u8,
    pub text: &'a str,
}

/// The ring for a message. `older` are earlier authorities under the same secret; `everyone` is
/// the Community's @everyone secret, held by those who may use it.
pub fn ring(bell: &Bell, card: &Card, scope: &Scope, older: &[Auth], secret: &SecretKey, everyone: &[SecretKey], s: Saying) -> Ring {
    let mut said = Said {
        card: card.clone(),
        line: cut(&scope.line.0),
        chan: s.chan,
        everyone: s.whom.everyone,
        at: s.at,
        ring: s.ring,
        id: s.id,
        kind: s.kind,
        text: clip(s.text, MAX_TEXT),
        sig: vec![],
    };
    said.sig = sign(&bell.secret(), &said.digest());
    let salt: Tag = crate::random();
    let auths: Vec<(K, K)> = std::iter::once(&scope.auth).chain(older).take(4).map(|a| (a.hash(), a.everyone)).collect();
    let mut r = Ring {
        reg: x_only(&public(&scope.reg)),
        ring: scope.ring,
        auths,
        id: s.ring,
        at: s.at,
        lock: scope.lock,
        chan: s.chan,
        thread: s.thread,
        whom: s.whom,
        author: (salt, author_hash(&scope.line.person(&card.npub), &salt)),
        body: seal(&scope.body, &enc(&said)),
        sig: vec![],
        every_sigs: vec![],
    };
    let m = r.digest();
    r.sig = sign(secret, &m);
    // A Role its members keep to themselves rings for whoever may use @everyone too.
    if r.whom.everyone || !r.whom.roles.is_empty() {
        // Signed with whichever key each authority names; one we don't hold is left to fail there.
        let keys: HashMap<K, &SecretKey> = everyone.iter().map(|k| (x_only(&public(k)), k)).collect();
        r.every_sigs = r.auths.iter().map(|(_, e)| keys.get(e).map_or_else(Vec::new, |k| sign(k, &m))).collect();
    }
    r
}

/// At most `max` bytes of `s`, cut between characters.
pub fn clip(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max.saturating_sub('…'.len_utf8());
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

// ── Moderators ───────────────────────────────────────────────────────────────

pub fn ask(scope: &Scope, me: &SecretKey, brief: bool, now: u64) -> Ask {
    let mut a = Ask { head: scope.head(), mods: scope.auth.mods.clone(), mover: scope.auth.mover, by: x_only(&public(me)), at: now, brief, sig: vec![] };
    a.sig = sign(me, &a.digest());
    a
}

fn blank(from: &Scope, to: &Scope, me: &SecretKey, cut: bool, out: Vec<Tag>, now: u64) -> Move {
    Move {
        head: from.head(),
        mods: from.auth.mods.clone(),
        mover: from.auth.mover,
        by: x_only(&public(me)),
        at: now,
        to: to.head(),
        to_mods: to.auth.mods.clone(),
        cut,
        fire: from.auth.mods.iter().filter(|k| !to.auth.mods.contains(k)).copied().collect(),
        eph: vec![],
        lock: seal(&to.lock, &from.lock),
        cards: seal(&to.cards, &from.cards),
        out,
        keep: None,
        sig: vec![],
    }
}

/// Who moderates or posts changed and the secret didn't: one small request brings everyone.
/// `out` restates everyone banned.
pub fn relist(from: &Scope, to: &Scope, me: &SecretKey, cut: bool, out: Vec<Tag>, now: u64) -> Move {
    let mut m = blank(from, to, me, cut, out, now);
    m.sig = sign(me, &m.digest());
    m
}

/// A registered member, as their own card names them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub slot: Tag,
    pub bell: PublicKey,
    pub npub: K,
}

/// Every real card in the pusher's list. A slot its card doesn't match, or a card its npub
/// didn't sign, is somebody's junk.
pub fn members(list: &List, from: &Scope) -> Vec<Member> {
    read_cards(list, &list.slots, from)
}

/// Everyone the list has out, by the same measure.
pub fn outs(list: &List, from: &Scope) -> Vec<Member> {
    read_cards(list, &list.outs, from)
}

fn read_cards(list: &List, cards: &[(Tag, K, Bytes)], from: &Scope) -> Vec<Member> {
    let mut keys = HashMap::from([(from.addr, from.cards)]);
    let mut todo = vec![from.addr];
    while let Some(at) = todo.pop() {
        for (older, newer, sealed) in &list.links {
            if *newer == at && !keys.contains_key(older) {
                if let Some(k) = open(&keys[&at], sealed).and_then(|k| K::try_from(k).ok()) {
                    keys.insert(*older, k);
                    todo.push(*older);
                }
            }
        }
    }
    let real = |(slot_id, at, card): &(Tag, K, Bytes)| {
        let card: Card = dec(&open(keys.get(at)?, card)?)?;
        let bell = card.key()?;
        let ours = slot(&x_only(&from.line.owner(&bell))) == *slot_id;
        (ours && card.valid()).then_some(Member { slot: *slot_id, bell, npub: card.npub })
    };
    cards.iter().filter_map(real).collect()
}

/// The secret changed: everyone in `stay` comes along, each with the new body key wrapped to
/// them. Repeating it, or part of it, does no harm.
pub fn moves(stay: &[Member], from: &Scope, to: &Scope, me: &SecretKey, cut: bool, now: u64) -> Vec<Move> {
    let eph = random_secret();
    let base = Move { eph: public(&eph).serialize().to_vec(), ..blank(from, to, me, cut, vec![], now) };
    let keep: Vec<(Tag, Bytes)> = stay.iter().map(|m| (m.slot, seal(&shared(&eph, &m.bell), &to.body))).collect();
    keep.chunks(MOVE_CHUNK)
        .map(|part| {
            let mut m = Move { keep: Some(part.to_vec()), ..base.clone() };
            m.sig = sign(me, &m.digest());
            m
        })
        .collect()
}

/// `bar`: `None` for a kick, `true` for a ban, `false` to lift one.
pub fn out(scope: &Scope, me: &SecretKey, who: Vec<Tag>, bar: Option<bool>, now: u64) -> Out {
    let mut o = Out { head: scope.head(), mods: scope.auth.mods.clone(), mover: scope.auth.mover, by: x_only(&public(me)), at: now, who, bar, sig: vec![] };
    o.sig = sign(me, &o.digest());
    o
}

// ── The phone ────────────────────────────────────────────────────────────────

/// What a phone keeps to read one line's pushes while Vector is closed.
#[derive(Clone)]
pub struct Kept {
    pub line: Line,
    pub body: K,
}

/// A push opened and checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heard {
    pub npub: K,
    pub chan: Tag,
    pub id: Id,
    pub at: u64,
    pub kind: u8,
    pub text: String,
    pub everyone: bool,
    /// How many more this one stands for.
    pub more: u32,
}

/// The push's own payload, before the phone's keys: which line it is for.
pub fn payload(message: &[u8]) -> Option<(Tag, u32, Note)> {
    let v: serde_json::Value = serde_json::from_slice(message).ok()?;
    let data = &v["notification"]["data"];
    (data["vp"].as_u64()? == 2).then_some(())?;
    dec(&crate::unb64url(data["c"].as_str()?).ok()?)
}

/// Read a note with what this phone holds. `None` when its author can't be proven, or it is for
/// another line, message or time than it says.
pub fn read(bell: &Bell, kept: &Kept, more: u32, note: &Note) -> Option<Heard> {
    read_with(&bell.secret(), kept, more, note)
}

pub(super) fn read_with(bell: &SecretKey, kept: &Kept, more: u32, note: &Note) -> Option<Heard> {
    let body: K = match &note.wrap {
        Some((eph, wrapped)) => open(&shared(bell, &PublicKey::from_slice(eph).ok()?), wrapped)?.try_into().ok()?,
        None => kept.body,
    };
    let s: Said = dec(&open(&body, &note.body)?)?;
    if s.line != cut::<8>(&kept.line.0) || s.ring != note.id || s.at != note.at {
        return None;
    }
    if !s.card.valid() || !verify(&x_only(&s.card.key()?), &s.digest(), &s.sig) {
        return None;
    }
    Some(Heard { npub: s.card.npub, chan: s.chan, id: s.id, at: s.at, kind: s.kind, text: s.text, everyone: s.everyone, more })
}

/// The push message around a note: a Declarative Web Push whose fallback says only that
/// something arrived.
pub fn message(origin: &str, hint: &Tag, more: u32, note: &Note) -> crate::Result<Bytes> {
    let msg = serde_json::json!({
        "web_push": 8030,
        "mutable": true,
        "notification": {
            "title": "Vector",
            "body": "New message",
            "navigate": format!("{}/", origin.trim_end_matches('/')),
            "mutable": true,
            "data": { "vp": 2, "c": crate::b64url(&enc(&(hint, more, note))) },
        },
    })
    .to_string()
    .into_bytes();
    if msg.len() > MAX_PLAINTEXT {
        return Err(crate::Error::Format("bell doesn't fit a push".into()));
    }
    Ok(msg)
}

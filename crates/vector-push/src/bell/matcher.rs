//! Who rings. Everything kept is locked: an address is a hash, a registration's settings and
//! push address open only with the key a ring carries, and only while it is handled.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::keys::*;
use super::wire::*;
use crate::rules::{passes, resolve_from, Calls, MessageClass, NotifyLevel, ScopePrefs};

/// How many key changes a phone can stay closed through.
const DEPTH: usize = 100;
const BANS_PER_MOD: usize = 4_096;
const LINKS_PER_ADDRESS: usize = 16;
const DEVICES_PER_OWNER: usize = 16;
/// Phones at one address before newcomers push each other out.
const ROOM: usize = 20_000;
const DAY: u64 = 86_400;
const KEEP: u64 = 90 * DAY;
/// Addresses one is followed back through.
const WALK: usize = 512;
/// What an address remembers of moderators taken off, and of moves that took phones elsewhere:
/// past it the oldest goes.
const FIRED: usize = 128;
const CUTS: usize = 32;
/// The most the state may weigh, about what it takes in memory.
const BUDGET: usize = 2 << 30;
/// A sealed key, and the most a body leaves room for in a push.
const SEALED_KEY: usize = 64;
const MAX_BODY: usize = 1_500;
/// Distinct blocked entries one ring is checked against. The phone checks again.
const BLOCKED: usize = 50_000;

type Refused<T> = Result<T, Refusal>;

/// One phone on one line. Only the phone writes this.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Reg {
    pub owner: K,
    pub seq: u64,
    pub first: u64,
    pub home: K,
    pub wants_all: bool,
    pub prefs: Bytes,
    pub card: Bytes,
}

/// Each phone's copy of a new key: the ephemeral key it was wrapped with, and the wrap.
type Wraps = HashMap<Tag, (Bytes, Bytes)>;

/// Brings another address's phones here. Only the moderator this address names can write one.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Link {
    from: K,
    lock: Bytes,
    cards: Bytes,
    keep: Option<Wraps>,
    /// When it last grew.
    at: u64,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
struct Say {
    at: u64,
    kind: u8,
}
const BACK: u8 = 0;
const KICK: u8 = 1;
const BAN: u8 = 2;

impl Say {
    fn is_out(&self, r: &Reg) -> bool {
        self.kind == BAN || (self.kind == KICK && r.seq / 1000 <= self.at)
    }
}

/// An address.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
struct Room {
    phones: HashSet<Id>,
    links: Vec<Link>,
    mods: Vec<K>,
    mover: K,
    /// Each moderator's own word on each slot.
    says: HashMap<(Tag, K), Say>,
    /// Moves that took phones elsewhere, as the address they went to, the one they left, and
    /// when: rings here pass by whoever that link keeps. The address they went to never reads it.
    cut: Vec<(K, K, u64)>,
    cut_all: u64,
    no_everyone: bool,
    /// Moderators taken off the list since: nothing they lead out of here counts, before or after.
    fired: Vec<K>,
    touched: u64,
}

impl Link {
    fn weight(&self) -> usize {
        200 + 220 * self.keep.as_ref().map_or(0, HashMap::len)
    }
}

impl Room {
    /// About what it takes in memory, its phones aside.
    fn weight(&self) -> usize {
        400 + 40 * self.phones.len() + self.links.iter().map(Link::weight).sum::<usize>() + 90 * self.says.len() + 72 * self.cut.len() + 40 * (self.mods.len() + self.fired.len())
    }

    fn crew(&self) -> HashSet<K> {
        self.mods.iter().copied().collect()
    }

    /// The latest word on a slot, from moderators who still count.
    fn say(&self, o: &Tag, mods: &HashSet<K>) -> Option<Say> {
        if self.says.is_empty() {
            return None;
        }
        mods.iter().filter_map(|m| self.says.get(&(*o, *m))).max_by_key(|s| (s.at, s.kind)).copied()
    }

    fn is_out(&self, r: &Reg, mods: &HashSet<K>) -> bool {
        self.say(&slot(&r.owner), mods).is_some_and(|w| w.is_out(r))
    }

    /// [`say`](Self::say) for everyone at once.
    fn settled(&self, mods: &HashSet<K>) -> HashMap<Tag, Say> {
        let mut out: HashMap<Tag, Say> = HashMap::new();
        for ((t, m), s) in &self.says {
            if mods.contains(m) && out.get(t).is_none_or(|x| (x.at, x.kind) < (s.at, s.kind)) {
                out.insert(*t, *s);
            }
        }
        out
    }

    fn fire(&mut self, who: &[K]) {
        for k in who {
            if !self.fired.contains(k) {
                self.fired.push(*k);
            }
        }
        self.fired.drain(..self.fired.len().saturating_sub(FIRED));
    }

    /// The links phones left here by, with when.
    fn left_by<'a>(&self, rooms: &'a HashMap<K, Room>) -> Vec<(&'a Wraps, u64)> {
        let link = |to: &K, from: &K| rooms.get(to)?.links.iter().find(|l| l.from == *from && l.keep.is_some())?.keep.as_ref();
        self.cut.iter().filter_map(|(to, from, at)| Some((link(to, from)?, *at))).collect()
    }

    fn passed(&self, left: &[(&Wraps, u64)], r: &Reg) -> bool {
        let t = r.seq / 1000;
        self.cut_all >= t || left.iter().any(|(kept, at)| *at >= t && kept.contains_key(&slot(&r.owner)))
    }
}

/// A phone as seen from an address: the key its settings open with there, and its wrapped copy
/// of that address's body key.
struct Seen<'a> {
    dev: Id,
    reg: &'a Reg,
    lock: Option<K>,
    wrap: Option<&'a (Bytes, Bytes)>,
}

/// One phone to push to.
#[derive(Clone)]
pub struct Hand {
    pub dev: Id,
    pub end: Endpoint,
    pub class: MessageClass,
    pub hint: Tag,
    pub chan: Tag,
    /// Without its body, which every phone of the ring shares.
    pub note: Note,
    pub body: Arc<[u8]>,
    /// Where it registered: whose pushes these are, for taking turns.
    pub home: K,
}

/// The state a pusher keeps, and everything that changes it.
#[derive(Serialize, Deserialize, PartialEq)]
pub struct Matcher {
    rooms: HashMap<K, Room>,
    regs: HashMap<Id, Reg>,
    /// The last `seq` of each device that left, while an older one could still come.
    top: HashMap<Id, u64>,
    seen: HashMap<K, u64>,
    /// Decides who gives way in a flood, so whoever sends one can't choose.
    lot: K,
    room: usize,
    budget: usize,
    /// What the state weighed when last looked at, and at most what it has gained since.
    weighed: usize,
    gained: usize,
    #[serde(skip)]
    sweep_at: usize,
    #[serde(skip)]
    top_sweep: usize,
}

impl Default for Matcher {
    fn default() -> Self {
        Matcher { rooms: HashMap::new(), regs: HashMap::new(), top: HashMap::new(), seen: HashMap::new(), lot: crate::random(), room: ROOM, budget: BUDGET, weighed: 0, gained: 0, sweep_at: 0, top_sweep: 0 }
    }
}

/// Whether what a phone registered rings for `r`: the open app's rules over its own settings.
/// `author` says whether a blocked entry is who wrote it.
pub fn rings(p: &Prefs, r: &Ring, named: bool, everyone_ok: bool, author: impl Fn(&Id) -> bool, now_ms: i64) -> Option<MessageClass> {
    if p.hidden.contains(&r.chan) || p.blocked.iter().any(author) {
        return None;
    }
    let mine = |t: &Tag| p.roles.iter().any(|(role, open)| role == t && (*open || everyone_ok));
    let calls = Calls {
        everyone: r.whom.everyone && everyone_ok && p.everyone,
        me: named,
        role: p.role_pings && r.whom.roles.iter().any(mine),
        follow: r.thread.and_then(|t| p.threads.iter().find(|x| x.0 == t)).map(|x| x.1),
    };
    let class = calls.class()?;
    let level = |v: u8| NotifyLevel::from_u8(v).unwrap_or(NotifyLevel::Mentions);
    let own = p.channels.iter().find(|c| c.tag == r.chan).map_or(ScopePrefs::default(), |c| ScopePrefs {
        level: c.level.map(level),
        mute_until: c.mute,
        ..Default::default()
    });
    let parent = ScopePrefs { mute_until: p.mute, ..Default::default() };
    passes(resolve_from(own, parent, level(p.level), now_ms).ring, class).then_some(class)
}

fn is_mod(mods: &[K], mover: &K, hash: &K, by: &K, digest: &K, sig: &[u8]) -> bool {
    mods.len() <= MAX_MODS && crew(mods, mover) == *hash && mods.contains(by) && verify(by, digest, sig)
}

fn fresh(at: u64, now: u64) -> Refused<()> {
    if at.abs_diff(now) > FRESH_SECS { Err(Refusal::Old) } else { Ok(()) }
}

impl Matcher {
    /// Whether this exact request was already handled: a repeat of one that worked is answered
    /// the same way, since the first answer may have been lost.
    fn again(&mut self, d: &K, now: u64) -> bool {
        let live = |t: &u64| *t + 2 * FRESH_SECS > now;
        if self.seen.len() > self.sweep_at.max(100_000) {
            self.seen.retain(|_, t| live(t));
            self.sweep_at = 2 * self.seen.len();
        }
        self.seen.get(d).is_some_and(live)
    }

    /// A phone whose push address is gone, or that left.
    pub fn forget(&mut self, dev: &Id) {
        if let Some(r) = self.regs.remove(dev) {
            self.top.insert(*dev, r.seq);
            if let Some(x) = self.rooms.get_mut(&r.home) {
                x.phones.remove(dev);
            }
        }
    }

    pub fn register(&mut self, r: Register, now: u64) -> Refused<()> {
        let (addr, m) = (r.head.addr(), r.digest());
        fresh(r.seq / 1000, now)?;
        if !verify(&r.head.reg, &m, &r.reg_sig) {
            return Err(Refusal::NotMember);
        }
        if !verify(&r.owner, &m, &r.own_sig) {
            return Err(Refusal::NotYours);
        }
        let last = self.regs.get(&r.dev).map(|x| (x.seq, x.home == addr && !r.gone));
        if let Some((seq, same)) = last.or_else(|| self.top.get(&r.dev).map(|t| (*t, r.gone))) {
            if seq >= r.seq {
                // The same one again: its answer may have been lost.
                return if seq == r.seq && same { Ok(()) } else { Err(Refusal::Stale) };
            }
        }
        if r.prefs.len() > MAX_SEALED_PREFS || r.card.len() > 512 {
            return Err(Refusal::Full);
        }
        if self.rooms.get(&addr).and_then(|x| x.say(&slot(&r.owner), &x.crew())).is_some_and(|s| s.kind == BAN) {
            return Err(Refusal::Barred);
        }
        // A device id belongs to whoever used it first.
        if self.regs.get(&r.dev).is_some_and(|x| x.owner != r.owner) {
            return Err(Refusal::NotYours);
        }
        if let Some(x) = self.rooms.get(&addr).filter(|x| !r.gone && x.phones.len() >= DEVICES_PER_OWNER) {
            if x.phones.iter().filter(|d| **d != r.dev && self.regs[*d].owner == r.owner).count() >= DEVICES_PER_OWNER {
                return Err(Refusal::TooManyDevices);
            }
        }
        let first = self.regs.get(&r.dev).map_or(now, |x| x.first);
        // One that was never here has nothing to leave, and nothing is kept of it.
        let here = self.regs.contains_key(&r.dev);
        self.forget(&r.dev);
        if r.gone {
            if here {
                self.top.insert(r.dev, r.seq);
            }
            if self.top.len() > self.top_sweep.max(100_000) {
                self.top.retain(|_, t| *t / 1000 + 2 * FRESH_SECS > now);
                self.top_sweep = 2 * self.top.len();
            }
            return Ok(());
        }
        self.top.remove(&r.dev);
        self.make_room(&addr, &m, now);
        self.gained += 640 + r.prefs.len() + r.card.len();
        let x = self.rooms.entry(addr).or_default();
        x.phones.insert(r.dev);
        x.touched = now;
        let reg = Reg { owner: r.owner, seq: r.seq, first, home: addr, wants_all: r.wants_all, prefs: r.prefs, card: r.card };
        self.regs.insert(r.dev, reg);
        Ok(())
    }

    /// When an address is full, one of the last day's arrivals gives way, so a flood pushes out
    /// itself. Only one that goes on for days reaches further back, and then into the newest half.
    fn make_room(&mut self, addr: &K, digest: &K, now: u64) {
        let Some(x) = self.rooms.get(addr).filter(|x| x.phones.len() >= self.room) else { return };
        let mods = x.crew();
        let (mut outs, mut stay): (Vec<Id>, Vec<Id>) = x.phones.iter().partition(|d| x.is_out(&self.regs[*d], &mods));
        outs.sort_unstable();
        stay.sort_by_key(|d| (self.regs[d].first, *d));
        let draw = |from: &[Id]| {
            let n = u64::from_be_bytes(cut(&h("lot", &[&self.lot, digest])));
            from.get((n % from.len().max(1) as u64) as usize).copied()
        };
        let newest: Vec<Id> = stay.iter().filter(|d| self.regs[*d].first + DAY > now).copied().collect();
        let gone = if newest.len() >= self.room {
            draw(&newest)
        } else if x.phones.len() >= 3 * self.room {
            outs.first().copied().or_else(|| draw(&stay[stay.len() / 2..]))
        } else {
            None
        };
        let Some(dev) = gone else { return };
        let evicted = self.regs[&dev].owner;
        self.forget(&dev);
        if !self.rooms[addr].phones.iter().any(|d| self.regs[d].owner == evicted) {
            // Its kick has nothing left to keep out, and would use up the moderator's allowance.
            if let Some(x) = self.rooms.get_mut(addr) {
                x.says.retain(|k, s| s.kind != KICK || k.0 != slot(&evicted));
            }
        }
    }

    /// Every phone at an address: those that came themselves, then those its links bring, as
    /// they stand now, nearest first. Nothing another address's moderators wrote counts unless
    /// this one lists them too.
    fn at<'a>(&'a self, a: &K, lock: Option<K>) -> (Vec<Seen<'a>>, HashSet<K>) {
        self.walk(a, lock, |_| {})
    }

    /// [`at`](Self::at), handing `out` each phone a moderator has out.
    fn walk<'a>(&'a self, a: &K, lock: Option<K>, mut out: impl FnMut(&'a Reg)) -> (Vec<Seen<'a>>, HashSet<K>) {
        struct Stop<'a> {
            room: &'a Room,
            lock: Option<K>,
            up: Option<(usize, Option<&'a Wraps>)>,
            depth: usize,
            out: HashMap<Tag, Say>,
        }
        let Some(room) = self.rooms.get(a) else { return (vec![], HashSet::new()) };
        let mut all = HashSet::from([*a]);
        let mods = room.crew();
        let mut stops = vec![Stop { room, lock, up: None, depth: 0, out: room.settled(&mods) }];
        let (mut i, mut seen) = (0, vec![]);
        while i < stops.len() {
            let (room, lock, depth) = (stops[i].room, stops[i].lock, stops[i].depth);
            if depth < DEPTH && stops.len() < WALK {
                let named = room.links.iter().filter(|l| l.keep.is_some());
                for l in named.chain(room.links.iter().filter(|l| l.keep.is_none())) {
                    let Some(from) = self.rooms.get(&l.from) else { continue };
                    if from.fired.contains(&room.mover) || !all.insert(l.from) {
                        continue;
                    }
                    let lock = lock.and_then(|k| open(&k, &l.lock)).and_then(|k| k.try_into().ok());
                    stops.push(Stop { room: from, lock, up: Some((i, l.keep.as_ref())), depth: depth + 1, out: from.settled(&mods) });
                }
            }
            'phone: for d in &room.phones {
                let reg = &self.regs[d];
                let t = slot(&reg.owner);
                let (mut j, mut wrap) = (i, None);
                loop {
                    let s = &stops[j];
                    if s.out.get(&t).is_some_and(|w| w.is_out(reg)) {
                        out(reg);
                        continue 'phone;
                    }
                    let Some((up, keep)) = s.up else { break };
                    if let Some(k) = keep {
                        let Some(w) = k.get(&t) else { continue 'phone };
                        wrap = Some(w);
                    }
                    j = up;
                }
                seen.push(Seen { dev: *d, reg, lock, wrap });
            }
            i += 1;
        }
        (seen, all)
    }

    /// The phones a ring at `a` would consider.
    pub fn here(&self, a: &K) -> HashSet<Id> {
        let Some(r) = self.rooms.get(a) else { return HashSet::new() };
        let left = r.left_by(&self.rooms);
        self.at(a, None).0.iter().filter(|s| !r.passed(&left, s.reg)).map(|s| s.dev).collect()
    }

    pub fn move_to(&mut self, m: Move, now: u64) -> Refused<()> {
        let (a, to, d) = (m.head.addr(), m.to.addr(), m.digest());
        if self.again(&d, now) {
            return Ok(());
        }
        fresh(m.at, now)?;
        let key = |b: &Bytes| b.len() <= SEALED_KEY;
        let sound = match &m.keep {
            None => m.eph.is_empty(),
            Some(k) => (m.eph.len() == 33 || k.is_empty()) && key(&m.eph) && k.len() <= MOVE_CHUNK && k.iter().all(|(_, w)| key(w)),
        };
        if !sound || !key(&m.lock) || !key(&m.cards) || m.fire.len() > MAX_MODS {
            return Err(Refusal::Full);
        }
        if !is_mod(&m.mods, &m.mover, &m.head.crew, &m.by, &d, &m.sig) {
            return Err(Refusal::NotMod);
        }
        // Only the moderator the target names can fill it.
        let names_them = m.to_mods.len() <= MAX_MODS && m.to_mods.contains(&m.by) && crew(&m.to_mods, &m.by) == m.to.crew;
        if !names_them || a == to || (m.keep.is_none() && m.to.reg != m.head.reg) {
            return Err(Refusal::Address);
        }
        if self.rooms.get(&a).ok_or(Refusal::Nowhere)?.fired.contains(&m.by) {
            return Err(Refusal::NotMod);
        }
        let keep: Option<Wraps> = m.keep.map(|k| k.into_iter().map(|(t, w)| (t, (m.eph.clone(), w))).collect());
        let target = self.rooms.entry(to).or_default();
        let old = target.links.iter().position(|l| l.from == a && l.keep.is_some() == keep.is_some());
        if old.is_none() && target.links.len() >= LINKS_PER_ADDRESS {
            return Err(Refusal::Full);
        }
        target.touched = now;
        target.mods = m.to_mods.clone();
        target.mover = m.by;
        // Listed again by somebody above them.
        if !target.fired.contains(&m.by) {
            let below: HashSet<&K> = m.to_mods.iter().skip_while(|k| **k != m.by).collect();
            target.fired.retain(|k| !below.contains(k));
        }
        self.gained += 1_000 + 220 * keep.as_ref().map_or(0, HashMap::len) + 90 * m.out.len();
        for o in m.out.iter().take(BANS_PER_MOD) {
            target.says.insert((*o, m.by), Say { at: m.at, kind: BAN });
        }
        if let Some(from) = self.rooms.get_mut(&a) {
            from.touched = now;
        }
        // Nobody takes off someone above them.
        let rank = |k: &K| m.mods.iter().position(|x| x == k);
        let fire: Vec<K> = m.fire.iter().filter(|k| rank(k) > rank(&m.by)).copied().collect();
        // What a move shuts out, it shuts out at every address behind it that opens with the same
        // secret; who it takes off, everywhere behind it.
        let (mut back, mut done) = (VecDeque::from([(a, true)]), HashSet::new());
        while let Some((k, same)) = back.pop_front() {
            if k == to || done.len() >= 2 * WALK || !done.insert((k, same)) {
                continue;
            }
            let Some(x) = self.rooms.get_mut(&k) else { continue };
            let was = x.weight();
            x.fire(&fire);
            if same && m.cut {
                match &keep {
                    Some(_) => {
                        x.cut.retain(|c| (c.0, c.1) != (to, a));
                        x.cut.push((to, a, m.at));
                        x.cut.drain(..x.cut.len().saturating_sub(CUTS));
                    }
                    None => x.cut_all = m.at,
                }
            }
            self.gained += x.weight().saturating_sub(was);
            if same && m.to.everyone != m.head.everyone {
                x.no_everyone = true;
            }
            let mover = x.mover;
            let next: Vec<(K, bool)> = x.links.iter().map(|l| (l.from, same && l.keep.is_none())).collect();
            back.extend(next.into_iter().filter(|(f, _)| self.rooms.get(f).is_some_and(|r| !r.fired.contains(&mover))));
        }
        let Some(target) = self.rooms.get_mut(&to) else { return Err(Refusal::Nowhere) };
        match old {
            Some(i) => {
                let l = &mut target.links[i];
                l.lock = m.lock;
                l.cards = m.cards;
                l.at = now;
                if let (Some(old), Some(new)) = (&mut l.keep, keep) {
                    old.extend(new);
                }
            }
            None => target.links.push(Link { from: a, lock: m.lock, cards: m.cards, keep, at: now }),
        }
        self.seen.insert(d, now);
        Ok(())
    }

    pub fn out(&mut self, o: Out, now: u64) -> Refused<()> {
        let d = o.digest();
        if self.again(&d, now) {
            return Ok(());
        }
        fresh(o.at, now)?;
        if !is_mod(&o.mods, &o.mover, &o.head.crew, &o.by, &d, &o.sig) {
            return Err(Refusal::NotMod);
        }
        let most = 3 * self.room;
        let Some(r) = self.rooms.get_mut(&o.head.addr()) else { return Err(Refusal::Nowhere) };
        if r.fired.contains(&o.by) {
            return Err(Refusal::NotMod);
        }
        r.mods = o.mods;
        self.gained += 90 * o.who.len();
        let kind = match o.bar {
            None => KICK,
            Some(true) => BAN,
            Some(false) => BACK,
        };
        let used = r.says.iter().filter(|(k, s)| k.1 == o.by && s.kind == kind).count();
        let mut left = (if kind == BAN { BANS_PER_MOD } else { most }).saturating_sub(used);
        for w in o.who {
            let old = r.says.get(&(w, o.by)).copied();
            if old.is_some_and(|s| (s.at, s.kind) >= (o.at, kind)) {
                continue;
            }
            if old.is_none_or(|s| s.kind != kind) {
                left = left.checked_sub(1).ok_or(Refusal::Full)?;
            }
            r.says.insert((w, o.by), Say { at: o.at, kind });
        }
        self.seen.insert(d, now);
        Ok(())
    }

    /// Phones and addresses not heard from for 90 days go.
    pub fn tidy(&mut self, now: u64) {
        let gone: Vec<Id> = self.regs.iter().filter(|(_, r)| r.seq / 1000 + KEEP < now).map(|x| *x.0).collect();
        for d in gone {
            self.forget(&d);
        }
        // A kick of a phone that has gone has nothing left to keep out; a ban waits for it a while.
        let held: HashSet<Tag> = self.regs.values().map(|r| slot(&r.owner)).collect();
        for r in self.rooms.values_mut() {
            r.says.retain(|(t, _), s| held.contains(t) || s.at + (if s.kind == BAN { KEEP } else { DAY }) >= now);
        }
        // A link to an address with nobody left at it, or behind it, has done its job.
        loop {
            let before = self.rooms.len();
            self.rooms.retain(|_, r| {
                let bare = r.links.is_empty() && r.says.is_empty() && r.touched + DAY < now;
                !r.phones.is_empty() || (r.touched + KEEP >= now && !bare)
            });
            if self.rooms.len() == before {
                break;
            }
            let left: HashSet<K> = self.rooms.keys().copied().collect();
            for r in self.rooms.values_mut() {
                r.links.retain(|l| left.contains(&l.from));
            }
        }
        self.top.retain(|_, t| *t / 1000 + 2 * FRESH_SECS > now);
        self.seen.retain(|_, t| *t + 2 * FRESH_SECS > now);
    }

    /// Signed by a moderator, so strangers can't count a Community.
    pub fn may_ask(&self, a: &Ask, now: u64) -> Refused<K> {
        fresh(a.at, now)?;
        let at = a.head.addr();
        if !is_mod(&a.mods, &a.mover, &a.head.crew, &a.by, &a.digest(), &a.sig) || self.rooms.get(&at).is_some_and(|r| r.fired.contains(&a.by)) {
            return Err(Refusal::NotMod);
        }
        if !self.rooms.contains_key(&at) {
            return Err(Refusal::Nowhere);
        }
        Ok(at)
    }

    /// For a moderator building a move: every phone here, with the card only members can open.
    pub fn list(&self, a: &Ask, now: u64) -> Refused<List> {
        let at = self.may_ask(a, now)?;
        let mut out: Vec<&Reg> = vec![];
        let (seen, all) = self.walk(&at, None, |r| out.push(r));
        let once = |regs: &mut dyn Iterator<Item = &Reg>| {
            let mut had = HashSet::new();
            regs.filter(|r| had.insert(r.owner)).map(|r| (slot(&r.owner), r.home, r.card.clone())).collect()
        };
        Ok(List {
            slots: once(&mut seen.iter().map(|s| s.reg)),
            outs: once(&mut out.into_iter()),
            links: all.iter().flat_map(|a| self.rooms[a].links.iter().map(move |l| (l.from, *a, l.cards.clone()))).collect(),
        })
    }

    /// How many phones a ring here would consider, and every address they came through.
    pub fn reach(&self, a: &Ask, now: u64) -> Refused<(u32, Vec<K>)> {
        let at = self.may_ask(a, now)?;
        Ok((self.here(&at).len() as u32, self.at(&at, None).1.into_iter().collect()))
    }

    /// Whether anyone is at these addresses, and whether anyone there wants every message.
    pub fn board(&self, at: &[K]) -> (bool, bool) {
        at.iter().flat_map(|a| self.here(a)).fold((false, false), |b, d| (true, b.1 | self.regs[&d].wants_all))
    }

    pub fn addresses(r: &Ring) -> Vec<K> {
        r.auths.iter().take(4).map(|(crew, everyone)| address(&r.reg, &r.ring, crew, everyone)).collect()
    }

    /// Everyone this message rings. `now` in seconds.
    pub fn ring(&mut self, r: &Ring, now: u64) -> Refused<Vec<Hand>> {
        let at = Self::addresses(r);
        // Cheap refusals first: nothing is stored for an address nobody registered at.
        if !at.iter().any(|a| self.rooms.contains_key(a)) {
            return Err(Refusal::Nobody);
        }
        fresh(r.at, now)?;
        if r.body.len() > MAX_BODY {
            return Err(Refusal::Full);
        }
        let once = h("ring", &[&r.reg, &r.id]);
        if self.again(&once, now) {
            return Err(Refusal::Repeat);
        }
        let digest = r.digest();
        if !verify(&r.ring, &digest, &r.sig) {
            return Err(Refusal::MayNotPost);
        }
        let people: HashSet<Id> = r.whom.people.iter().take(MAX_NAMED).copied().collect();
        let mut wrote: HashMap<Id, bool> = HashMap::new();
        let mut had: HashSet<Id> = HashSet::new();
        let mut touched = HashSet::new();
        let mut newer: Vec<(&Room, HashSet<K>)> = vec![];
        let (mut out, mut anyone) = (vec![], false);
        let body: Arc<[u8]> = r.body.as_slice().into();
        for (i, a) in at.iter().enumerate() {
            let Some(room) = self.rooms.get(a) else { continue };
            let (phones, all) = self.at(a, Some(r.lock));
            touched.extend(all);
            anyone |= !phones.is_empty();
            let left = room.left_by(&self.rooms);
            let everyone_ok = !room.no_everyone && r.every_sigs.get(i).is_some_and(|s| verify(&r.auths[i].1, &digest, s));
            for s in phones {
                // Out at a newer address is out here too, never the other way round.
                if had.contains(&s.dev) || room.passed(&left, s.reg) || newer.iter().any(|(b, mods)| b.is_out(s.reg, mods)) {
                    continue;
                }
                let Some(p) = s.lock.and_then(|k| Prefs::open(&k, &s.reg.prefs)) else { continue };
                had.insert(s.dev);
                for b in p.blocked.iter().take(BLOCKED.saturating_sub(wrote.len())) {
                    wrote.entry(*b).or_insert_with(|| author_hash(b, &r.author.0) == r.author.1);
                }
                let Some(class) = rings(&p, r, people.contains(&p.me), everyone_ok, |b| wrote.get(b).is_some_and(|w| *w), now as i64 * 1000) else { continue };
                let why = match class {
                    MessageClass::Everyone => 0,
                    MessageClass::Mention => 1,
                    MessageClass::Normal => 2,
                };
                let note = Note { id: r.id, at: r.at, wrap: s.wrap.cloned(), why, body: vec![] };
                out.push(Hand { dev: s.dev, end: p.end, class, hint: p.hint, chan: r.chan, note, body: body.clone(), home: s.reg.home });
            }
            newer.push((room, room.crew()));
        }
        if !anyone {
            return Err(Refusal::Nobody);
        }
        self.seen.insert(once, now);
        for a in touched {
            if let Some(x) = self.rooms.get_mut(&a) {
                x.touched = now;
            }
        }
        Ok(out)
    }

    /// The most the state may weigh, in bytes.
    pub fn set_budget(&mut self, bytes: usize) {
        self.budget = bytes;
    }

    fn weigh(&self) -> usize {
        self.rooms.values().map(Room::weight).sum::<usize>() + self.regs.values().map(|r| 300 + r.prefs.len() + r.card.len()).sum::<usize>()
    }

    /// Keep within the budget. What a flood brought goes first: phones, links or moderators'
    /// words of the last day, whichever weigh most, wherever they are. Only one that lasts
    /// reaches further back, into the newer half.
    fn lighten(&mut self, now: u64) {
        if self.weighed + self.gained <= self.budget {
            return;
        }
        (self.weighed, self.gained) = (self.weigh(), 0);
        if self.weighed <= self.budget / 20 * 19 {
            return;
        }
        self.drop_since(now.saturating_sub(DAY), now);
        if self.weighed > self.budget / 10 * 9 {
            let mut ages: Vec<u64> = self.regs.values().map(|r| r.first).collect();
            let mid = ages.len() / 2;
            let half = if ages.is_empty() { 0 } else { *ages.select_nth_unstable(mid).1 };
            self.drop_since(half.saturating_sub(1), now);
        }
    }

    /// Drop some of what came after `since`, by lot, until the state is well within its budget.
    fn drop_since(&mut self, since: u64, now: u64) {
        enum Unit {
            Phone(Id),
            Link(K, K, bool),
            Words(K, K),
        }
        let mut words: HashMap<(K, K), usize> = HashMap::new();
        let mut kinds: [Vec<(usize, K, Unit)>; 3] = Default::default();
        let lot = h("light", &[&self.lot, &now.to_be_bytes(), &(self.weighed as u64).to_be_bytes()]);
        for (d, r) in self.regs.iter().filter(|(_, r)| r.first > since) {
            kinds[0].push((340 + r.prefs.len() + r.card.len(), h("lot", &[&lot, d]), Unit::Phone(*d)));
        }
        for (a, r) in &self.rooms {
            for l in r.links.iter().filter(|l| l.at > since) {
                kinds[1].push((l.weight(), h("lot", &[&lot, a, &l.from]), Unit::Link(*a, l.from, l.keep.is_some())));
            }
            for ((_, m), _) in r.says.iter().filter(|(_, s)| s.at > since) {
                *words.entry((*a, *m)).or_default() += 90;
            }
        }
        kinds[2].extend(words.into_iter().map(|((a, m), n)| (n, h("lot", &[&lot, &a, &m]), Unit::Words(a, m))));
        for k in &mut kinds[..2] {
            k.sort_unstable_by_key(|u| u.1);
        }
        // No honest moderator says thousands of things in a day.
        kinds[2].sort_unstable_by_key(|u| (u.0.ilog2(), u.1));
        let mut left: Vec<usize> = kinds.iter().map(|k| k.iter().map(|u| u.0).sum()).collect();
        while self.weighed > self.budget / 10 * 9 {
            let most = (0..3).max_by_key(|i| left[*i]).unwrap_or(0);
            let Some((weight, _, unit)) = kinds[most].pop() else { break };
            left[most] -= weight;
            self.weighed = self.weighed.saturating_sub(weight);
            let room = match unit {
                Unit::Phone(d) => {
                    let Some(r) = self.regs.remove(&d) else { continue };
                    if let Some(x) = self.rooms.get_mut(&r.home) {
                        x.phones.remove(&d);
                    }
                    r.home
                }
                Unit::Link(a, from, keep) => {
                    if let Some(x) = self.rooms.get_mut(&a) {
                        x.links.retain(|l| l.from != from || l.keep.is_some() != keep);
                    }
                    a
                }
                Unit::Words(a, m) => {
                    if let Some(x) = self.rooms.get_mut(&a) {
                        x.says.retain(|(_, by), s| *by != m || s.at <= since);
                    }
                    a
                }
            };
            if self.rooms.get(&room).is_some_and(|x| x.phones.is_empty() && x.links.is_empty() && x.says.is_empty()) {
                self.weighed = self.weighed.saturating_sub(self.rooms.remove(&room).map_or(0, |x| x.weight()));
            }
        }
    }

    /// Every address requests at these would look at, nearest first, those with nobody included.
    pub fn behind(&self, at: &[K]) -> Vec<K> {
        let mut had = HashSet::new();
        let mut all: Vec<K> = at.iter().copied().filter(|a| had.insert(*a)).collect();
        let mut i = 0;
        while i < all.len() && all.len() < WALK {
            if let Some(r) = self.rooms.get(&all[i]) {
                let counts = |l: &&Link| self.rooms.get(&l.from).is_some_and(|f| !f.fired.contains(&r.mover));
                all.extend(r.links.iter().filter(counts).map(|l| l.from).filter(|k| had.insert(*k)).take(LINKS_PER_ADDRESS));
            }
            i += 1;
        }
        all
    }

    /// How many phones came to an address themselves.
    pub fn phones(&self, a: &K) -> usize {
        self.rooms.get(a).map_or(0, |r| r.phones.len())
    }

    /// Addresses, then phones.
    pub fn counts(&self) -> (usize, usize) {
        (self.rooms.len(), self.regs.len())
    }

    // ── What is written down ─────────────────────────────────────────────────

    /// The whole state, sealed under a key kept apart from it.
    pub fn save(&self, rest: &K) -> Bytes {
        seal(rest, &enc(self))
    }

    pub fn load(rest: &K, disk: &[u8]) -> Option<Self> {
        dec(&open(rest, disk)?)
    }

    /// Make a change, now or from the journal. Everything here lands the same way twice, eviction
    /// included. The second half says whether it must be written down.
    pub fn apply(&mut self, e: Entry) -> (Refused<()>, bool) {
        let at = match &e {
            Entry::Register(_, now) | Entry::Move(_, now) | Entry::Out(_, now) => *now,
            Entry::Forget(_) | Entry::Rang(..) | Entry::Tidy(_) => 0,
        };
        let done = match e {
            Entry::Register(r, now) => self.register(r, now),
            Entry::Move(m, now) => self.move_to(m, now),
            Entry::Out(o, now) => self.out(o, now),
            Entry::Forget(dev) => {
                self.forget(&dev);
                Ok(())
            }
            Entry::Rang(once, at, now) => {
                self.seen.insert(once, now);
                for a in at {
                    for k in self.at(&a, None).1 {
                        if let Some(x) = self.rooms.get_mut(&k) {
                            x.touched = now;
                        }
                    }
                }
                Ok(())
            }
            Entry::Tidy(now) => {
                self.tidy(now);
                Ok(())
            }
        };
        if at > 0 {
            self.lighten(at);
        }
        // A full allowance still took what fitted.
        let kept = matches!(done, Ok(()) | Err(Refusal::Full));
        (done, kept)
    }

    /// What to write down for a ring that was taken.
    pub fn rang(r: &Ring, now: u64) -> Entry {
        Entry::Rang(h("ring", &[&r.reg, &r.id]), Self::addresses(r), now)
    }

    #[cfg(test)]
    pub(super) fn set_room(&mut self, room: usize) {
        self.room = room;
    }

    #[cfg(test)]
    pub(super) fn words(&self, a: &K) -> usize {
        self.rooms.get(a).map_or(0, |r| r.says.len())
    }

    #[cfg(test)]
    pub(super) fn forget_seen(&mut self) {
        self.seen.clear();
    }

    #[cfg(test)]
    pub(super) fn addrs(&self) -> impl Iterator<Item = &K> {
        self.rooms.keys()
    }

    #[cfg(test)]
    pub(super) fn regs(&self) -> impl Iterator<Item = (&Id, &Reg)> {
        self.regs.iter()
    }
}

/// One change to the state, with when it happened.
#[derive(Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
pub enum Entry {
    Register(Register, u64),
    Move(Move, u64),
    Out(Out, u64),
    Forget(Id),
    Rang(K, Vec<K>, u64),
    Tidy(u64),
}

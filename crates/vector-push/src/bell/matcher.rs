//! Who rings. Everything kept is locked: an address is a hash, a registration's settings and
//! push address open only with the key a ring carries, and only while it is handled.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::keys::*;
use super::opener::Opener;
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
pub const BUDGET: usize = 2 << 30;
/// A sealed key, and the most a body leaves room for in a push.
const SEALED_KEY: usize = 60;
const MAX_BODY: usize = 1_500;
/// Bans and kicks one moderator restates at an address in a day, at most, unless it's a flood.
const MANY_WORDS: usize = 1_024;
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

impl Reg {
    fn weight(&self) -> usize {
        300 + self.prefs.len() + self.card.len()
    }
}

/// Each phone's copy of a new key, with the ephemeral key it was wrapped with. In two halves, as
/// serde stops at 32 bytes.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
struct Wraps {
    ephs: Vec<Bytes>,
    to: HashMap<Tag, (u32, [u8; 32], [u8; SEALED_KEY - 32])>,
}

impl Wraps {
    fn add(&mut self, eph: Bytes, to: Vec<(Tag, Bytes)>) {
        let i = self.ephs.iter().position(|e| *e == eph).unwrap_or_else(|| {
            self.ephs.push(eph);
            self.ephs.len() - 1
        });
        for (t, w) in to {
            if let Some((a, b)) = w.split_first_chunk().and_then(|(a, b)| Some((*a, b.try_into().ok()?))) {
                self.to.insert(t, (i as u32, a, b));
            }
        }
        // Sent again under other keys, the first ones stand for nobody.
        if self.ephs.len() > 2 * self.to.len() + 8 {
            let used: HashSet<u32> = self.to.values().map(|w| w.0).collect();
            let mut now = HashMap::new();
            for (i, e) in std::mem::take(&mut self.ephs).into_iter().enumerate().filter(|(i, _)| used.contains(&(*i as u32))) {
                now.insert(i as u32, self.ephs.len() as u32);
                self.ephs.push(e);
            }
            self.to.values_mut().for_each(|w| w.0 = now[&w.0]);
        }
    }

    fn join(&mut self, more: Wraps) {
        for (i, eph) in more.ephs.iter().enumerate() {
            let to = more.to.iter().filter(|(_, w)| w.0 as usize == i).map(|(t, (_, a, b))| (*t, [&a[..], b].concat()));
            self.add(eph.clone(), to.collect());
        }
    }

    fn get(&self, t: &Tag) -> Option<(Bytes, Bytes)> {
        let (i, a, b) = self.to.get(t)?;
        Some((self.ephs.get(*i as usize)?.clone(), [&a[..], b].concat()))
    }

    fn weight(&self) -> usize {
        120 * self.to.len() + 64 * self.ephs.len()
    }
}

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

/// What a moderator's words weigh.
fn said(words: usize) -> usize {
    100 + 45 * words
}

/// An address.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
struct Room {
    phones: HashSet<Id>,
    /// Those of `phones` that want every message, so one naming nobody looks at no others.
    #[serde(skip)]
    wanting: HashSet<Id>,
    links: Vec<Link>,
    mods: Vec<K>,
    mover: K,
    /// Each moderator's own word on each slot.
    says: HashMap<K, HashMap<Tag, Say>>,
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
        200 + self.keep.as_ref().map_or(0, Wraps::weight)
    }
}

impl Room {
    /// About what it takes in memory, its phones' settings aside.
    fn weight(&self) -> usize {
        self.shell() + 40 * (self.phones.len() + self.wanting.len()) + self.links.iter().map(Link::weight).sum::<usize>() + self.says.values().map(|w| said(w.len())).sum::<usize>()
    }

    /// What it takes however little is at it.
    fn shell(&self) -> usize {
        400 + 72 * self.cut.len() + 40 * (self.mods.len() + self.fired.len())
    }

    /// The shell, split over what keeps the address there.
    fn share(&self) -> usize {
        self.shell() / (self.phones.len() + self.links.len() + self.says.len()).max(1)
    }

    fn take(&mut self, dev: &Id) {
        self.phones.remove(dev);
        self.wanting.remove(dev);
    }

    fn is_bare(&self) -> bool {
        self.phones.is_empty() && self.links.is_empty() && self.says.is_empty()
    }

    fn crew(&self) -> HashSet<K> {
        self.mods.iter().copied().collect()
    }

    /// The latest word on a slot, from moderators who still count.
    fn say(&self, o: &Tag, mods: &HashSet<K>) -> Option<Say> {
        if self.says.is_empty() {
            return None;
        }
        mods.iter().filter_map(|m| self.says.get(m)?.get(o)).max_by_key(|s| (s.at, s.kind)).copied()
    }

    fn is_out(&self, r: &Reg, mods: &HashSet<K>) -> bool {
        self.say(&slot(&r.owner), mods).is_some_and(|w| w.is_out(r))
    }

    /// [`say`](Self::say) for everyone at once.
    fn settled(&self, mods: &HashSet<K>) -> HashMap<Tag, Say> {
        let mut out: HashMap<Tag, Say> = HashMap::new();
        for (t, s) in self.says.iter().filter(|(m, _)| mods.contains(*m)).flat_map(|(_, w)| w) {
            if out.get(t).is_none_or(|x| (x.at, x.kind) < (s.at, s.kind)) {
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
        self.cut_all >= t || left.iter().any(|(kept, at)| *at >= t && kept.to.contains_key(&slot(&r.owner)))
    }
}

/// A phone as seen from an address: the key its settings open with there, and its wrapped copy
/// of that address's body key.
struct Seen<'a> {
    dev: Id,
    reg: &'a Reg,
    lock: Option<K>,
    wrap: Option<(&'a Wraps, Tag)>,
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

impl Hand {
    /// About what it takes in memory.
    pub fn weight(&self) -> usize {
        700 + self.end.url.len() + self.end.vapid.len() + self.end.origin.len()
    }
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

/// One address of a chain, and how it was reached.
struct Stop<'a> {
    room: &'a Room,
    lock: Option<K>,
    up: Option<(usize, Option<&'a Wraps>)>,
    depth: usize,
    out: HashMap<Tag, Say>,
}

/// Something a flood may have brought.
enum Unit {
    Phone(Id),
    Link(K, K, bool),
    /// What one moderator said of others at one address.
    Words(K, K),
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
                x.take(dev);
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
        let was = self.takes(&addr);
        let x = self.rooms.entry(addr).or_default();
        x.phones.insert(r.dev);
        if r.wants_all {
            x.wanting.insert(r.dev);
        }
        x.touched = now;
        let reg = Reg { owner: r.owner, seq: r.seq, first, home: addr, wants_all: r.wants_all, prefs: r.prefs, card: r.card };
        self.gained += reg.weight() + self.takes(&addr) - was;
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
                let t = slot(&evicted);
                x.says.retain(|_, w| {
                    if w.get(&t).is_some_and(|s| s.kind == KICK) {
                        w.remove(&t);
                    }
                    !w.is_empty()
                });
            }
        }
    }

    /// Every phone at an address: those that came themselves, then those its links bring, as
    /// they stand now, nearest first. Nothing another address's moderators wrote counts unless
    /// this one lists them too.
    fn at<'a>(&'a self, a: &K, lock: Option<K>) -> (Vec<Seen<'a>>, HashSet<K>) {
        let (stops, all) = self.chain(a, lock);
        let mut seen = vec![];
        self.phones_of(&stops, false, |_| {}, |s| {
            seen.push(s);
            true
        });
        (seen, all)
    }

    /// The addresses whose phones `a` holds, nearest first: what every look at them starts from.
    fn chain<'a>(&'a self, a: &K, lock: Option<K>) -> (Vec<Stop<'a>>, HashSet<K>) {
        let Some(room) = self.rooms.get(a) else { return Default::default() };
        let mut all = HashSet::from([*a]);
        let mods = room.crew();
        let mut stops = vec![Stop { room, lock, up: None, depth: 0, out: room.settled(&mods) }];
        let mut i = 0;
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
            i += 1;
        }
        (stops, all)
    }

    /// Visit each phone along `stops` until `visit` says to stop, handing `out` each a moderator
    /// has out.
    fn phones_of<'a>(&'a self, stops: &[Stop<'a>], wanting: bool, mut out: impl FnMut(&'a Reg), mut visit: impl FnMut(Seen<'a>) -> bool) {
        for (i, stop) in stops.iter().enumerate() {
            'phone: for d in if wanting { &stop.room.wanting } else { &stop.room.phones }.iter() {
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
                        if !k.to.contains_key(&t) {
                            continue 'phone;
                        }
                        wrap = Some((k, t));
                    }
                    j = up;
                }
                if !visit(Seen { dev: *d, reg, lock: stop.lock, wrap }) {
                    return;
                }
            }
        }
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
            Some(k) => (m.eph.len() == 33 || k.is_empty()) && key(&m.eph) && k.len() <= MOVE_CHUNK && k.iter().all(|(_, w)| w.len() == SEALED_KEY),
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
        // Kept only for phones that are there, so a copy costs whoever made it up a phone.
        let keep: Option<Wraps> = m.keep.map(|k| {
            let there: HashSet<Tag> = self.at(&a, None).0.iter().map(|s| slot(&s.reg.owner)).collect();
            let mut kept = Wraps::default();
            kept.add(m.eph.clone(), k.into_iter().filter(|(t, _)| there.contains(t)).collect());
            kept
        });
        let was = self.takes(&to);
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
        if !m.out.is_empty() {
            let out = m.out.iter().take(BANS_PER_MOD).map(|o| (*o, Say { at: m.at, kind: BAN }));
            target.says.entry(m.by).or_default().extend(out);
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
                    old.join(new);
                }
            }
            None => target.links.push(Link { from: a, lock: m.lock, cards: m.cards, keep, at: now }),
        }
        self.gained += self.takes(&to).saturating_sub(was);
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
        let (most, a) = (3 * self.room, o.head.addr());
        let was = self.takes(&a);
        let Some(r) = self.rooms.get_mut(&a) else { return Err(Refusal::Nowhere) };
        if r.fired.contains(&o.by) {
            return Err(Refusal::NotMod);
        }
        r.mods = o.mods;
        let kind = match o.bar {
            None => KICK,
            Some(true) => BAN,
            Some(false) => BACK,
        };
        let mut mine = r.says.remove(&o.by).unwrap_or_default();
        let used = mine.values().filter(|s| s.kind == kind).count();
        let mut left = (if kind == BAN { BANS_PER_MOD } else { most }).saturating_sub(used);
        let mut full = false;
        for w in o.who {
            let old = mine.get(&w).copied();
            if old.is_some_and(|s| (s.at, s.kind) >= (o.at, kind)) {
                continue;
            }
            if old.is_none_or(|s| s.kind != kind) {
                if left == 0 {
                    full = true;
                    break;
                }
                left -= 1;
            }
            mine.insert(w, Say { at: o.at, kind });
        }
        if !mine.is_empty() {
            r.says.insert(o.by, mine);
        }
        self.gained += self.takes(&a).saturating_sub(was);
        if full {
            return Err(Refusal::Full);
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
            r.says.retain(|_, w| {
                w.retain(|t, s| held.contains(t) || s.at + (if s.kind == BAN { KEEP } else { DAY }) >= now);
                !w.is_empty()
            });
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
        let mut seen = vec![];
        let (stops, all) = self.chain(&at, None);
        self.phones_of(&stops, false, |r| out.push(r), |s| {
            seen.push(s);
            true
        });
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
        let mut board = (false, false);
        for (i, a) in at.iter().enumerate() {
            let Some(room) = self.rooms.get(a).filter(|_| !at[..i].contains(a)) else { continue };
            let left = room.left_by(&self.rooms);
            let (stops, _) = self.chain(a, None);
            for wanting in [true, false] {
                if if wanting { board.1 } else { board.0 } {
                    continue;
                }
                self.phones_of(&stops, wanting, |_| {}, |s| {
                    let found = !room.passed(&left, s.reg);
                    board = (board.0 | found, board.1 | (found && wanting));
                    !found
                });
            }
        }
        board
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
        // One that calls on no Role, thread or @everyone rings only whom it names and whoever
        // wants every message: nobody else's settings need opening.
        let plain = r.thread.is_none() && r.whom.roles.is_empty() && !r.whom.everyone;
        let unnamed = plain && people.is_empty();
        let mut opener: Option<Opener> = None;
        for (i, a) in at.iter().enumerate() {
            let Some(room) = self.rooms.get(a).filter(|_| !at[..i].contains(a)) else { continue };
            let (stops, all) = self.chain(a, Some(r.lock));
            let mut phones = vec![];
            self.phones_of(&stops, unnamed, |_| {}, |s| {
                phones.push(s);
                true
            });
            touched.extend(all);
            anyone = anyone || !phones.is_empty();
            if unnamed && !anyone {
                self.phones_of(&stops, false, |_| {}, |_| {
                    anyone = true;
                    false
                });
            }
            let left = room.left_by(&self.rooms);
            let everyone_ok = !room.no_everyone && r.every_sigs.get(i).is_some_and(|s| verify(&r.auths[i].1, &digest, s));
            for s in phones {
                // Out at a newer address is out here too, never the other way round.
                if had.contains(&s.dev) || room.passed(&left, s.reg) || newer.iter().any(|(b, mods)| b.is_out(s.reg, mods)) {
                    continue;
                }
                let Some(lock) = s.lock else { continue };
                if !opener.as_ref().is_some_and(|o| o.is_for(&lock)) {
                    opener = Some(Opener::new(lock));
                }
                let Some(o) = opener.as_mut() else { continue };
                if plain && !s.reg.wants_all && !o.me(&s.reg.prefs).is_some_and(|me| people.contains(&me)) {
                    continue;
                }
                let Some(p) = o.open(&s.reg.prefs) else { continue };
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
                let note = Note { id: r.id, at: r.at, wrap: s.wrap.and_then(|(k, t)| k.get(&t)), why, body: vec![] };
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

    /// About what an address takes in memory.
    fn takes(&self, a: &K) -> usize {
        self.rooms.get(a).map_or(0, Room::weight)
    }

    fn weigh(&self) -> usize {
        self.rooms.values().map(Room::weight).sum::<usize>() + self.regs.values().map(Reg::weight).sum::<usize>()
    }

    /// Keep within the budget. What a flood brought goes first: addresses with nothing at them,
    /// then what came in the last day, or in the newer half of all there is where that reaches
    /// further back, wherever it was put.
    fn lighten(&mut self, now: u64) {
        if self.weighed + self.gained <= self.budget {
            return;
        }
        (self.weighed, self.gained) = (self.weigh(), 0);
        if self.weighed <= self.budget / 20 * 19 {
            return;
        }
        self.rooms.retain(|_, r| !r.is_bare());
        self.weighed = self.weigh();
        let most = self.budget / 10 * 9;
        // Each pass has at least half of what's left to choose from.
        for _ in 0..16 {
            if self.weighed <= most {
                return;
            }
            // Were it today's alone whenever that is enough, junk from before would shelter.
            self.drop_since(self.newer_half().min(now.saturating_sub(DAY)), most);
        }
    }

    /// Since when half of everything came.
    fn newer_half(&self) -> u64 {
        let mut all = 0;
        let mut hours: std::collections::BTreeMap<u64, usize> = Default::default();
        let mut add = |at: u64, weight: usize| {
            all += weight;
            *hours.entry(at / 3_600).or_default() += weight;
        };
        for r in self.rooms.values() {
            let share = r.share();
            r.phones.iter().filter_map(|d| self.regs.get(d)).for_each(|p| add(p.first, 40 + p.weight() + share));
            r.links.iter().for_each(|l| add(l.at, l.weight() + share));
            r.says.values().flat_map(HashMap::values).for_each(|s| add(s.at, 45));
        }
        let mut newer = 0;
        let half = hours.iter().rev().find(|(_, w)| {
            newer += **w;
            2 * newer >= all
        });
        half.map_or(0, |(h, _)| (h * 3_600).saturating_sub(1))
    }

    /// Drop some of what came after `since` until the state weighs `most`: phones, links or
    /// moderators' words, whichever weigh most, so a flood of one kind spares the others. Which
    /// of those goes by lot, the same odds for each: were they by weight, the lightest junk would
    /// outlast every real phone.
    fn drop_since(&mut self, since: u64, most: usize) {
        // One draw for each arrival, whenever it is looked at: drawing again each time would wear
        // away whoever came first.
        let draw = |at: u64, of: &[&[u8]]| u64::from_be_bytes(cut(&h("light", &[&[self.lot.as_slice(), &at.to_be_bytes()], of].concat())));
        let mut kinds: [Vec<(u64, usize, Unit)>; 3] = Default::default();
        for (a, r) in &self.rooms {
            let share = r.share();
            for (d, p) in r.phones.iter().filter_map(|d| Some((d, self.regs.get(d)?))).filter(|(_, p)| p.first > since) {
                let weight = 40 + p.weight() + share;
                kinds[0].push((draw(p.first, &[d]), weight, Unit::Phone(*d)));
            }
            for l in r.links.iter().filter(|l| l.at > since) {
                kinds[1].push((draw(l.at, &[a, &l.from]), l.weight() + share, Unit::Link(*a, l.from, l.keep.is_some())));
            }
            for (m, w) in &r.says {
                let n = w.values().filter(|s| s.at > since).count();
                if n == 0 {
                    continue;
                }
                // Every new address restates the whole ban list, so its length counts against
                // nobody until no honest one is that long.
                let first = if n > MANY_WORDS { 0 } else { u64::MAX / 2 };
                kinds[2].push((first + draw(0, &[a, m]) / 2, said(n) + share, Unit::Words(*a, *m)));
            }
        }
        let mut left: Vec<usize> = kinds.iter().map(|k| k.iter().map(|u| u.1).sum()).collect();
        kinds.iter_mut().for_each(|k| k.sort_unstable_by_key(|u| std::cmp::Reverse(u.0)));
        while self.weighed > most {
            let heaviest = (0..3).max_by_key(|i| left[*i]).unwrap_or(0);
            let Some((_, weight, unit)) = kinds[heaviest].pop() else { return };
            left[heaviest] -= weight;
            let (a, phone) = match &unit {
                Unit::Phone(d) => match self.regs.remove(d) {
                    Some(r) => (r.home, r.weight()),
                    None => continue,
                },
                Unit::Link(a, ..) | Unit::Words(a, _) => (*a, 0),
            };
            let Some(x) = self.rooms.get_mut(&a) else { continue };
            let was = x.weight() + phone;
            match unit {
                Unit::Phone(d) => x.take(&d),
                Unit::Link(_, from, keep) => x.links.retain(|l| l.from != from || l.keep.is_some() != keep),
                Unit::Words(_, m) => {
                    if let Some(w) = x.says.get_mut(&m) {
                        w.retain(|_, s| s.at <= since);
                        if w.is_empty() {
                            x.says.remove(&m);
                        }
                    }
                }
            }
            let left = if x.is_bare() { 0 } else { x.weight() };
            if left == 0 {
                self.rooms.remove(&a);
            }
            self.weighed = self.weighed.saturating_sub(was.saturating_sub(left));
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

    /// Whether anything is kept at an address.
    pub fn has(&self, a: &K) -> bool {
        self.rooms.contains_key(a)
    }

    /// How many phones came to an address themselves.
    pub fn phones(&self, a: &K) -> usize {
        self.rooms.get(a).map_or(0, |r| r.phones.len())
    }

    #[cfg(test)]
    pub(super) fn wants_all(&self, dev: &Id) -> bool {
        self.regs.get(dev).is_some_and(|r| r.wants_all)
    }

    /// Addresses, then phones.
    pub fn counts(&self) -> (usize, usize) {
        (self.rooms.len(), self.regs.len())
    }

    // ── What is written down ─────────────────────────────────────────────────

    /// Rebuild what isn't written down, after reading a state back.
    pub fn reindex(&mut self) {
        for room in self.rooms.values_mut() {
            let regs = &self.regs;
            room.wanting = room.phones.iter().filter(|d| regs.get(*d).is_some_and(|r| r.wants_all)).copied().collect();
        }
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
    pub(super) fn weighs(&self) -> usize {
        self.weigh()
    }

    #[cfg(test)]
    pub(super) fn words(&self, a: &K) -> usize {
        self.rooms.get(a).map_or(0, |r| r.says.values().map(HashMap::len).sum())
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

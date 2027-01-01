//! When each phone rings. Limits are per phone, so nobody can spend a whole Community's
//! allowance, and what waits is merged. Push addresses are here only while a push is on its way.

use std::collections::{HashMap, HashSet, VecDeque};

use super::keys::*;
use super::matcher::Hand;
use super::wire::{Endpoint, Note};
use crate::rules::MessageClass;

/// Waiting mentions per line that keep their words; the rest are counted.
const MENTIONS: usize = 4;
/// Channels per line waiting at once.
const CHANNELS: usize = 8;
/// Pushes waiting for one push service, from one address and from all.
const EACH_PER_HOST: usize = 10_000;
const QUEUE_PER_HOST: usize = 20_000;
/// Pushes a service has taken before it counts as one that works, and the most it is given
/// credit for.
const PROVEN: u32 = 200;
const MOST_PROVEN: u32 = 100_000;
/// Push services remembered, and how many of those may be ones that work.
const HOSTS: usize = 4_096;
const WORKING: usize = 1_024;
/// Bytes of pushes waiting. Past it, the address with the most waiting gives its own up.
const WAITING: usize = 256 << 20;
const HOST_REST: u64 = 600;
pub(super) const KNOWN: [&str; 3] = ["web.push.apple.com", "fcm.googleapis.com", "updates.push.services.mozilla.com"];

/// Where a push address leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The machine, one spelling for each and whatever the port: pushes are paced by it.
    pub host: String,
    /// Host and port as given: what works or stays silent is judged by it, as anyone can name
    /// a port nobody answers on.
    pub door: String,
    /// A service nearly every phone uses.
    pub known: bool,
}

/// Whether this is plainly one of [`KNOWN`]'s, told without parsing: most pushes are.
pub(super) fn plainly_known(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|rest| KNOWN.iter().find_map(|k| rest.strip_prefix(k)))
        .is_some_and(|path| path.starts_with('/'))
}

/// `None` for an address no push service hands out.
pub fn place(url: &str) -> Option<Place> {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b".-:[]".contains(&b);
    if !crate::vapid::origin(url)?.bytes().skip(8).all(plain) {
        return None;
    }
    let u = url::Url::parse(url).ok()?;
    let (given, port) = (u.host_str()?, u.port_or_known_default()?);
    let host = given.trim_end_matches('.');
    let known = port == 443 && (KNOWN.contains(&given) || given.ends_with(".notify.windows.com"));
    (!host.is_empty()).then(|| Place { host: host.into(), door: format!("{given}:{port}"), known })
}

/// Who a push waits beside on its way out, so a service that never answers takes up the room of
/// its own kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pool {
    /// One of the services nearly every phone uses.
    Known,
    /// Another that has been taking pushes.
    Proven,
    Untried,
}

struct Bucket {
    left: f64,
    at: u64,
}

impl Bucket {
    fn take(&mut self, burst: f64, every: f64, now: u64) -> bool {
        self.left = (self.left + now.saturating_sub(self.at) as f64 / every).min(burst);
        self.at = now;
        if self.left < 1.0 {
            return false;
        }
        self.left -= 1.0;
        true
    }
}

/// Mentions, @everyone and ordinary messages wait in lanes of their own.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Lane {
    Mention,
    Everyone,
    Normal,
}

impl Lane {
    fn of(h: &Hand) -> Lane {
        match h.class {
            MessageClass::Mention => Lane::Mention,
            MessageClass::Everyone => Lane::Everyone,
            MessageClass::Normal => Lane::Normal,
        }
    }

    /// A burst, then one every so many seconds.
    fn pace(self) -> (f64, f64) {
        match self {
            Lane::Mention => (20.0, 3.0),
            Lane::Everyone => (5.0, 60.0),
            Lane::Normal => (20.0, 15.0),
        }
    }
}

/// A push service nobody listed: it starts slow, and speeds up as it takes pushes.
struct Host {
    bucket: Bucket,
    rate: f64,
    doors: HashMap<String, Door>,
    queue: Queue,
}

/// How one of a host's ports has been doing.
#[derive(Default)]
struct Door {
    good: u32,
    bad: u32,
    until: u64,
}

/// Doors of a host worth remembering.
const DOORS: usize = 16;

/// What waits for one push service, everyone's address in turn.
#[derive(Default)]
struct Queue {
    waits: HashMap<K, VecDeque<(String, Ready)>>,
    order: VecDeque<K>,
    len: usize,
}

impl Queue {
    fn push(&mut self, door: String, r: Ready) {
        let home = r.hand.home;
        let mine = self.waits.get(&home).map_or(0, VecDeque::len);
        // Somebody with nothing waiting finds room beside those who filled it.
        let most = if mine == 0 { 2 * QUEUE_PER_HOST } else { QUEUE_PER_HOST };
        if mine >= EACH_PER_HOST || self.len >= most {
            return;
        }
        self.waits.entry(home).or_default().push_back((door, r));
        self.len += 1;
        if mine == 0 {
            self.order.push_back(home);
        }
    }

    /// Give up what waits at one door.
    fn shut(&mut self, door: &str) {
        for w in self.waits.values_mut() {
            w.retain(|(d, _)| d != door);
        }
        self.settle();
    }

    /// After some of what waited was taken out.
    fn settle(&mut self) {
        self.waits.retain(|_, w| !w.is_empty());
        self.order.retain(|k| self.waits.contains_key(k));
        self.len = self.waits.values().map(VecDeque::len).sum();
    }

    fn pop(&mut self) -> Option<(String, Ready)> {
        let home = self.order.pop_front()?;
        let waits = self.waits.get_mut(&home)?;
        let r = waits.pop_front()?;
        self.len -= 1;
        if waits.is_empty() {
            self.waits.remove(&home);
        } else {
            self.order.push_back(home);
        }
        Some(r)
    }
}

impl Host {
    fn pool(&self, door: &str) -> Pool {
        if self.doors.get(door).is_some_and(|d| d.good >= PROVEN) { Pool::Proven } else { Pool::Untried }
    }

    fn good(&self) -> u32 {
        self.doors.values().map(|d| d.good).max().unwrap_or(0)
    }

    fn proven(&self) -> bool {
        self.good() >= PROVEN
    }

    fn door(&mut self, name: &str) -> &mut Door {
        if self.doors.len() >= DOORS && !self.doors.contains_key(name) {
            let least = self.doors.iter().min_by_key(|(_, d)| d.good).map(|(n, _)| n.clone());
            least.map(|n| self.doors.remove(&n));
        }
        self.doors.entry(name.into()).or_default()
    }
}

struct Wait {
    hint: Tag,
    chan: Tag,
    hand: Hand,
    more: u32,
}

#[derive(Default)]
struct Waiting {
    waits: Vec<Wait>,
    turns: HashMap<Tag, u64>,
    turn: u64,
}

/// A push to encrypt and send now.
#[derive(Clone)]
pub struct Ready {
    pub hand: Hand,
    /// How many more messages this one stands for.
    pub more: u32,
    pub pool: Pool,
    /// Whose queue it stands in: its address's at a service everyone uses, its service's otherwise.
    pub beside: K,
}

impl Ready {
    pub fn end(&self) -> &Endpoint {
        &self.hand.end
    }

    pub fn note(&self) -> Note {
        Note { body: self.hand.body.to_vec(), ..self.hand.note.clone() }
    }

    /// Whether what this phone registered can be pushed to at all.
    pub fn usable(&self) -> bool {
        let end = self.end();
        crate::vapid::parse(&end.vapid).is_ok() && p256::PublicKey::from_sec1_bytes(&end.p256dh).is_ok()
    }

    /// The encrypted body for the push service.
    pub fn body(&self) -> crate::Result<Bytes> {
        let msg = super::member::message(&self.hand.end.origin, &self.hand.hint, self.more, &self.note())?;
        crate::webpush::encrypt_fast(&self.hand.end.p256dh, &self.hand.end.auth, &msg)
    }
}

/// Too much waits: what each of the biggest may keep, so the whole comes to `most` and nobody
/// below their level loses anything.
pub fn shares(mut sizes: Vec<(usize, K)>, most: usize) -> HashMap<K, usize> {
    let mut all: usize = sizes.iter().map(|s| s.0).sum();
    sizes.sort_unstable();
    let (mut room, mut n) = (most, sizes.len());
    let mut level = usize::MAX;
    for (size, _) in &sizes {
        if *size > room / n {
            level = room / n;
            break;
        }
        (room, n) = (room - size, n - 1);
    }
    let mut out = HashMap::new();
    for (size, k) in sizes.into_iter().rev() {
        if all <= most || size <= level {
            break;
        }
        all -= size - level;
        out.insert(k, level);
    }
    out
}

type Phone = (K, Lane);

pub struct Courier {
    /// What waits took when last counted, and what was added since.
    counted: usize,
    added: usize,
    most: usize,
    /// New each start, so nothing kept in memory names a push address.
    boot: K,
    buckets: HashMap<Phone, Bucket>,
    lines: HashMap<Phone, Waiting>,
    hosts: HashMap<String, Host>,
    busy: HashMap<Id, u64>,
    busy_sweep: usize,
    /// Phones whose push address can't be one, until [`dead`](Self::dead) takes them.
    dead: Vec<Id>,
}

impl Default for Courier {
    fn default() -> Self {
        Courier { counted: 0, added: 0, most: WAITING, boot: crate::random(), buckets: HashMap::new(), lines: HashMap::new(), hosts: HashMap::new(), busy: HashMap::new(), busy_sweep: 0, dead: vec![] }
    }
}

impl Courier {
    /// Another of the account's devices is in use: its phones ring for mentions alone until then.
    pub fn hold(&mut self, busy: Id, until: u64, now: u64) {
        if self.busy.len() > self.busy_sweep.max(100_000) {
            self.busy.retain(|_, t| *t > now);
            self.busy_sweep = 2 * self.busy.len();
        }
        if until > now {
            self.busy.insert(busy, until.min(now + 3600));
        } else {
            self.busy.remove(&busy);
        }
    }

    pub fn send(&mut self, hands: Vec<Hand>, now: u64) -> Vec<Ready> {
        // One push per phone per message, for the strongest reason any account on it has.
        let mut best: HashMap<K, Hand> = HashMap::new();
        let mut order = vec![];
        for o in hands {
            if !o.end.is_plausible() {
                self.dead.push(o.dev);
                continue;
            }
            if Lane::of(&o) != Lane::Mention && self.busy.get(&o.end.busy).is_some_and(|t| *t > now) {
                continue;
            }
            let phone = h("phone", &[&self.boot, o.end.url.as_bytes()]);
            match best.get(&phone) {
                Some(b) if Lane::of(b) <= Lane::of(&o) => {}
                Some(_) => drop(best.insert(phone, o)),
                None => {
                    order.push(phone);
                    best.insert(phone, o);
                }
            }
        }
        let mut sent = vec![];
        for phone in order {
            let Some(o) = best.remove(&phone) else { continue };
            let lane = Lane::of(&o);
            let (burst, every) = lane.pace();
            let clear = self.lines.get(&(phone, lane)).is_none_or(|l| l.waits.is_empty());
            let bucket = self.buckets.entry((phone, lane)).or_insert(Bucket { left: burst, at: now });
            if clear && bucket.take(burst, every, now) {
                sent.extend(self.pace_host(o, 0, now));
            } else {
                self.added += o.weight();
                self.lines.entry((phone, lane)).or_default().merge(lane, o);
            }
        }
        self.lighten();
        sent
    }

    /// Held-back pushes, as soon as their phone may ring again, one line after another.
    pub fn tick(&mut self, now: u64) -> Vec<Ready> {
        let mut sent = vec![];
        let phones: Vec<Phone> = self.lines.iter().filter(|l| !l.1.waits.is_empty()).map(|l| *l.0).collect();
        for k in phones {
            let (burst, every) = k.1.pace();
            while let (Some(l), Some(b)) = (self.lines.get_mut(&k), self.buckets.get_mut(&k)) {
                if l.waits.is_empty() || !b.take(burst, every, now) {
                    break;
                }
                let turn = |i: &usize| (l.turns.get(&l.waits[*i].hint).copied().unwrap_or(0), *i);
                let Some(i) = (0..l.waits.len()).min_by_key(turn) else { break };
                let w = l.waits.remove(i);
                l.turn += 1;
                l.turns.insert(w.hint, l.turn);
                sent.extend(self.pace_host(w.hand, w.more, now));
            }
        }
        let hosts: Vec<String> = self.hosts.iter().filter(|h| h.1.queue.len > 0).map(|h| h.0.clone()).collect();
        for name in hosts {
            let Some(host) = self.hosts.get_mut(&name) else { continue };
            while host.queue.len > 0 && host.bucket.take(host.rate.max(5.0), 1.0 / host.rate, now) {
                let Some((door, r)) = host.queue.pop() else { break };
                sent.push(Ready { pool: host.pool(&door), ..r });
            }
        }
        self.lines.retain(|_, l| !l.waits.is_empty());
        if self.buckets.len() > 100_000 {
            self.buckets.retain(|k, b| now.saturating_sub(b.at) < (k.1.pace().0 * k.1.pace().1) as u64);
        }
        sent
    }

    #[cfg(test)]
    pub(super) fn set_most(&mut self, bytes: usize) {
        self.most = bytes;
    }

    /// Pushes waiting for their phone or its push service: while there are none, no push address
    /// is left in memory.
    pub fn waiting(&self) -> usize {
        self.lines.values().map(|l| l.waits.len()).sum::<usize>() + self.hosts.values().map(|h| h.queue.len).sum::<usize>()
    }

    /// Whoever has the most waiting gives some up, until the rest fits.
    fn lighten(&mut self) {
        if self.counted + self.added <= self.most {
            return;
        }
        let mut by: HashMap<K, usize> = HashMap::new();
        let lines = self.lines.values().flat_map(|l| l.waits.iter().map(|w| &w.hand));
        let hosts = self.hosts.values().flat_map(|h| h.queue.waits.values().flatten().map(|(_, r)| &r.hand));
        for h in lines.chain(hosts) {
            *by.entry(h.home).or_default() += h.weight();
        }
        (self.counted, self.added) = (by.values().sum(), 0);
        let mut most = shares(by.into_iter().map(|(k, n)| (n, k)).collect(), self.most / 4 * 3);
        if most.is_empty() {
            return;
        }
        let enough = self.most / 4 * 3;
        let mut stays = |h: &Hand| {
            let Some(left) = most.get_mut(&h.home) else { return true };
            let weight = h.weight();
            // A share smaller than one push would otherwise leave nobody any.
            let stays = *left >= weight || self.counted <= enough;
            if stays {
                *left = left.saturating_sub(weight);
            } else {
                self.counted = self.counted.saturating_sub(weight);
            }
            stays
        };
        for l in self.lines.values_mut() {
            l.waits.retain(|w| stays(&w.hand));
        }
        for h in self.hosts.values_mut() {
            h.queue.waits.values_mut().for_each(|w| w.retain(|(_, r)| stays(&r.hand)));
            h.queue.settle();
        }
    }

    /// Room for another push service. The longest idle gives way, then whichever has the most
    /// waiting; one that works only for having done less than a thousand others that do.
    fn forget_host(&mut self) {
        let full = self.hosts.values().filter(|h| h.proven()).count() >= WORKING;
        let gone = if full {
            self.hosts.iter().filter(|h| h.1.proven()).min_by_key(|h| (h.1.good(), h.1.bucket.at))
        } else {
            self.hosts.iter().filter(|h| !h.1.proven()).min_by_key(|h| (h.1.queue.len > 0, std::cmp::Reverse(h.1.queue.len), h.1.bucket.at))
        };
        let gone = gone.map(|h| h.0.clone());
        gone.map(|h| self.hosts.remove(&h));
    }

    /// Phones to forget: nothing can be pushed to what they registered.
    pub fn dead(&mut self) -> Vec<Id> {
        std::mem::take(&mut self.dead)
    }

    /// Whether any push may go now, or waits.
    fn pace_host(&mut self, hand: Hand, more: u32, now: u64) -> Option<Ready> {
        if plainly_known(&hand.end.url) {
            return Some(Ready { beside: hand.home, hand, more, pool: Pool::Known });
        }
        let Some(Place { host: name, door, known }) = place(&hand.end.url) else {
            self.dead.push(hand.dev);
            return None;
        };
        if known {
            return Some(Ready { beside: hand.home, hand, more, pool: Pool::Known });
        }
        let r = Ready { hand, more, pool: Pool::Untried, beside: h("beside", &[&self.boot, door.as_bytes()]) };
        if self.hosts.len() >= HOSTS && !self.hosts.contains_key(&name) {
            self.forget_host();
        }
        let fresh = || Host { bucket: Bucket { left: 5.0, at: now }, rate: 2.0, doors: HashMap::new(), queue: Queue::default() };
        let host = self.hosts.entry(name).or_insert_with(fresh);
        if host.doors.get(&door).is_some_and(|d| d.until > now) {
            return None;
        }
        if host.queue.len == 0 && host.bucket.take(host.rate.max(5.0), 1.0 / host.rate, now) {
            return Some(Ready { pool: host.pool(&door), ..r });
        }
        self.added += r.hand.weight();
        host.queue.push(door, r);
        None
    }

    /// How a push service took a push: `false` only when it never answered, as an answer can be
    /// the doing of whoever made up the phone. One that stays silent is left alone for ten minutes.
    pub fn outcome(&mut self, url: &str, ok: bool, now: u64) {
        let Some(p) = place(url) else { return };
        let Some(host) = self.hosts.get_mut(&p.host) else { return };
        let d = host.door(&p.door);
        if ok {
            d.good = (d.good + 1).min(MOST_PROVEN);
            d.bad = 0;
            if d.good % 10 == 0 {
                host.rate = (host.rate * 2.0).min(200.0);
            }
        } else {
            d.bad += 1;
            d.good /= 2;
            if d.bad >= 5 {
                (d.until, d.bad) = (now + HOST_REST, 0);
                let good = d.good;
                host.queue.shut(&p.door);
                // Another door may be doing well.
                if host.doors.values().all(|o| o.good <= good) {
                    host.rate = 2.0;
                }
            }
        }
    }

    /// Phones that are gone take what waited for them along.
    pub fn forget(&mut self, devs: &HashSet<Id>) {
        for l in self.lines.values_mut() {
            l.waits.retain(|w| !devs.contains(&w.hand.dev));
        }
    }
}

impl Waiting {
    fn merge(&mut self, lane: Lane, o: Hand) {
        let (hint, chan) = (o.hint, o.chan);
        let mine = self.waits.iter().filter(|x| x.hint == hint).count();
        let fresh = Wait { hint, chan, hand: o.clone(), more: 0 };
        if lane == Lane::Mention {
            if mine < MENTIONS {
                self.waits.push(fresh);
            } else if let Some(x) = self.waits.iter_mut().rev().find(|x| x.hint == hint) {
                x.more += 1;
            }
            return;
        }
        let same = self.waits.iter().position(|x| x.hint == hint && x.chan == chan);
        let spot = same.or_else(|| (mine >= CHANNELS).then(|| self.waits.iter().position(|x| x.hint == hint)).flatten());
        match spot {
            Some(i) => {
                let x = &mut self.waits[i];
                (x.hand, x.chan) = (o, chan);
                x.more += 1;
            }
            None => self.waits.push(fresh),
        }
    }
}

//! When each phone rings. Limits are per phone, so nobody can spend a whole Community's
//! allowance, and what waits is merged. Push addresses are here only while a push is on its way.

use std::collections::{HashMap, HashSet, VecDeque};

use super::keys::*;
use super::matcher::Hand;
use super::wire::Endpoint;
use crate::rules::MessageClass;

/// Waiting mentions per line that keep their words; the rest are counted.
const MENTIONS: usize = 4;
/// Channels per line waiting at once.
const CHANNELS: usize = 8;
const QUEUE_PER_HOST: usize = 10_000;
/// Hosts nobody has heard of, before the longest idle are forgotten.
const HOSTS: usize = 4_096;
const HOST_REST: u64 = 600;
const KNOWN: [&str; 3] = ["https://web.push.apple.com", "https://fcm.googleapis.com", "https://updates.push.services.mozilla.com"];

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
    good: u32,
    bad: u32,
    until: u64,
    queue: VecDeque<Ready>,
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
}

impl Ready {
    pub fn end(&self) -> &Endpoint {
        &self.hand.end
    }

    /// The encrypted body for the push service.
    pub fn body(&self) -> crate::Result<Bytes> {
        let msg = super::member::message(&self.hand.end.origin, &self.hand.hint, self.more, &self.hand.note)?;
        crate::webpush::encrypt(&self.hand.end.p256dh, &self.hand.end.auth, &msg)
    }
}

type Phone = (K, Lane);

pub struct Courier {
    /// New each start, so nothing kept in memory names a push address.
    boot: K,
    buckets: HashMap<Phone, Bucket>,
    lines: HashMap<Phone, Waiting>,
    hosts: HashMap<String, Host>,
    busy: HashMap<Id, u64>,
}

impl Default for Courier {
    fn default() -> Self {
        Courier { boot: crate::random(), buckets: HashMap::new(), lines: HashMap::new(), hosts: HashMap::new(), busy: HashMap::new() }
    }
}

impl Courier {
    /// Another of the account's devices is in use: its phones ring for mentions alone until then.
    pub fn hold(&mut self, busy: Id, until: u64, now: u64) {
        if self.busy.len() > 100_000 {
            self.busy.retain(|_, t| *t > now);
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
                sent.extend(self.pace_host(Ready { hand: o, more: 0 }, now));
            } else {
                self.lines.entry((phone, lane)).or_default().merge(lane, o);
            }
        }
        sent
    }

    /// Held-back pushes, as soon as their phone may ring again, one line after another.
    pub fn tick(&mut self, now: u64) -> Vec<Ready> {
        let mut sent = vec![];
        let phones: Vec<Phone> = self.lines.iter().filter(|l| !l.1.waits.is_empty()).map(|l| *l.0).collect();
        for k in phones {
            let (burst, every) = k.1.pace();
            loop {
                let (Some(l), Some(b)) = (self.lines.get_mut(&k), self.buckets.get_mut(&k)) else { break };
                if l.waits.is_empty() || !b.take(burst, every, now) {
                    break;
                }
                let turn = |i: &usize| (l.turns.get(&l.waits[*i].hint).copied().unwrap_or(0), *i);
                let Some(i) = (0..l.waits.len()).min_by_key(turn) else { break };
                let w = l.waits.remove(i);
                l.turn += 1;
                l.turns.insert(w.hint, l.turn);
                sent.extend(self.pace_host(Ready { hand: w.hand, more: w.more }, now));
            }
        }
        let hosts: Vec<String> = self.hosts.iter().filter(|h| !h.1.queue.is_empty()).map(|h| h.0.clone()).collect();
        for name in hosts {
            let Some(host) = self.hosts.get_mut(&name) else { continue };
            while !host.queue.is_empty() && host.until <= now && host.bucket.take(host.rate.max(5.0), 1.0 / host.rate, now) {
                sent.extend(host.queue.pop_front());
            }
        }
        self.lines.retain(|_, l| !l.waits.is_empty());
        if self.buckets.len() > 100_000 {
            self.buckets.retain(|k, b| now.saturating_sub(b.at) < (k.1.pace().0 * k.1.pace().1) as u64);
        }
        sent
    }

    /// Pushes waiting for their phone or its push service: while there are none, no push address
    /// is left in memory.
    pub fn waiting(&self) -> usize {
        self.lines.values().map(|l| l.waits.len()).sum::<usize>() + self.hosts.values().map(|h| h.queue.len()).sum::<usize>()
    }

    /// Whether any push may go now, or waits.
    fn pace_host(&mut self, r: Ready, now: u64) -> Option<Ready> {
        let name = crate::vapid::origin(&r.hand.end.url)?.to_string();
        if KNOWN.contains(&name.as_str()) {
            return Some(r);
        }
        if self.hosts.len() >= HOSTS && !self.hosts.contains_key(&name) {
            self.hosts.retain(|_, h| !h.queue.is_empty() || h.until > now || now.saturating_sub(h.bucket.at) < HOST_REST);
            if self.hosts.len() >= HOSTS {
                return None;
            }
        }
        let fresh = || Host { bucket: Bucket { left: 5.0, at: now }, rate: 2.0, good: 0, bad: 0, until: 0, queue: VecDeque::new() };
        let host = self.hosts.entry(name).or_insert_with(fresh);
        if host.until > now {
            return None;
        }
        if host.queue.is_empty() && host.bucket.take(host.rate.max(5.0), 1.0 / host.rate, now) {
            return Some(r);
        }
        if host.queue.len() < QUEUE_PER_HOST {
            host.queue.push_back(r);
        }
        None
    }

    /// How a push service took a push. One that keeps failing is left alone for ten minutes.
    pub fn outcome(&mut self, url: &str, ok: bool, now: u64) {
        let Some(h) = crate::vapid::origin(url).and_then(|n| self.hosts.get_mut(n)) else { return };
        if ok {
            h.good += 1;
            h.bad = 0;
            if h.good % 10 == 0 {
                h.rate = (h.rate * 2.0).min(200.0);
            }
        } else {
            h.bad += 1;
            if h.bad >= 5 {
                (h.until, h.bad, h.rate) = (now + HOST_REST, 0, 2.0);
                h.queue.clear();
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

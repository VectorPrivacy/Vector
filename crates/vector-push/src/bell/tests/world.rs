//! A Community with two moderators, its phones and their pusher.

use std::collections::HashMap;

use p256::elliptic_curve::sec1::ToSec1Point;
use secp256k1::SecretKey;

use crate::bell::courier::{Courier, Ready};
use crate::bell::disk;
use crate::bell::keys::*;
use crate::bell::matcher::Matcher;
use crate::bell::member::{self, Heard, Kept, Saying};
use crate::bell::wire::*;
use crate::bell::Bell;
use crate::random;

pub const T: u64 = 1_800_000_000;
pub const APPLE: &str = "https://web.push.apple.com";

pub fn pk(k: &SecretKey) -> K {
    x_only(&public(k))
}

pub fn prefs() -> Prefs {
    Prefs {
        me: [0; 16],
        level: 1,
        mute: 0,
        everyone: true,
        role_pings: true,
        channels: vec![],
        hidden: vec![],
        roles: vec![],
        threads: vec![],
        blocked: vec![],
        hint: random(),
        end: Endpoint::default(),
    }
}

/// What a phone keeps for one line.
pub struct Lined {
    pub dev: Id,
    pub hint: Tag,
    pub body: K,
    pub seq: u64,
}

pub struct Phone {
    pub npub: SecretKey,
    pub bell: Bell,
    pub ua: p256::SecretKey,
    pub end: Endpoint,
    /// The pusher's clock minus ours.
    pub skew: i64,
    pub prefs: Prefs,
    pub lines: HashMap<Line, Lined>,
    card: Card,
}

impl Phone {
    pub fn new() -> Self {
        Self::at(&format!("{APPLE}/{}", crate::b64url(&random::<96>())))
    }

    pub fn at(url: &str) -> Self {
        thread_local!(static UA: p256::SecretKey = p256::SecretKey::from_slice(&random::<32>()).unwrap());
        let ua = UA.with(Clone::clone);
        let npub = random_secret();
        let bell = Bell::from_secret(random());
        let end = Endpoint {
            url: url.into(),
            vapid: String::new(),
            p256dh: ua.public_key().to_sec1_point(false).as_bytes().to_vec(),
            auth: random(),
            origin: "https://app.example".into(),
            busy: bell.busy(),
        };
        let card = card(&npub, &bell);
        Phone { npub, bell, ua, end, skew: 0, prefs: prefs(), lines: HashMap::new(), card }
    }

    pub fn id(&self) -> K {
        pk(&self.npub)
    }

    pub fn card(&self) -> Card {
        self.card.clone()
    }

    pub fn register(&mut self, s: &Scope, now: u64) -> Register {
        self.build(s, now, false)
    }

    pub fn leave(&mut self, s: &Scope, now: u64) -> Register {
        self.build(s, now, true)
    }

    fn build(&mut self, s: &Scope, now: u64, gone: bool) -> Register {
        let l = self.lines.entry(s.line).or_insert_with(|| Lined { dev: random(), hint: random(), body: s.body, seq: 0 });
        let now = now.saturating_add_signed(self.skew);
        l.seq = if l.seq / 1000 > now + FRESH_SECS { now * 1000 } else { (l.seq + 1).max(now * 1000) };
        if !gone {
            l.body = s.body;
        }
        let (dev, hint, seq) = (l.dev, l.hint, l.seq);
        let me = s.line.person(&pk(&self.npub));
        let mut p = Prefs { me, hint, end: self.end.clone(), ..self.prefs.clone() };
        p.blocked.push(me);
        member::register(&self.bell, &self.card, s, &p, dev, seq, gone)
    }

    pub fn read(&self, line: &Line, r: &Ready) -> Option<Heard> {
        let l = self.lines.get(line).filter(|l| l.hint == r.hand.hint)?;
        member::read(&self.bell, &Kept { line: *line, body: l.body }, r.more, &r.note())
    }
}

pub fn card(npub: &SecretKey, bell: &Bell) -> Card {
    let mut c = Card { npub: pk(npub), bell: bell.public().serialize().to_vec(), at: T, sig: vec![] };
    c.sig = sign(npub, &c.id());
    c
}

/// `b` outranks `a`, who may turn rogue and does the moving until then.
pub struct World {
    pub line: Line,
    pub read: K,
    pub a: SecretKey,
    pub b: SecretKey,
    pub every: SecretKey,
    pub auth: Auth,
    pub s: Scope,
    pub ring: SecretKey,
    pub p: Vec<Phone>,
    pub m: Matcher,
    pub c: Courier,
    pub now: u64,
}

impl World {
    pub fn new(n: usize) -> Self {
        Self::with(n, |_, _| {})
    }

    pub fn with(n: usize, f: impl Fn(usize, &mut Prefs)) -> Self {
        let line = Line(random());
        let read = random();
        let someone = || Bell::from_secret(random()).moderator(&line);
        let (a, b, every) = (someone(), someone(), random_secret());
        let auth = Auth { mods: vec![pk(&b), pk(&a)], mover: pk(&a), everyone: pk(&every) };
        let s = Scope::new(&line, &read, None, &auth);
        let ring = Scope::ring_secret(&read, None);
        let mut w = World { line, read, a, b, every, auth, s, ring, p: vec![], m: Matcher::default(), c: Courier::default(), now: T };
        for i in 0..n {
            let mut p = Phone::new();
            f(i, &mut p.prefs);
            w.join(p);
        }
        w
    }

    /// A phone registers at the current address, and is one of ours from now on.
    pub fn join(&mut self, mut p: Phone) {
        let r = p.register(&self.s, self.now);
        self.m.register(r, self.now).unwrap();
        self.p.push(p);
    }

    /// A phone registers and is never seen again.
    pub fn stranger(&mut self, url: &str, now: u64) {
        let r = Phone::at(url).register(&self.s, now);
        self.m.register(r, now).unwrap();
    }

    pub fn chan(&self) -> Tag {
        self.line.channel("general")
    }

    pub fn at(&self, i: usize) -> Id {
        self.line.person(&self.p[i].id())
    }

    pub fn owner(&self, i: usize) -> Tag {
        slot(&x_only(&self.line.owner(&self.p[i].bell.public())))
    }

    pub fn dev(&self, i: usize) -> Id {
        self.p[i].lines[&self.line].dev
    }

    pub fn here(&self, s: &Scope, i: usize) -> bool {
        self.m.here(&s.addr).contains(&self.dev(i))
    }

    pub fn size(&self, s: &Scope) -> usize {
        self.m.here(&s.addr).len()
    }

    pub fn say_from(&self, i: usize, s: &Scope, read: &K, older: &[Auth], whom: Whom, text: &str) -> Ring {
        let saying = Saying { chan: self.chan(), thread: None, whom, ring: random(), id: random(), at: self.now, kind: SAID_TEXT, text };
        let p = &self.p[i];
        member::ring(&p.bell, &p.card, s, older, &Scope::ring_secret(read, None), &[self.every], saying)
    }

    pub fn say_at(&self, i: usize, s: &Scope, read: &K, whom: Whom, text: &str) -> Ring {
        self.say_from(i, s, read, &[], whom, text)
    }

    pub fn say(&self, i: usize, whom: Whom, text: &str) -> Ring {
        self.say_at(i, &self.s, &self.read, whom, text)
    }

    pub fn go(&mut self, r: &Ring) -> Vec<Ready> {
        let hands = self.m.ring(r, self.now).unwrap_or_default();
        self.c.send(hands, self.now)
    }

    pub fn reg(&mut self, i: usize, s: &Scope, now: u64) -> Result<(), Refusal> {
        let r = self.p[i].register(s, now);
        self.m.register(r, now)
    }

    /// What a phone shows of these pushes. `None` is silence, or the generic line.
    pub fn got(&self, i: usize, sent: &[Ready]) -> Option<String> {
        let p = &self.p[i];
        sent.iter().find(|r| r.end().url == p.end.url).and_then(|r| p.read(&self.line, r)).map(|h| h.text)
    }

    pub fn rang(&self, i: usize, sent: &[Ready]) -> bool {
        sent.iter().any(|r| r.end().url == self.p[i].end.url)
    }

    /// How many phones an @everyone from the first phone reaches at an address.
    pub fn heard(&mut self, s: &Scope, read: &K) -> usize {
        let r = self.say_at(0, s, read, all(), "x");
        self.m.ring(&r, self.now).map_or(0, |o| o.len())
    }

    /// The address after a key change by this moderator.
    pub fn next(&self, by: &SecretKey) -> (Scope, K) {
        let r = random();
        (Scope::new(&self.line, &r, None, &Auth { mover: pk(by), ..self.auth.clone() }), r)
    }

    /// The same secret, with different people in charge.
    pub fn led(&self, read: &K, mods: Vec<K>, mover: &SecretKey, everyone: K) -> Scope {
        Scope::new(&self.line, read, None, &Auth { mods, mover: pk(mover), everyone })
    }

    /// The same secret after `a` loses the Role.
    pub fn demoted(&self) -> Scope {
        self.led(&self.read, vec![pk(&self.b)], &self.b, self.auth.everyone)
    }

    pub fn moves(&self, from: &Scope, to: &Scope, by: &SecretKey, cut: bool, stay: impl Fn(&K) -> bool) -> Vec<Move> {
        let mut who = member::members(&fetch(&self.m, from, by, self.now), from);
        who.retain(|m| stay(&m.npub));
        member::moves(&who, from, to, by, cut, self.now)
    }

    pub fn step(&mut self, from: &Scope, to: &Scope, by: &SecretKey, cut: bool) {
        let v = self.moves(from, to, by, cut, |_| true);
        self.run(v);
    }

    pub fn run(&mut self, v: Vec<Move>) {
        for m in v {
            self.m.move_to(m, self.now).unwrap();
        }
    }

    pub fn tell(&mut self, s: &Scope, by: &SecretKey, who: Vec<Tag>, bar: Option<bool>) -> Result<(), Refusal> {
        self.m.out(member::out(s, by, who, bar, self.now), self.now)
    }

    pub fn relist(&mut self, from: &Scope, to: &Scope, by: &SecretKey, cut: bool, out: Vec<Tag>) -> Result<(), Refusal> {
        self.m.move_to(member::relist(from, to, by, cut, out, self.now), self.now)
    }

    /// The pusher stops and starts again from its disk.
    pub fn restart(&mut self) {
        self.m = restarted(&self.m);
    }
}

pub fn restarted(m: &Matcher) -> Matcher {
    let rest = random();
    let mut disk = vec![];
    disk::write(&rest, m, &mut disk).unwrap();
    let mut back: Matcher = disk::read(&rest, &disk[..]).unwrap().unwrap();
    back.reindex();
    back
}

pub fn fetch(m: &Matcher, s: &Scope, me: &SecretKey, now: u64) -> List {
    m.list(&member::ask(s, me, false, now), now).unwrap_or_default()
}

pub fn to(ids: &[Id]) -> Whom {
    Whom { people: ids.to_vec(), ..Default::default() }
}

pub fn all() -> Whom {
    Whom { everyone: true, ..Default::default() }
}

pub fn resign(r: &mut Ring, ring: &SecretKey, every: Option<&SecretKey>) {
    let m = r.digest();
    r.sig = sign(ring, &m);
    r.every_sigs = every.map(|e| r.auths.iter().map(|_| sign(e, &m)).collect()).unwrap_or_default();
}

pub fn forge(g: &mut Register, reg: &SecretKey, own: &SecretKey) {
    let m = g.digest();
    g.reg_sig = sign(reg, &m);
    g.own_sig = sign(own, &m);
}

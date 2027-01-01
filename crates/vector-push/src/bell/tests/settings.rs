//! Every notification setting against every kind of message, judged by the app's rules written out
//! again: neither side is the other's code.

use std::collections::HashMap;

use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};

use super::world::*;
use crate::bell::keys::*;
use crate::bell::matcher::{rings, Matcher};
use crate::bell::member::{self, Saying};
use crate::bell::wire::*;
use crate::random;
use crate::rules::{passes, resolve_from, MessageClass, NotifyLevel, ScopePrefs, MUTE_FOREVER};

#[derive(Clone, Copy, PartialEq, Debug)]
enum From {
    Anyone,
    Blocked,
    Me,
}

/// A message to one reader. `allowed`: its author may use @everyone.
#[derive(Clone, Copy, Debug)]
struct Msg {
    everyone: bool,
    allowed: bool,
    me: bool,
    role: bool,
    role_open: bool,
    thread: bool,
}

fn level(v: u8) -> NotifyLevel {
    NotifyLevel::from_u8(v).unwrap()
}

fn scope(l: Option<u8>, mute_until: i64) -> ScopePrefs {
    ScopePrefs { level: l.map(level), mute_until, ..Default::default() }
}

/// 4,718,592 of them, on every core.
#[test]
fn a_closed_phone_rings_exactly_when_the_open_app_would() {
    let levels = [None, Some(0u8), Some(1), Some(2)];
    std::thread::scope(|t| {
        for group in [true, false] {
            for community in levels {
                t.spawn(move || every_combination(group, community));
            }
        }
    });
}

fn every_combination(group: bool, community: Option<u8>) {
    let levels = [None, Some(0u8), Some(1), Some(2)];
    let now = T as i64 * 1000;
    let mutes = [0i64, now + 60_000, now - 60_000, MUTE_FOREVER];
    let (chan, thread, role, author): (Tag, Tag, Tag, Id) = ([1; 8], [2; 8], [3; 8], [9; 16]);
    let msgs: Vec<Msg> = (0..64u8)
        .map(|b| {
            let f = |i: u8| b >> i & 1 == 1;
            Msg { everyone: f(0), allowed: f(1), me: f(2), role: f(3), role_open: f(4), thread: f(5) }
        })
        .collect();
    let rung: Vec<Ring> = msgs
        .iter()
        .map(|m| Ring {
            reg: [0; 32],
            ring: [0; 32],
            auths: vec![],
            id: [0; 16],
            at: T,
            lock: [0; 32],
            chan,
            thread: m.thread.then_some(thread),
            whom: Whom { people: vec![], roles: if m.role { vec![role] } else { vec![] }, everyone: m.everyone },
            author: ([0; 8], [0; 16]),
            body: vec![],
            sig: vec![],
            every_sigs: vec![],
        })
        .collect();
    // A group's own default is every message; a server's is mentions.
    let fallback = if group { NotifyLevel::All } else { NotifyLevel::Mentions };
    for cm in mutes {
        for own in levels {
            for om in mutes {
                let truth = resolve_from(scope(own, om), scope(community, cm), fallback, now).ring;
                for quiet in [false, true] {
                    for app_quiet in [false, true] {
                        for from in [From::Anyone, From::Blocked, From::Me] {
                            for hidden in [false, true] {
                                for follow in [None, Some(true), Some(false)] {
                                    for role_pings in [true, false] {
                                        let mut p = Prefs {
                                            level: community.unwrap_or(fallback.as_u8()),
                                            mute: cm,
                                            everyone: !quiet && !app_quiet,
                                            role_pings,
                                            channels: vec![Rule { tag: chan, level: own, mute: om }],
                                            hidden: if hidden { vec![chan] } else { vec![] },
                                            threads: follow.map(|f| (thread, f)).into_iter().collect(),
                                            // The phone lists the people it blocked or whose DMs it muted, and itself.
                                            blocked: if from == From::Anyone { vec![] } else { vec![author] },
                                            ..prefs()
                                        };
                                        for (m, r) in msgs.iter().zip(&rung) {
                                            p.roles = vec![(role, m.role_open)];
                                            let want = 'app: {
                                                if from != From::Anyone || hidden || (m.thread && follow == Some(false)) {
                                                    break 'app false;
                                                }
                                                let called = m.role && role_pings && (m.role_open || m.allowed);
                                                let class = if m.everyone && m.allowed && !quiet && !app_quiet {
                                                    MessageClass::Everyone
                                                } else if m.me || called || (m.thread && follow == Some(true)) {
                                                    MessageClass::Mention
                                                } else {
                                                    MessageClass::Normal
                                                };
                                                passes(truth, class)
                                            };
                                            let got = rings(&p, r, m.me, m.allowed, |b| *b == author, now).is_some();
                                            // The pusher never opens these, so they must never ring.
                                            if r.thread.is_none() && r.whom.roles.is_empty() && !r.whom.everyone && !m.me && !p.wants_all() {
                                                assert!(!got, "passed by unopened: Community {community:?}, Channel {own:?}, {m:?}");
                                            }
                                            assert_eq!(
                                                got, want,
                                                "group {group}, Community {community:?}/{cm}, Channel {own:?}/{om}, @everyone off {quiet}/{app_quiet}, from {from:?}, hidden {hidden}, thread {follow:?}, Roles {role_pings}, {m:?}"
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn random_settings_under_load() {
    load(300, 300);
}

/// 7.5 million decisions: `cargo test --release -- --ignored`.
#[test]
#[ignore]
fn random_settings_under_heavy_load() {
    load(5000, 1500);
}

/// Random settings with real keys, changing underneath, through bans, demotions, restarts and repeats.
fn load(n: usize, messages: usize) {
    let mut g = StdRng::seed_from_u64(26);
    let mut w = World::new(0);
    let line = w.line;
    let names: Vec<Tag> = (0..6).map(|i| line.channel(&i.to_string())).collect();
    let roles: Vec<Tag> = (0..4).map(|_| random()).collect();
    let mut ps: Vec<Phone> = (0..n).map(|i| Phone::at(&format!("{APPLE}/{i}"))).collect();
    let speakers: Vec<Id> = ps[..10].iter().map(|p| line.person(&p.id())).collect();
    let roll = |g: &mut StdRng| {
        let level = |g: &mut StdRng| [None, Some(0u8), Some(1), Some(2)][g.gen_range(0..4)];
        let mute = |g: &mut StdRng| [0i64, 0, -1, (T as i64 + g.gen_range(-20..40)) * 1000][g.gen_range(0..4)];
        let mut p = Prefs { level: [1, 1, 1, 0, 2][g.gen_range(0..5)], mute: mute(g), everyone: g.gen_bool(0.7), role_pings: g.gen_bool(0.8), ..prefs() };
        for c in &names {
            if g.gen_bool(0.4) {
                p.channels.push(Rule { tag: *c, level: level(g), mute: mute(g) });
            }
            if g.gen_bool(0.05) {
                p.hidden.push(*c);
            }
        }
        p.roles = roles.iter().filter(|_| g.gen_bool(0.3)).copied().collect::<Vec<_>>().into_iter().map(|r| (r, g.gen_bool(0.5))).collect();
        p.blocked = speakers.iter().filter(|_| g.gen_bool(0.1)).copied().collect();
        p
    };
    for p in &mut ps {
        p.prefs = roll(&mut g);
        let r = p.register(&w.s, T);
        w.m.register(r, T).unwrap();
    }
    let by_hint: HashMap<Tag, usize> = ps.iter().enumerate().map(|(i, p)| (p.lines[&line].hint, i)).collect();
    let mut older: Option<Auth> = None;
    for k in 0..messages {
        let now = T + k as u64 / 25;
        w.now = now;
        for _ in 0..4 {
            let i = g.gen_range(0..n);
            ps[i].prefs = roll(&mut g);
            let s = match &older {
                Some(a) if g.gen_bool(0.5) => Scope::new(&line, &w.read, None, a),
                _ => w.s.clone(),
            };
            let r = ps[i].register(&s, now);
            w.m.register(r, now).unwrap();
        }
        let (b, s) = (w.b, w.s.clone());
        if k % 200 == 100 {
            let (next, read) = w.next(&b);
            w.step(&s, &next, &b, true);
            (w.auth, w.ring) = (next.auth.clone(), Scope::ring_secret(&read, None));
            (w.s, w.read, older) = (next, read, None);
            w.restart();
        }
        // Someone is made or unmade a moderator; half the phones that change settings meanwhile
        // still use the address from before.
        if k % 200 == 190 {
            let s = w.s.clone();
            older = Some(w.auth.clone());
            w.auth = Auth { mods: vec![pk(&b), random()], mover: pk(&b), everyone: w.auth.everyone };
            let d = Scope::new(&line, &w.read, None, &w.auth);
            w.relist(&s, &d, &b, false, vec![]).unwrap();
            w.s = d;
        }
        let (a, ci) = (g.gen_range(0..10), g.gen_range(0..names.len()));
        let (everyone, allowed) = (g.gen_bool(0.1), g.gen_bool(0.5));
        let mut named: Vec<usize> = (0..if g.gen_bool(0.5) { g.gen_range(0..6) } else { 0 }).map(|_| g.gen_range(0..n)).collect();
        named.shuffle(&mut g);
        let role = g.gen_bool(0.2).then(|| g.gen_range(0..4));
        let whom = Whom {
            people: named.iter().map(|i| line.person(&ps[*i].id())).collect(),
            roles: role.map(|r: usize| roles[r]).into_iter().collect(),
            everyone,
        };
        let say = Saying { chan: names[ci], thread: None, whom, ring: random(), id: random(), at: now, kind: SAID_TEXT, text: "load" };
        let old: Vec<Auth> = older.iter().cloned().collect();
        let mut r = member::ring(&ps[a].bell, &ps[a].card(), &w.s, &old, &w.ring, &[], say);
        // The key opens Roles only some may mention, so it signs for those too.
        resign(&mut r, &w.ring, allowed.then_some(&w.every));
        let out = w.m.ring(&r, now).unwrap();
        // The board's short cuts say what looking at every phone would, and what they lean on
        // is what reading the state back would rebuild.
        let at = Matcher::addresses(&r);
        let every: Vec<Id> = at.iter().flat_map(|a| w.m.here(a)).collect();
        let wants = every.iter().any(|d| w.m.wants_all(d));
        assert_eq!(w.m.board(&at), (!every.is_empty(), wants));
        if k % 50 == 0 {
            assert!(super::world::restarted(&w.m) == w.m);
        }
        if k % 7 == 0 {
            assert_eq!(w.m.ring(&r, now).err(), Some(Refusal::Repeat));
        }
        let mut got = vec![false; n];
        for o in &out {
            assert!(!std::mem::replace(&mut got[by_hint[&o.hint]], true), "rung twice");
        }
        for (i, p) in ps.iter().enumerate() {
            let q = &p.prefs;
            let own = q.channels.iter().find(|c| c.tag == names[ci]).map_or(ScopePrefs::default(), |c| scope(c.level, c.mute));
            let called = role.is_some_and(|r| q.role_pings && q.roles.iter().any(|x| x.0 == roles[r] && (x.1 || allowed)));
            let class = if everyone && allowed && q.everyone {
                MessageClass::Everyone
            } else if named.contains(&i) || called {
                MessageClass::Mention
            } else {
                MessageClass::Normal
            };
            let ring = resolve_from(own, scope(None, q.mute), level(q.level), now as i64 * 1000).ring;
            let want = i != a && !q.hidden.contains(&names[ci]) && !q.blocked.contains(&speakers[a]) && passes(ring, class);
            assert_eq!(got[i], want, "message {k}, phone {i}, {q:?}");
        }
        if let Some(o) = out.first() {
            let p = &ps[by_hint[&o.hint]];
            let kept = member::Kept { line, body: p.lines[&line].body };
            assert_eq!(member::read(&p.bell, &kept, 0, &Note { body: o.body.to_vec(), ..o.note.clone() }).expect("reads it").npub, ps[a].id());
        }
    }
}

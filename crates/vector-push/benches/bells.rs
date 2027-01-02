//! What one message costs the pusher, for a Community of `PHONES`. From `crates/`:
//!
//!     cargo bench -p vector-push --features bench --bench bells [-- <phones>]

use std::hint::black_box;
use std::time::Instant;

use vector_push::bell::courier::Courier;
use vector_push::bell::keys::*;
use vector_push::bell::matcher::Matcher;
use vector_push::bell::member::{self, Saying};
use vector_push::bell::wire::*;
use vector_push::{vapid, webpush};

const T: u64 = 1_800_000_000;

struct Community {
    scope: Scope,
    read: K,
    everyone: secp256k1::SecretKey,
    role: Tag,
    ua: p256::SecretKey,
}

fn pk(k: &secp256k1::SecretKey) -> K {
    x_only(&public(k))
}

impl Community {
    fn new() -> Self {
        let (read, moderator, everyone) = (random_secret().secret_bytes(), random_secret(), random_secret());
        let auth = Auth { mods: vec![pk(&moderator)], mover: pk(&moderator), everyone: pk(&everyone) };
        let scope = Scope::new(&Line(random_secret().secret_bytes()), &read, None, &auth);
        let role = scope.line.role("role");
        let ua = p256::SecretKey::from_slice(&[7; 32]).unwrap();
        Community { scope, read, everyone, role, ua }
    }

    fn account(i: u32) -> (Bell, Card) {
        let seed = |what: &str| h(what, &[&i.to_be_bytes()]);
        let (npub, bell) = (to_secret(seed("npub")), Bell::from_secret(seed("bell")));
        let mut card = Card { npub: pk(&npub), bell: bell.public().serialize().to_vec(), at: T, sig: vec![] };
        card.sig = sign(&npub, &card.id());
        (bell, card)
    }

    /// A phone as the app registers it: a long push address, some rules, roles and blocks.
    fn register(&self, i: u32, level: u8) -> Register {
        use p256::elliptic_curve::sec1::ToSec1Point;
        let (bell, card) = Self::account(i);
        let line = &self.scope.line;
        let me = line.person(&card.npub);
        let mut roles = vec![(line.role("member"), true), (line.role("events"), true)];
        if i % 10 == 0 {
            roles.push((self.role, true));
        }
        let prefs = Prefs {
            me,
            level,
            mute: 0,
            everyone: true,
            role_pings: true,
            channels: (0..4).map(|c| Rule { tag: line.channel(&format!("c{c}")), level: Some(1), mute: 0 }).collect(),
            hidden: vec![line.channel("hidden")],
            roles,
            threads: vec![],
            blocked: (0..3u8).map(|b| [b; 16]).chain([me]).collect(),
            hint: cut(&h("hint", &[&me])),
            end: Endpoint {
                url: format!("https://fcm.googleapis.com/fcm/send/{i:08}{}", "a".repeat(150)),
                vapid: vector_push::b64url(&h("vapid", &[&i.to_be_bytes()])),
                p256dh: self.ua.public_key().to_sec1_point(false).as_bytes().to_vec(),
                auth: [9; 16],
                origin: "https://app.vectorapp.io".into(),
                busy: cut(&h("busy", &[&i.to_be_bytes()])),
            },
        };
        member::register(&bell, &card, &self.scope, &prefs, cut(&h("dev", &[&self.read, &me])), T * 1000, false)
    }

    fn ring(&self, whom: Whom, now: u64) -> Ring {
        let (bell, card) = Self::account(u32::MAX);
        let say = Saying {
            chan: self.scope.line.channel("general"),
            thread: None,
            whom,
            ring: cut(&random_secret().secret_bytes()),
            id: cut(&random_secret().secret_bytes()),
            at: now,
            kind: SAID_TEXT,
            text: "has anyone tried the new build yet? it feels a lot quicker over here",
        };
        member::ring(&bell, &card, &self.scope, &[], &Scope::ring_secret(&self.read, None), &[self.everyone.clone()], say)
    }

    /// The first `all` of `phones` want every message; the rest mentions.
    fn matcher(&self, phones: u32, all: u32) -> Matcher {
        let mut m = Matcher::default();
        for i in 0..phones {
            m.register(self.register(i, if i < all { 0 } else { 1 }), T).unwrap();
        }
        m
    }
}

fn time<R>(name: &str, each: usize, runs: usize, mut f: impl FnMut() -> R) {
    let mut took = vec![];
    for _ in 0..runs {
        let t = Instant::now();
        black_box(f());
        took.push(t.elapsed().as_secs_f64());
    }
    took.sort_by(f64::total_cmp);
    let us = took[runs / 2] * 1e6;
    if each > 1 {
        println!("{name:<44} {:>10.1} µs   {:>8.3} µs each", us, us / each as f64);
    } else {
        println!("{name:<44} {:>10.1} µs", us);
    }
}

fn main() {
    let phones: u32 = std::env::args().skip(1).find_map(|a| a.parse().ok()).unwrap_or(5_000);
    let c = Community::new();
    println!("{phones} phones at one address");

    let n = phones as usize;
    time("register", 1, 50, || {
        let mut m = Matcher::default();
        m.register(c.register(1, 1), T).unwrap();
    });
    let mut quiet = c.matcher(phones, 0);
    let mut some = c.matcher(phones, phones / 10);
    let mention = Whom { people: vec![c.scope.line.person(&Community::account(3).1.npub)], ..Default::default() };
    let role = Whom { roles: vec![c.role], ..Default::default() };
    let everyone = Whom { everyone: true, ..Default::default() };

    let mut now = T;
    let mut ring = |name: &str, m: &mut Matcher, whom: &Whom| {
        let rings: Vec<Ring> = (0..7).map(|_| { now += 1; c.ring(whom.clone(), now) }).collect();
        let mut rings = rings.iter();
        let mut rang = 0;
        time(&format!("ring: {name}"), n, 7, || rang = m.ring(rings.next().unwrap(), T).unwrap().len());
        println!("{:<44} {rang:>10} phones", "");
    };
    ring("ordinary message, nobody wants all", &mut quiet, &Whom::default());
    ring("ordinary message, 1 in 10 wants all", &mut some, &Whom::default());
    ring("one mention", &mut quiet, &mention);
    ring("a role, 1 in 10", &mut quiet, &role);
    ring("@everyone", &mut quiet, &everyone);

    let pusher = nostr::prelude::Keys::generate();
    let one = c.ring(everyone.clone(), T);
    let (event, _) = request(&pusher.public_key(), &[Op::Ring(one)]).unwrap();
    time("request: check the event's signature", 1, 200, || event.verify().unwrap());
    time("request: decrypt and decode", 1, 200, || vector_push::Incoming::open(&pusher, &event).unwrap());

    let hands = quiet.ring(&c.ring(everyone.clone(), T), T).unwrap();
    let mut clock = T;
    time("courier: queue a ring", hands.len(), 7, || {
        clock += 3_600;
        Courier::default().send(hands.clone(), clock).len()
    });
    let ready = Courier::default().send(hands, T);
    let sample: Vec<_> = ready.iter().take(200).collect();
    let headers = vapid::Headers::new(100_000);
    let signed = |r: &vector_push::bell::courier::Ready| headers.authorization(&r.end().vapid, &r.end().url, "https://vectorapp.io", T).unwrap().len();
    sample.iter().for_each(|r| drop(signed(r)));
    time("push: send the header again", sample.len(), 5, || sample.iter().map(|r| signed(r)).sum::<usize>());
    time("push: encrypt the body", sample.len(), 5, || sample.iter().map(|r| r.body().unwrap().len()).sum::<usize>());
    time("push: check the address is usable", sample.len(), 5, || sample.iter().filter(|r| r.usable()).count());
    time("push: sign for the push service", sample.len(), 5, || {
        sample.iter().map(|r| vapid::authorization(&r.end().vapid, &r.end().url, "https://vectorapp.io", T).unwrap().len()).sum::<usize>()
    });
    black_box(webpush::BODY_LEN);
}

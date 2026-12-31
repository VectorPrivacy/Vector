use std::collections::HashSet;

use super::world::*;
use crate::bell::keys::*;
use crate::bell::member::{self, Saying};
use crate::bell::wire::*;
use crate::random;

#[test]
fn junk_in_one_community_barely_delays_another() {
    let mut w = World::new(3);
    let b = w.at(1);
    let line2 = Line(random());
    let read2 = random();
    let s2 = Scope::new(&line2, &read2, None, &Auth::default());
    w.reg(1, &s2, T).unwrap();
    let me2 = line2.person(&w.p[1].id());
    for round in 0..5u64 {
        w.now = T + round * 1000;
        for _ in 0..300 {
            let r = w.say(2, to(&[b]), "");
            w.go(&r);
        }
        let say = Saying { chan: line2.channel("x"), thread: None, whom: to(&[me2]), ring: random(), id: random(), at: w.now, kind: SAID_TEXT, text: "real" };
        let r = member::ring(&w.p[0].bell, &w.p[0].card(), &s2, &[], &Scope::ring_secret(&read2, None), &[], say);
        let hands = w.m.ring(&r, w.now).unwrap();
        let mut sent = w.c.send(hands, w.now);
        let real = w.p[1].lines[&line2].hint;
        let waited = (0..600).find(|t| {
            let here = sent.iter().any(|r| r.hand.hint == real);
            sent = w.c.tick(w.now + t + 1);
            here
        });
        assert!(waited.unwrap() <= 6, "{waited:?}");
    }
}

#[test]
fn junk_mentions_are_merged_and_never_replace_a_real_one() {
    let mut w = World::new(3);
    let b = w.at(1);
    for _ in 0..20 {
        w.go(&w.say(2, to(&[b]), "s"));
    }
    w.go(&w.say(0, to(&[b]), "real"));
    w.go(&w.say(2, to(&[b]), "spam"));
    let o = w.c.tick(T + 3);
    assert_eq!(w.got(1, &o).as_deref(), Some("real"));

    let mut w = World::new(3);
    let b = w.at(1);
    let mut hits = 0;
    let mut stood_for = 0;
    for _ in 0..500 {
        hits += w.go(&w.say(2, to(&[b]), "spam")).len();
    }
    for t in 1..=60 {
        for r in w.c.tick(T + t) {
            hits += 1;
            stood_for += r.more as usize;
        }
    }
    assert!(hits <= 24, "{hits}");
    assert_eq!(hits + stood_for, 500, "and what was merged is counted");
    assert_eq!(w.c.waiting(), 0);
}

#[test]
fn made_up_phones_cannot_aim_a_community_at_a_site() {
    let mut w = World::new(1);
    let victim = "https://victim.example";
    for i in 0..500 {
        w.stranger(&format!("{victim}/{i}"), T);
    }
    let mut aimed = w.go(&w.say(0, all(), "x"));
    let mut hits = 0;
    for t in 1..600 {
        for r in &aimed {
            hits += 1;
            w.c.outcome(&r.end().url, false, T + t);
        }
        aimed = w.c.tick(T + t);
    }
    assert!(hits <= 5, "{hits}");
    assert_eq!(w.c.waiting(), 0);

    // Any moderator's app can tell they are made up when their cards don't match, and drop them.
    let mut w = World::new(1);
    for _ in 0..500 {
        let mut p = Phone::at(APPLE);
        let mut r = p.register(&w.s, T);
        r.card = random::<60>().to_vec();
        forge(&mut r, &w.s.reg, &p.bell.owner(&w.line));
        w.m.register(r, T).unwrap();
    }
    let (s, a) = (w.s.clone(), w.a);
    let list = fetch(&w.m, &s, &a, T);
    let real: HashSet<Tag> = member::members(&list, &s).iter().map(|m| m.slot).collect();
    let fakes: Vec<Tag> = list.slots.iter().map(|s| s.0).filter(|t| !real.contains(t)).collect();
    assert_eq!((real.len(), fakes.len()), (1, 500));
    w.tell(&s, &a, fakes, None).unwrap();
    assert_eq!(w.size(&s), 1);
}

#[test]
fn a_small_push_service_gets_everyone_at_its_own_pace() {
    let mut w = World::new(0);
    for i in 0..100 {
        w.join(Phone::at(&format!("https://ntfy.example/{i}")));
    }
    let run = |w: &mut World, at: u64, secs: u64| {
        w.now = at;
        let mut batch = w.go(&w.say(0, all(), "x"));
        let mut rang = HashSet::new();
        for t in 0..secs {
            for r in &batch {
                rang.insert(r.end().url.clone());
                w.c.outcome(&r.end().url, true, at + t);
            }
            batch = w.c.tick(at + t + 1);
        }
        rang.len()
    };
    assert_eq!(run(&mut w, T, 60), 99);
    assert!(run(&mut w, T + 600, 4) > 90, "and faster once it has kept up");
}

#[test]
fn a_flood_pushes_out_itself() {
    let mut w = World::new(3);
    w.m.set_room(100);
    let day = T + 90_000;
    for _ in 0..600 {
        w.stranger(APPLE, day);
    }
    w.p.push(Phone::new());
    let s = w.s.clone();
    w.reg(3, &s, day + 2).unwrap();
    assert!((0..4).all(|i| w.here(&s, i)), "a newcomer gets in, and nobody here for a day is pushed out");
    assert_eq!(w.size(&s), 103);

    let mut w = World::new(0);
    w.m.set_room(50);
    for d in 0..10u64 {
        for _ in 0..50 {
            w.stranger(APPLE, T + d * 90_000);
        }
    }
    assert_eq!(w.m.counts().1, 150, "one kept up for days stops growing");
}

#[test]
fn clearing_fakes_early_saves_a_first_day_flood() {
    let mut w = World::new(40);
    w.m.set_room(200);
    let (s, a) = (w.s.clone(), w.a);
    let ours: HashSet<Tag> = (0..40).map(|i| w.owner(i)).collect();
    w.now = T + 1;
    for i in 0..1000 {
        w.stranger(APPLE, T + 1);
        if i % 40 == 0 && w.size(&s) > 100 {
            let bad: Vec<Tag> = fetch(&w.m, &s, &a, T + 1).slots.iter().map(|s| s.0).filter(|t| !ours.contains(t)).collect();
            w.tell(&s, &a, bad, None).unwrap();
        }
    }
    assert!((0..40).all(|i| w.here(&s, i)));
}

#[test]
fn one_person_registers_sixteen_devices_not_thousands() {
    let mut w = World::new(1);
    let bell = w.p[0].bell.clone();
    let refused = (0..40)
        .filter(|_| {
            let mut f = Phone::at(APPLE);
            f.bell = bell.clone();
            let r = f.register(&w.s, T);
            w.m.register(r, T) == Err(Refusal::TooManyDevices)
        })
        .count();
    assert_eq!(refused, 25);
}

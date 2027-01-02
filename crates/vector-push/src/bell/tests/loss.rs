use rand::{rngs::StdRng, Rng, SeedableRng};

use super::world::*;
use crate::bell::keys::*;
use crate::bell::matcher::{Entry, Matcher};
use crate::bell::member;
use crate::bell::wire::*;
use crate::random;

#[test]
fn lost_requests_and_answers_all_land_in_the_end() {
    let mut g = StdRng::seed_from_u64(7);
    for _ in 0..30 {
        let mut w = World::new(0);
        let (a, s1) = (w.a, w.s.clone());
        let mut t = T;
        // Each side resends until it hears back; two in five requests and two in five answers
        // vanish, and the pusher restarts.
        let mut send = |m: &mut Matcher, t: &mut u64, f: &mut dyn FnMut(&mut Matcher, u64) -> Result<(), Refusal>| loop {
            *t += 1;
            if g.gen_bool(0.1) {
                *m = restarted(m);
            }
            if g.gen_bool(0.4) {
                continue;
            }
            match f(m, *t) {
                Err(Refusal::Old) => return false,
                a => a.unwrap(),
            }
            if !g.gen_bool(0.4) {
                return true;
            }
        };
        for mut p in (0..20).map(|_| Phone::new()) {
            let mut r = p.register(&s1, t);
            while !send(&mut w.m, &mut t, &mut |m, t| m.register(r.clone(), t)) {
                r = p.register(&s1, t);
            }
            w.p.push(p);
        }
        w.now = t;
        let (s2, r2) = w.next(&a);
        for m in w.moves(&s1, &s2, &a, true, |_| true) {
            assert!(send(&mut w.m, &mut t, &mut |k, t| k.move_to(m.clone(), t)));
        }
        w.now = t;
        let o = w.go(&w.say_at(0, &s2, &r2, all(), "x"));
        assert!((1..20).all(|i| w.got(i, &o).is_some()));
        assert_eq!(w.m.counts().1, 20);
    }
}

#[test]
fn a_wrong_clock_is_told_the_time() {
    let mut w = World::new(1);
    let s = w.s.clone();
    w.p[0].lines.clear();
    let wrong = T + 10_800;
    let r = w.p[0].register(&s, wrong);
    assert_eq!(w.m.register(r, T), Err(Refusal::Old));
    w.p[0].skew = T as i64 - wrong as i64;
    let r = w.p[0].register(&s, wrong + 1);
    w.m.register(r, T + 1).unwrap();
}

#[test]
fn an_old_registration_cannot_pull_a_phone_back() {
    let mut w = World::new(3);
    let (a, s) = (w.a, w.s.clone());
    let old = w.p[1].register(&w.s, T + 1);
    w.m.register(old.clone(), T + 1).unwrap();
    let (s2, _) = w.next(&a);
    w.step(&s, &s2, &a, true);
    w.reg(1, &s2, T + 2).unwrap();
    let _ = w.m.register(old.clone(), T + 3);
    assert_eq!(w.size(&s2), 3);
    w.m.forget_seen();
    assert_eq!(w.m.register(old.clone(), T + 3), Err(Refusal::Stale));
    assert_eq!(Matcher::default().register(old, T + 700), Err(Refusal::Old), "nor once storage is lost");
}

#[test]
fn a_repeated_ring_rings_once_and_an_early_one_can_be_sent_again() {
    let mut w = World::new(3);
    let (a, s) = (w.a, w.s.clone());
    let r = w.say(0, all(), "once");
    assert_eq!(w.go(&r).len(), 2);
    w.restart();
    assert_eq!(w.m.ring(&r, T + 1).err(), Some(Refusal::Repeat));

    let (s2, r2) = w.next(&a);
    let early = w.say_at(0, &s2, &r2, all(), "x");
    assert_eq!(w.m.ring(&early, T).err(), Some(Refusal::Nobody));
    w.step(&s, &s2, &a, true);
    assert_eq!(w.m.ring(&early, T + 5).unwrap().len(), 2);
}

#[test]
fn old_addresses_go_once_phones_have_opened_again() {
    let mut w = World::new(3);
    let (a, b) = (w.a, w.b);
    let mut cur = (w.s.clone(), w.read);
    for i in 0..60 {
        let by = if i % 2 == 0 { a } else { b };
        let t = w.next(&by);
        w.step(&cur.0, &t.0, &by, true);
        cur = t;
    }
    w.now = T + 90_000;
    for i in 0..3 {
        w.reg(i, &cur.0, w.now).unwrap();
    }
    w.m.tidy(w.now);
    assert_eq!(w.m.counts(), (1, 3));
    assert_eq!(w.heard(&cur.0, &cur.1), 2);
}

#[test]
fn phones_silent_for_90_days_go_then_their_address() {
    let mut w = World::new(3);
    let s = w.s.clone();
    w.reg(0, &s, T + 80 * 86_400).unwrap();
    w.m.tidy(T + 95 * 86_400);
    assert_eq!(w.size(&s), 1);
    w.m.tidy(T + 200 * 86_400);
    w.m.tidy(T + 200 * 86_400);
    assert_eq!(w.m.counts(), (0, 0));
    assert!(enc(&w.m).len() < 100, "with nothing left behind");
}

/// The disk holds a snapshot and what happened since. Whatever happened, both together are the
/// state that was running.
#[test]
fn the_journal_replays_to_the_same_state() {
    let mut g = StdRng::seed_from_u64(11);
    for round in 0..12 {
        let mut w = World::new(0);
        w.m.set_room(12);
        let (mut disk, mut log) = (restarted(&w.m), vec![]);
        let (a, b) = (w.a, w.b);
        let mut cur = (w.s.clone(), w.read);
        for _ in 0..12 {
            w.p.push(Phone::new());
        }
        for step in 0..160u64 {
            w.now = T + step * if round % 2 == 0 { 7 } else { 9_000 };
            let (now, by) = (w.now, if g.gen_bool(0.5) { a } else { b });
            let i = g.gen_range(0..w.p.len());
            let e = match g.gen_range(0..12) {
                0..=4 => Entry::Register(w.p[i].register(&cur.0, now), now),
                5 => Entry::Register(Phone::new().register(&cur.0, now), now),
                6 => Entry::Register(w.p[i].leave(&cur.0, now), now),
                7 => {
                    let r = w.say_at(i, &cur.0, &cur.1, all(), "x");
                    if w.m.ring(&r, now).is_ok() {
                        log.push(enc(&Matcher::rang(&r, now)));
                    }
                    continue;
                }
                8 => {
                    let (t, k) = w.next(&by);
                    for m in w.moves(&cur.0, &t, &by, true, |_| true) {
                        w.m.move_to(m.clone(), now).unwrap();
                        log.push(enc(&Entry::Move(m, now)));
                    }
                    cur = (t, k);
                    continue;
                }
                9 => {
                    let who = x_only(&w.line.owner(&w.p[i].bell.public()));
                    Entry::Out(member::out(&cur.0, &by, vec![slot(&who)], [None, Some(true), Some(false)][g.gen_range(0..3)], now), now)
                }
                10 => Entry::Forget(w.p[i].lines.get(&w.line).map_or_else(random, |l| l.dev)),
                _ => Entry::Tidy(now),
            };
            // Only what was taken is written down.
            let bytes = enc(&e);
            if w.m.apply(e).1 {
                log.push(bytes);
            }
            if g.gen_bool(0.02) {
                (disk, log) = (restarted(&w.m), vec![]);
            }
        }
        for e in log {
            let _ = disk.apply(dec(&e).unwrap());
        }
        assert!(disk == w.m, "round {round}");
    }
}

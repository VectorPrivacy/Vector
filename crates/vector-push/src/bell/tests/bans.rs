use super::world::*;
use crate::bell::keys::*;
use crate::bell::member;
use crate::bell::wire::*;
use crate::random;

#[test]
fn a_ban_leaves_them_nobody_and_everyone_else_rings() {
    let mut w = World::new(4);
    let (a, b, s) = (w.a, w.b, w.s.clone());
    let bad = w.p[3].id();
    let (s2, r2) = w.next(&a);
    let v = w.moves(&s, &s2, &a, true, |k| *k != bad);
    w.run(v);
    assert!(w.go(&w.say(3, all(), "still here?")).is_empty(), "the old address reaches nobody who moved");
    let o = w.go(&w.say_at(0, &s2, &r2, all(), "after"));
    assert_eq!(o.len(), 2);
    assert!((1..3).all(|i| w.got(i, &o).as_deref() == Some("after")), "closed phones read it with nothing handed to them");

    let mut from = (s2, r2);
    for i in 0..60 {
        let by = if i % 2 == 0 { a } else { b };
        let t = w.next(&by);
        w.step(&from.0, &t.0, &by, true);
        from = t;
    }
    let o = w.go(&w.say_at(0, &from.0, &from.1, all(), "sixty later"));
    assert!((1..3).all(|i| w.got(i, &o).as_deref() == Some("sixty later")));
}

#[test]
fn bans_where_the_key_stays() {
    let mut w = World::new(4);
    let (a, b, s) = (w.a, w.b, w.s.clone());
    let (o1, o2, o3) = (w.owner(1), w.owner(2), w.owner(3));
    let old = w.p[2].register(&w.s, T);
    w.tell(&s, &a, vec![o1], Some(true)).unwrap();
    w.tell(&s, &b, vec![o2], Some(true)).unwrap();
    assert_eq!(w.size(&s), 2, "two moderators at the same moment both count");
    assert_eq!(w.reg(1, &s, T + 5), Err(Refusal::Barred));
    assert_eq!(w.reg(2, &s, T + 5), Err(Refusal::Barred));

    w.now = T + 6;
    w.tell(&s, &b, vec![o1], Some(false)).unwrap();
    assert!(w.reg(1, &s, T + 7).is_ok() && w.here(&s, 1), "an unban lets them back");
    assert_eq!(w.reg(2, &s, T + 7), Err(Refusal::Barred), "and nobody else");

    w.now = T + 8;
    w.tell(&s, &a, vec![o1], None).unwrap();
    assert_eq!(w.size(&s), 2, "a kick removes the phone");
    assert!(w.m.register(old, T + 8).is_err(), "an old registration doesn't bring one back");
    assert!(w.reg(1, &s, T + 9).is_ok() && w.here(&s, 1), "rejoining does");

    for _ in 0..5 {
        let junk = (0..1000).map(|_| random()).collect();
        let _ = w.tell(&s, &a, junk, Some(true));
    }
    assert_eq!(w.tell(&s, &a, vec![random()], Some(true)), Err(Refusal::Full), "junk bans fill one's own allowance");
    w.tell(&s, &b, vec![o3], Some(true)).unwrap();
    assert_eq!(w.reg(3, &s, T + 9), Err(Refusal::Barred), "not another's");

    let d = w.demoted();
    w.relist(&s, &d, &b, false, vec![o2, o3]).unwrap();
    assert_eq!(w.reg(3, &s, T + 10), Err(Refusal::Barred), "a ban holds at the address before a demotion");
    assert_eq!(w.reg(3, &d, T + 11), Err(Refusal::Barred), "and the one after");
    assert_eq!([1, 2, 3].map(|i| w.here(&d, i)), [true, false, false]);
}

#[test]
fn a_ban_after_a_demotion_covers_the_address_before_it() {
    let mut w = World::new(4);
    let (b, s1, d, o2) = (w.b, w.s.clone(), w.demoted(), w.owner(2));
    w.relist(&s1, &d, &b, false, vec![]).unwrap();
    w.tell(&d, &b, vec![o2], Some(true)).unwrap();
    w.reg(2, &s1, T + 5).unwrap();
    let r = w.say_from(0, &d, &w.read, &[w.auth.clone()], all(), "x");
    let o = w.go(&r);
    assert!(!w.here(&d, 2));
    assert_eq!(o.len(), 2);
    assert!(!w.rang(2, &o));
}

#[test]
fn a_ban_outlives_who_made_it_and_a_rogues_unban_does_not() {
    let mut w = World::new(4);
    let (a, b, s1, o3, rd) = (w.a, w.b, w.s.clone(), w.owner(3), w.read);
    w.tell(&s1, &a, vec![o3], Some(true)).unwrap();
    let d = w.demoted();
    w.relist(&s1, &d, &b, false, vec![o3]).unwrap();
    assert_eq!(w.heard(&d, &rd), 2);
    assert!(!w.here(&d, 3));

    let mut w = World::new(4);
    let (a, b, s1, o3) = (w.a, w.b, w.s.clone(), w.owner(3));
    w.tell(&s1, &b, vec![o3], Some(true)).unwrap();
    w.now += 1;
    w.tell(&s1, &a, vec![o3], Some(false)).unwrap();
    assert!(w.here(&s1, 3));
    let d = w.demoted();
    w.relist(&s1, &d, &b, false, vec![]).unwrap();
    assert!(!w.here(&d, 3), "the ban under it stands again");
}

#[test]
fn a_moderator_finds_who_to_let_back() {
    let mut w = World::new(4);
    let (a, b, s) = (w.a, w.b, w.s.clone());
    w.tell(&s, &a, vec![w.owner(3)], Some(true)).unwrap();
    w.tell(&s, &a, vec![w.owner(2)], None).unwrap();
    let list = fetch(&w.m, &s, &b, w.now);
    assert_eq!((member::members(&list, &s).len(), member::outs(&list, &s).len()), (2, 2));
    let back = member::outs(&list, &s).into_iter().find(|m| m.npub == w.p[3].id()).unwrap();
    w.now += 1;
    w.tell(&s, &b, vec![back.slot], Some(false)).unwrap();
    assert!(w.here(&s, 3) && !w.here(&s, 2));
}

#[test]
fn an_old_ban_of_a_phone_long_gone_is_forgotten() {
    const DAY: u64 = 86_400;
    let mut w = World::new(4);
    let (a, s) = (w.a, w.s.clone());
    w.tell(&s, &a, vec![w.owner(2), w.owner(3)], Some(true)).unwrap();
    let gone = w.dev(3);
    w.m.forget(&gone);
    for days in [2, 80] {
        w.m.tidy(T + days * DAY);
        assert_eq!(w.reg(3, &s, T + days * DAY), Err(Refusal::Barred), "after {days} days");
    }
    w.reg(0, &s, T + 80 * DAY).unwrap();
    w.m.tidy(T + 91 * DAY);
    assert!(w.reg(3, &s, T + 91 * DAY).is_ok(), "it would have come back under another key anyway");
}

#[test]
fn leaving_removes_it() {
    let mut w = World::new(3);
    let r = w.p[0].leave(&w.s, T + 10);
    let again = r.seq;
    w.m.register(r, T + 10).unwrap();
    assert_eq!(w.size(&w.s), 2);
    let mut z = w.p[0].register(&w.s, T + 10);
    z.seq = again;
    forge(&mut z, &w.s.reg, &w.p[0].bell.owner(&w.line));
    assert_eq!(w.m.register(z, T + 10), Err(Refusal::Stale));
}

#[test]
fn two_bans_at_once_ring_at_whichever_key_wins() {
    for i in 0..40 {
        let mut w = World::new(3);
        let (a, b, s) = (w.a, w.b, w.s.clone());
        let t = [w.next(&a), w.next(&b)];
        w.step(&s, &t[0].0, &a, true);
        w.step(&s, &t[1].0, &b, true);
        let o = w.go(&w.say_at(0, &t[i % 2].0, &t[i % 2].1, all(), "x"));
        assert!((1..3).all(|i| w.got(i, &o).is_some()));
    }
    // The winner also brings phones that opened on the losing key.
    let mut w = World::new(3);
    let (s1, a, b) = (w.s.clone(), w.a, w.b);
    let t = [w.next(&a), w.next(&b)];
    w.step(&s1, &t[0].0, &a, true);
    w.step(&s1, &t[1].0, &b, true);
    w.reg(1, &t[1].0, T + 1).unwrap();
    w.now = T + 1;
    w.step(&t[1].0, &t[0].0, &a, true);
    assert_eq!(w.heard(&t[0].0, &t[0].1), 2);
}

#[test]
fn a_ban_half_done_leaves_nobody_deaf_and_anyone_can_finish_it() {
    let n = 2 * MOVE_CHUNK + 60;
    let mut w = World::new(n);
    let (a, b, s1, r1) = (w.a, w.b, w.s.clone(), w.read);
    let (s2, r2) = w.next(&a);
    let (first, retry) = (w.moves(&s1, &s2, &a, true, |_| true), w.moves(&s1, &s2, &a, true, |_| true));
    w.run(vec![first[2].clone()]);
    assert_eq!(w.heard(&s1, &r1) + w.heard(&s2, &r2), n - 1);
    let half = restarted(&w.m);

    w.restart();
    w.run(vec![retry[1].clone(), first[0].clone(), first[0].clone(), retry[2].clone()]);
    let o = w.go(&w.say_at(0, &s2, &r2, all(), "x"));
    assert_eq!(w.heard(&s1, &r1), 0);
    assert!((1..n).all(|i| w.got(i, &o).is_some()), "late, repeated and retried parts finish it, across a restart");

    w.m = half;
    let d = Scope::new(&w.line, &r2, None, &Auth { mover: pk(&b), ..w.auth.clone() });
    w.step(&s1, &d, &b, true);
    let o = w.go(&w.say_at(0, &d, &r2, all(), "x"));
    assert!((1..n).all(|i| w.got(i, &o).is_some()), "or another moderator finishes it for them");
}

#[test]
fn finishing_a_half_done_ban_after_phones_opened_on_it_works_in_either_order() {
    let n = MOVE_CHUNK + 60;
    let mut w = World::new(n);
    let (s1, a, b) = (w.s.clone(), w.a, w.b);
    let (s2, _) = w.next(&a);
    let v = w.moves(&s1, &s2, &a, true, |_| true);
    w.run(vec![v[1].clone()]);
    for i in 1..101 {
        w.reg(i, &s2, T + 1).unwrap();
    }
    w.now = T + 2;
    let keep = restarted(&w.m);
    for order in [[&s2, &s1], [&s1, &s2]] {
        w.m = restarted(&keep);
        w.c = Default::default();
        let (d, rd) = w.next(&b);
        for f in order {
            w.step(f, &d, &b, true);
        }
        let o = w.go(&w.say_at(0, &d, &rd, all(), "x"));
        assert_eq!((1..n).filter(|i| w.got(*i, &o).is_some()).count(), n - 1);
    }
}

#[test]
fn a_move_repeated_is_stored_once_and_replayed_wakes_nobody() {
    let mut w = World::new(60);
    let (a, b, s) = (w.a, w.b, w.s.clone());
    let (s2, r2) = w.next(&a);
    let (s3, _) = w.next(&b);
    let ab = w.moves(&s, &s2, &a, true, |_| true).remove(0);
    w.run(vec![ab.clone()]);
    let size = enc(&w.m).len();
    for _ in 0..200 {
        w.m.move_to(ab.clone(), T + 1).unwrap();
    }
    assert_eq!(enc(&w.m).len(), size);

    let bad = w.p[7].id();
    let v = w.moves(&s2, &s3, &b, true, |k| *k != bad);
    w.run(v);
    let before = w.heard(&s2, &r2);
    assert!(before <= 1);
    assert_eq!(w.m.move_to(ab.clone(), T + 90 * 86_400), Err(Refusal::Old));
    w.m.forget_seen();
    w.m.move_to(ab, T + 60).unwrap();
    assert_eq!(w.heard(&s2, &r2), before);
}

#[test]
fn a_demotion_is_one_small_request() {
    let mut w = World::new(200);
    let (s1, rd, d, a, b) = (w.s.clone(), w.read, w.demoted(), w.a, w.b);
    let gap = w.say_from(0, &d, &rd, &[w.auth.clone()], all(), "x");
    assert_eq!(w.m.ring(&gap, T).unwrap().len(), 199, "a sender who hears of it before the pusher does still reaches everyone");

    let m = member::relist(&s1, &d, &b, false, vec![], T);
    let was = enc(&w.m).len();
    assert!(enc(&m).len() < 800);
    w.m.move_to(m, T).unwrap();
    assert!(enc(&w.m).len() - was < 800);
    let r = w.say_from(0, &d, &rd, &[w.auth.clone()], all(), "x");
    let o = w.go(&r);
    assert_eq!(o.len(), 199);
    assert!((1..200).all(|i| w.got(i, &o).is_some()));
    assert_eq!(w.heard(&s1, &rd), 199);

    // The demoted moderator has no say at the new address, nor any way to write to it from the old one.
    let o1 = w.owner(1);
    let nx = w.next(&a).0;
    let mut m = member::relist(&d, &nx, &a, true, vec![], T);
    m.keep = Some(vec![]);
    m.sig = sign(&a, &m.digest());
    assert_eq!(w.m.move_to(m, T), Err(Refusal::NotMod));
    assert_eq!(w.tell(&d, &a, vec![o1], Some(true)), Err(Refusal::NotMod));
    assert_eq!(w.relist(&s1, &d, &a, true, vec![o1]), Err(Refusal::Address));
    assert_eq!(w.heard(&d, &rd), 199);
}

#[test]
fn losing_everyone_takes_effect_at_the_old_address_too() {
    let mut w = World::new(6);
    let (s1, rd, b) = (w.s.clone(), w.read, w.b);
    let e2 = random_secret();
    let d = w.led(&rd, w.auth.mods.clone(), &b, pk(&e2));
    w.relist(&s1, &d, &b, false, vec![]).unwrap();
    assert_eq!(w.heard(&s1, &rd), 0);
    let to_b = to(&[w.at(1)]);
    assert_eq!(w.go(&w.say(0, to_b, "x")).len(), 1, "ordinary pings still work there");
    let mut r = w.say_at(0, &d, &rd, all(), "x");
    resign(&mut r, &w.ring, Some(&e2));
    assert_eq!(w.m.ring(&r, T).unwrap().len(), 5);

    // And at the address before that one.
    let mut w = World::new(6);
    let (s0, b, r0) = (w.s.clone(), w.b, w.read);
    let d = w.demoted();
    w.relist(&s0, &d, &b, false, vec![]).unwrap();
    let d2 = w.led(&r0, d.auth.mods.clone(), &b, pk(&random_secret()));
    w.relist(&d, &d2, &b, false, vec![]).unwrap();
    assert_eq!((w.heard(&d, &r0), w.heard(&s0, &r0)), (0, 0));
}

#[test]
fn a_ban_after_a_demotion_silences_every_address_behind_it() {
    let mut w = World::new(6);
    let (s0, b, r0) = (w.s.clone(), w.b, w.read);
    let d = w.demoted();
    w.relist(&s0, &d, &b, false, vec![]).unwrap();
    let bad = w.p[5].id();
    let k = random();
    let s2 = Scope::new(&w.line, &k, None, &d.auth);
    let v = w.moves(&d, &s2, &b, true, |k| *k != bad);
    w.run(v);
    let ids: Vec<Id> = (0..5).map(|i| w.at(i)).collect();
    for s in [&d, &s0] {
        assert!(w.go(&w.say_at(5, s, &r0, to(&ids), "still here")).is_empty());
    }
    assert_eq!(w.heard(&s2, &k), 4);
}

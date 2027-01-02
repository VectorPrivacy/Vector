use secp256k1::SecretKey;

use super::world::*;
use crate::bell::disk;
use crate::bell::keys::*;
use crate::bell::matcher::Matcher;
use crate::bell::member;
use crate::bell::wire::*;
use crate::random;

#[test]
fn outsiders_get_nothing() {
    let mut w = World::new(3);
    let other = World::new(1);
    let mut f = w.say(0, all(), "x");
    resign(&mut f, &other.ring, None);
    assert_eq!(w.m.ring(&f, T).err(), Some(Refusal::MayNotPost));

    let mut q = Phone::new();
    let own = q.bell.owner(&w.line);
    let mut g = q.register(&w.s, T);
    forge(&mut g, &other.s.reg, &own);
    assert_eq!(w.m.register(g, T), Err(Refusal::NotMember));

    let mut g = q.register(&w.s, T);
    g.owner = x_only(&w.line.owner(&w.p[1].bell.public()));
    forge(&mut g, &w.s.reg, &own);
    assert_eq!(w.m.register(g, T), Err(Refusal::NotYours), "someone else's place");

    let mut g = q.register(&w.s, T + 1);
    g.dev = w.dev(1);
    forge(&mut g, &w.s.reg, &own);
    assert_eq!(w.m.register(g, T + 1), Err(Refusal::NotYours), "someone else's device");
    assert_eq!(w.size(&w.s), 3);

    let before = enc(&w.m).len();
    let nowhere = Scope::new(&Line(random()), &random(), None, &w.auth);
    let junk = w.say_at(0, &nowhere, &random(), all(), "x");
    for _ in 0..100 {
        assert_eq!(w.m.ring(&junk, T).err(), Some(Refusal::Nobody));
        assert_eq!(w.m.out(member::out(&nowhere, &w.a, vec![random()], Some(true), T), T), Err(Refusal::Nowhere));
    }
    assert_eq!(enc(&w.m).len(), before, "junk stores nothing");

    assert!(fetch(&w.m, &w.s, &w.ring, T).slots.is_empty(), "only a moderator may list phones");
    assert_eq!(fetch(&w.m, &w.s, &w.b, T).slots.len(), 3);
    assert_eq!(w.m.reach(&member::ask(&w.s, &w.ring, true, T), T).err(), Some(Refusal::NotMod));
    assert_eq!(w.m.reach(&member::ask(&w.s, &w.a, true, T), T).unwrap().0, 3);
}

/// Whether anything that names one of our phones or people is in these bytes.
fn names_someone(d: &[u8], w: &World) -> bool {
    let has = |x: &[u8]| d.windows(x.len()).any(|y| y == x);
    w.p.iter().enumerate().any(|(i, p)| has(&p.end.url.as_bytes()[27..51]) || has(&p.id()) || has(&p.end.busy) || has(&p.end.auth) || has(&w.at(i)))
}

#[test]
fn what_is_kept_names_nobody() {
    let mut w = World::new(3);
    let rest = random();
    let mut disk = vec![];
    disk::write(&rest, &w.m, &mut disk).unwrap();
    assert!(disk::read::<Matcher>(&random(), &disk[..]).unwrap().is_none());
    assert!(!names_someone(&disk, &w));
    assert!(!w.m.regs().any(|(_, r)| disk.windows(32).any(|x| x == r.owner || x == r.home)));

    assert!(!names_someone(&enc(&w.m), &w), "nor with the disk's own key");
    assert_eq!(disk::read::<Matcher>(&rest, &disk[..]).unwrap().unwrap().counts(), (1, 3));

    // With a member's keys too it does, which is what one pusher costs.
    let opened: Vec<u8> = w.m.regs().flat_map(|(_, s)| [open(&w.s.lock, &s.prefs).unwrap(), open(&w.s.cards, &s.card).unwrap()].concat()).collect();
    assert!(names_someone(&opened, &w));

    assert_eq!(w.go(&w.say(0, all(), "x")).len(), 2);
    assert_eq!(w.c.waiting(), 0, "and no push address stays in memory once sent");
}

#[test]
fn one_phone_on_two_lines_shares_nothing_kept() {
    let mut w = World::new(1);
    let line2 = Line(random());
    let s2 = Scope::new(&line2, &random(), None, &Auth::default());
    w.reg(0, &s2, T).unwrap();
    let parts = |s: &Scope| {
        let (dev, r) = w.m.regs().find(|x| x.1.home == s.addr).unwrap();
        let p = Prefs::open(&s.lock, &r.prefs).unwrap();
        vec![r.owner.to_vec(), dev.to_vec(), r.prefs.clone(), r.card.clone(), p.hint.to_vec(), p.me.to_vec()]
    };
    let (a, b) = (parts(&w.s), parts(&s2));
    assert!(!a.iter().any(|x| b.contains(x)));
}

/// `a` copies `src` to addresses only they control, and on through chains of made-up moderators.
fn spree(w: &mut World, src: &Scope, k: usize) -> usize {
    let a = w.a;
    let mut sent = 0;
    let mut go = |w: &mut World, from: &Scope, to: &Scope, by: &SecretKey| {
        for m in w.moves(from, to, by, true, |_| true) {
            sent += enc(&m).len();
            let _ = w.m.move_to(m, w.now);
        }
    };
    for i in 0..k {
        let mut from = w.led(&random(), vec![pk(&a)], &a, pk(&a));
        go(w, src, &from, &a);
        if i % 20 == 0 {
            let mut by = a;
            for _ in 0..10 {
                let next = random_secret();
                let nx = w.led(&random(), vec![pk(&by), pk(&next)], &by, [0; 32]);
                go(w, &from, &nx, &by);
                (from, by) = (nx, next);
            }
        }
    }
    sent
}

#[test]
fn a_rogue_moderator_is_undone_by_one_request() {
    let mut w = World::new(6);
    let (s1, rd, a, b) = (w.s.clone(), w.read, w.a, w.b);
    let everyone: Vec<Tag> = (0..6).map(|i| w.owner(i)).collect();
    let start = enc(&w.m).len();
    let sent = spree(&mut w, &s1, 200);
    w.tell(&s1, &a, everyone.clone(), Some(true)).unwrap();
    let lair = w.led(&rd, vec![pk(&a)], &a, pk(&a));
    w.relist(&s1, &lair, &a, true, vec![]).unwrap();
    assert_eq!(w.heard(&s1, &rd), 0, "they can silence closed phones");
    assert!(enc(&w.m).len() - start < sent * 5 / 4, "and store no more than they send");

    let d = w.demoted();
    w.relist(&s1, &d, &b, false, vec![]).unwrap();
    let o = w.go(&w.say_at(0, &d, &rd, all(), "back"));
    assert!((1..6).all(|i| w.got(i, &o).as_deref() == Some("back")), "until someone demotes them");

    spree(&mut w, &s1, 60);
    let _ = w.tell(&s1, &a, everyone.clone(), None);
    let _ = w.tell(&s1, &a, everyone, Some(true));
    let r = w.say_from(0, &d, &rd, &[w.auth.clone()], all(), "x");
    assert_eq!(w.m.ring(&r, T).unwrap().len(), 5, "nothing they do at the old address reaches the new one");

    let mut cur = (d, rd);
    for _ in 0..30 {
        let k = random();
        let nx = Scope::new(&w.line, &k, None, &cur.0.auth);
        w.step(&cur.0, &nx, &b, true);
        spree(&mut w, &s1, 3);
        cur = (nx, k);
        assert_eq!(w.heard(&cur.0, &cur.1), 5);
    }
    w.now = T + 5;
    w.reg(1, &cur.0, T + 5).unwrap();
    let dev = w.dev(1);
    let lists = w.m.addrs().filter(|k| w.m.here(k).contains(&dev)).count();
    assert_eq!(lists, 1, "opening Vector takes a phone off every rogue list");
}

#[test]
fn a_rogue_still_listed_changes_nothing_at_new_addresses() {
    let mut w = World::new(4);
    let (a, b) = (w.a, w.b);
    let mut cur = (w.s.clone(), w.read);
    for _ in 0..30 {
        let (nx, k) = w.next(&b);
        w.step(&cur.0, &nx, &b, true);
        cur = (nx, k);
        assert_eq!(w.heard(&cur.0, &cur.1), 3);
        for _ in 0..12 {
            let lair = w.led(&random(), vec![pk(&a)], &a, w.auth.everyone);
            w.step(&cur.0, &lair, &a, false);
        }
        assert_eq!(w.heard(&cur.0, &cur.1), 3);
    }
}

#[test]
fn junk_at_the_current_address_is_repaired_from_the_one_before() {
    let mut w = World::new(4);
    let (s1, a, b) = (w.s.clone(), w.a, w.b);
    let live = w.next(&a);
    let mut v = w.moves(&s1, &live.0, &a, true, |_| true);
    for m in &mut v {
        m.lock = random::<60>().to_vec();
        for k in m.keep.as_mut().unwrap() {
            k.1 = random::<60>().to_vec();
        }
        m.sig = sign(&a, &m.digest());
    }
    w.run(v);
    assert_eq!(w.heard(&live.0, &live.1), 0);
    let d = w.led(&live.1, vec![pk(&b)], &b, w.auth.everyone);
    w.relist(&live.0, &d, &b, false, vec![]).unwrap();
    assert_eq!(w.heard(&d, &live.1), 0);
    w.step(&s1, &d, &b, false);
    let o = w.go(&w.say_at(0, &d, &live.1, all(), "back"));
    assert!((1..4).all(|i| w.got(i, &o).as_deref() == Some("back")));
}

#[test]
fn a_maze_of_addresses_is_walked_once() {
    let mut w = World::new(3);
    let (a, rd) = (w.a, w.read);
    let mut layer = vec![w.s.clone()];
    for _ in 0..30 {
        let next: Vec<Scope> = (0..8).map(|_| w.led(&rd, vec![pk(&a), random()], &a, [0; 32])).collect();
        for nx in &next {
            for f in &layer {
                w.relist(f, nx, &a, false, vec![]).unwrap();
            }
        }
        layer = next;
    }
    let b = w.at(1);
    let r = w.say_at(0, &layer[0], &rd, to(&[b]), "x");
    assert_eq!(w.m.ring(&r, T).unwrap().len(), 1);
}

#[test]
fn a_banned_moderator_reaches_nobody_through_addresses_of_their_own() {
    let mut w = World::new(6);
    let (s1, a, b, r1) = (w.s.clone(), w.a, w.b, w.read);
    let early = w.led(&r1, vec![pk(&a)], &a, pk(&a));
    w.relist(&s1, &early, &a, false, vec![]).unwrap();
    let bad = w.p[0].id();
    let d = w.led(&random(), vec![pk(&b)], &b, w.auth.everyone);
    let v = w.moves(&s1, &d, &b, true, |k| *k != bad);
    w.run(v);
    w.now = T + 30 * 86_400;
    let late = w.led(&r1, vec![pk(&a), random()], &a, pk(&a));
    let _ = w.relist(&s1, &late, &a, false, vec![]);
    for l in [&early, &late] {
        let mut r = w.say_at(0, l, &r1, all(), "banned and ringing");
        resign(&mut r, &w.ring, Some(&a));
        assert!(w.m.ring(&r, w.now).unwrap_or_default().is_empty());
        assert!(fetch(&w.m, l, &a, w.now).slots.is_empty());
    }
    assert!(fetch(&w.m, &s1, &a, w.now).slots.is_empty());
    assert_eq!(w.size(&d), 5);
}

#[test]
fn nobody_fires_someone_above_them() {
    let mut w = World::new(4);
    let (s1, a, b, rd) = (w.s.clone(), w.a, w.b, w.read);
    let nx = w.led(&rd, vec![pk(&a)], &a, w.auth.everyone);
    w.relist(&s1, &nx, &a, false, vec![]).unwrap();
    let k = w.next(&b);
    w.step(&s1, &k.0, &b, true);
    assert_eq!(w.heard(&k.0, &k.1), 3);
}

#[test]
fn someones_words_cannot_be_used_again() {
    let mut w = World::new(3);
    let b = w.at(1);
    let r = w.say(0, to(&[]), "evacuate now");
    w.go(&r);
    for (id, at) in [(random(), T + 86_400), (r.id, T + 86_400), (random(), T), (r.id, T)] {
        let mut z = Ring { id, at, whom: to(&[b]), ..r.clone() };
        resign(&mut z, &w.ring, None);
        w.now = at;
        let o = w.go(&z);
        assert!(w.got(1, &o).is_none(), "today or tomorrow");
    }
    // Nor raised to an @everyone, by someone who holds the body key.
    w.now = T;
    let r = w.say(0, to(&[b]), "quiet");
    let mut s: Said = dec(&open(&w.s.body, &r.body).unwrap()).unwrap();
    s.everyone = true;
    let mut z = Ring { body: seal(&w.s.body, &enc(&s)), ..r };
    resign(&mut z, &w.ring, None);
    let o = w.go(&z);
    assert!(w.rang(1, &o) && w.got(1, &o).is_none());
}

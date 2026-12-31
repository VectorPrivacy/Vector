//! To the pusher a stranger is a member and moderator of a Community they made up. What they
//! can make it keep, compute or push must stay small beside what they send.

use super::world::*;
use crate::bell::keys::*;
use crate::bell::matcher::Matcher;
use crate::bell::member;
use crate::bell::wire::*;
use crate::random;

fn weight(m: &Matcher) -> usize {
    enc(m).len()
}

#[test]
fn a_ring_nobody_else_can_use_up() {
    let mut w = World::new(4);
    let b = w.at(1);
    let real = w.say(0, to(&[b]), "please read");
    let said: Said = dec(&open(&w.s.body, &real.body).unwrap()).unwrap();
    assert_ne!(said.id, real.id, "the message's id is public, the ring's isn't");
    let mut m = w.say(2, Whom::default(), "x");
    m.id = said.id;
    resign(&mut m, &w.ring, None);
    w.m.ring(&m, T).unwrap();
    let sent = w.go(&real);
    assert_eq!(w.got(1, &sent).as_deref(), Some("please read"));
    // Her words under a ring of their own.
    let mut again = w.say(2, to(&[b]), "x");
    again.body = real.body.clone();
    resign(&mut again, &w.ring, None);
    let sent = w.go(&again);
    assert_eq!(w.got(1, &sent), None);
}

#[test]
fn a_move_is_kept_only_at_its_honest_size() {
    let mut w = World::new(1);
    let (s, a) = (w.s.clone(), w.a);
    let (to, _) = w.next(&a);
    let good = w.moves(&s, &to, &a, false, |_| true).remove(0);
    let tries: [fn(&mut Move); 6] = [
        |m| m.eph = vec![7; 17_000],
        |m| m.eph = vec![],
        |m| m.keep = Some((0..MOVE_CHUNK + 1).map(|_| (random(), vec![])).collect()),
        |m| m.keep = Some(vec![(random(), vec![0; 20_000])]),
        |m| m.lock = vec![0; 20_000],
        |m| m.cards = vec![0; 20_000],
    ];
    for bend in tries {
        let mut m = good.clone();
        bend(&mut m);
        m.sig = sign(&a, &m.digest());
        assert_eq!(w.m.move_to(m, T), Err(Refusal::Full));
    }
    w.m.move_to(good, T).unwrap();
}

#[test]
fn a_ring_carries_no_more_than_a_push_does() {
    let mut w = World::new(2);
    let mut r = w.say(0, all(), "x");
    r.body = vec![1; 45_000];
    let every = w.every;
    resign(&mut r, &w.ring, Some(&every));
    assert_eq!(w.m.ring(&r, T).err(), Some(Refusal::Full));
    // The longest words still fit.
    let long = "é".repeat(2_000);
    let sent = w.go(&w.say(0, all(), &long));
    assert!(w.got(1, &sent).unwrap().len() > member::MAX_TEXT - 8);
    assert!(sent[0].body().is_ok());
}

#[test]
fn a_flood_of_invented_communities_stays_within_the_budget_and_spares_who_was_there() {
    let budget = 3_000_000;
    let mut w = World::new(20);
    w.m.set_budget(budget);
    let (old, later) = (w.s.clone(), T + 2 * 86_400);
    let mut lives = 0;
    for i in 0..4_000u64 {
        let fake = World::new(0);
        let r = Phone::new().register(&fake.s, later + i / 10);
        let (done, _) = w.m.apply(crate::bell::matcher::Entry::Register(r, later + i / 10));
        done.unwrap();
        lives += 1;
    }
    let (_, phones) = w.m.counts();
    assert!(weight(&w.m) < budget && phones < lives, "{} bytes, {phones} phones", weight(&w.m));
    assert_eq!(w.size(&old), 20);
}

#[test]
fn a_chain_of_addresses_costs_a_move_or_a_ring_little() {
    let mut w = World::new(3);
    let mut at = w.s.clone();
    let a = w.a;
    let before = weight(&w.m);
    let mut sent = 0;
    for i in 0..1_500 {
        w.now = T + i;
        let (next, _) = w.next(&a);
        for m in w.moves(&at, &next, &a, true, |_| true) {
            sent += enc(&m).len();
            w.m.move_to(m, w.now).unwrap();
        }
        at = next;
    }
    assert!(weight(&w.m) - before < 3 * sent);
    assert!(w.m.behind(&[at.addr, w.s.addr]).len() <= 512 + 16);
}

#[test]
fn a_push_address_is_one_host_however_it_is_spelled() {
    use crate::bell::courier::place;
    for same in ["https://victim.example/x", "https://VICTIM.example/y", "https://victim.example:443/z", "https://victim.example:1000/x", "https://victim.example./x"] {
        assert_eq!(place(same).map(|p| (p.host, p.known)), Some(("victim.example".into(), false)), "{same}");
    }
    assert!(place("https://web.push.apple.com/x").unwrap().known && !place("https://web.push.apple.com:1000/x").unwrap().known);
    for bad in ["https://victim.example?1/x", "https://victim.example#1/x", "https://me@victim.example/x", "http://victim.example/x", "https://a\\b/x", "https:///x", "https://./x"] {
        assert_eq!(place(bad), None, "{bad}");
    }
    let mut w = World::new(1);
    for i in 0..300 {
        w.stranger(&format!("https://victim.example?{i}/x"), T);
        w.stranger(&format!("https://{}.example:{}/{i}", if i % 2 == 0 { "Victim" } else { "victim" }, 1_000 + i), T);
    }
    let r = w.say(0, all(), "x");
    assert!(w.go(&r).len() <= 5);
    assert_eq!(w.c.dead().len(), 300);
}

#[test]
fn made_up_hosts_never_keep_a_real_one_out() {
    let mut w = World::new(1);
    for i in 0..5_000 {
        w.stranger(&format!("https://{i}.evil.example/x"), T);
    }
    let r = w.say(0, all(), "x");
    w.go(&r);
    w.join(Phone::at("https://ntfy.example/honest"));
    w.now += 60;
    let r = w.say(0, all(), "real");
    let mut sent = w.go(&r);
    for _ in 0..5 {
        w.now += 1;
        sent.extend(w.c.tick(w.now));
    }
    assert!(w.rang(1, &sent));
}

#[test]
fn many_blocked_lists_are_checked_only_so_far() {
    let mut w = World::with(200, |_, p| p.blocked = (0..400).map(|_| random()).collect());
    let r = w.say(0, all(), "x");
    let sent = w.go(&r);
    assert!((1..200).all(|i| w.rang(i, &sent)));
}

#[test]
fn a_moderator_given_the_role_back_counts_again() {
    let mut w = World::new(4);
    let (a, b, rd) = (w.a, w.b, w.read);
    let both = w.led(&rd, vec![pk(&b), pk(&a)], &b, w.auth.everyone);
    for i in 0..4 {
        w.reg(i, &both, T + 1).unwrap();
    }
    let one = w.demoted();
    w.now = T + 10;
    w.relist(&both, &one, &b, false, vec![]).unwrap();
    assert_eq!(w.tell(&both, &a, vec![w.owner(3)], Some(true)), Err(Refusal::NotMod));
    w.now = T + 1_000;
    w.relist(&one, &both, &b, false, vec![]).unwrap();
    w.tell(&both, &a, vec![w.owner(3)], Some(true)).unwrap();
    assert_eq!(w.size(&both), 3);
    let read = random();
    let next = Scope::new(&w.line, &read, None, &Auth { mover: pk(&a), ..both.auth.clone() });
    w.step(&both, &next, &a, true);
    assert_eq!(w.size(&next), 3);
}

/// Another day's Communities, each with one phone.
fn long_standing(w: &mut World, n: usize) -> Vec<(World, Scope)> {
    (0..n)
        .map(|_| {
            let other = World::new(0);
            let r = Phone::new().register(&other.s, T);
            w.m.register(r, T).unwrap();
            let s = other.s.clone();
            (other, s)
        })
        .collect()
}

fn flood(w: &mut World, n: u64, at: u64) {
    for _ in 0..n {
        let fake = World::new(0);
        let r = Phone::new().register(&fake.s, at);
        let _ = w.m.apply(crate::bell::matcher::Entry::Register(r, at));
    }
}

#[test]
fn goodbyes_from_nobody_leave_no_trace() {
    let mut w = World::new(5);
    let s = w.s.clone();
    let before = weight(&w.m);
    let fake = World::new(0);
    for _ in 0..2_000 {
        let g = Phone::new().leave(&fake.s, T + 5);
        w.m.register(g, T + 5).unwrap();
    }
    assert_eq!(weight(&w.m), before);
    assert_eq!(w.size(&s), 5);

    // One who was here stays gone when what it said before turns up late.
    let mut p = Phone::new();
    let (first, bye) = (p.register(&s, T + 10), p.leave(&s, T + 11));
    w.m.register(first.clone(), T + 12).unwrap();
    w.m.register(first.clone(), T + 12).unwrap();
    w.m.register(bye.clone(), T + 13).unwrap();
    w.m.register(bye, T + 13).unwrap();
    assert_eq!(w.m.register(first, T + 14), Err(Refusal::Stale));
    assert_eq!(w.size(&s), 5);
}

#[test]
fn a_flood_takes_no_community_for_having_changed_its_key_today() {
    let mut w = World::new(0);
    w.m.set_budget(1_500_000);
    let olds = long_standing(&mut w, 30);
    let later = T + 2 * 86_400;
    let mut moved = vec![];
    for (o, s) in &olds {
        let (to, _) = o.next(&o.a);
        w.now = later;
        w.step(s, &to, &o.a, true);
        moved.push(to);
    }
    let there: Vec<usize> = moved.iter().map(|s| w.size(s)).collect();
    flood(&mut w, 4_000, later + 60);
    assert!(weight(&w.m) < 1_500_000);
    assert_eq!(moved.iter().map(|s| w.size(s)).collect::<Vec<_>>(), there);
}

#[test]
fn a_ban_reaches_past_whatever_was_put_in_front() {
    let mut w = World::new(4);
    let (s, a, b) = (w.s.clone(), w.a, w.b);
    // Junk of the banned one's friend, all linked in ahead of where the phones are.
    let both = w.led(&w.read.clone(), vec![pk(&a), pk(&b)], &b, w.auth.everyone);
    let mut n = 0;
    for i in 0..14u8 {
        let near = w.led(&w.read.clone(), vec![pk(&b), [i + 1; 32]], &b, w.auth.everyone);
        for j in 0..5u8 {
            let far = w.led(&w.read.clone(), vec![pk(&b), [i + 1; 32], [j + 100; 32]], &b, w.auth.everyone);
            let r = Phone::new().register(&far, T);
            w.m.register(r, T).unwrap();
            w.relist(&far, &near, &b, false, vec![]).unwrap();
            n += 1;
        }
        w.relist(&near, &both, &b, false, vec![]).unwrap();
    }
    assert_eq!(n, 70);
    w.relist(&s, &both, &b, false, vec![]).unwrap();
    assert_eq!(w.size(&s), 4);
    let read = random();
    let next = Scope::new(&w.line, &read, None, &Auth { mover: pk(&a), ..both.auth.clone() });
    w.now = T + 5;
    w.step(&both, &next, &a, true);
    assert_eq!(w.size(&s), 0, "the old address rings nobody it took along");
}

#[test]
fn one_who_was_taken_off_no_longer_counts_as_behind() {
    let mut w = World::new(3);
    let (a, b, rd) = (w.a, w.b, w.read);
    let both = w.led(&rd, vec![pk(&a), pk(&b)], &b, w.auth.everyone);
    let own = w.led(&rd, vec![pk(&b)], &b, w.auth.everyone);
    for i in 0..3 {
        w.reg(i, &both, T + 1).unwrap();
    }
    w.now = T + 5;
    w.relist(&both, &own, &b, false, vec![]).unwrap();
    assert!(w.m.behind(&[own.addr]).contains(&both.addr));
    let one = w.led(&rd, vec![pk(&a)], &a, w.auth.everyone);
    w.now = T + 10;
    w.relist(&both, &one, &a, false, vec![]).unwrap();
    assert!(!w.m.behind(&[own.addr]).contains(&both.addr));
    assert_eq!((w.size(&own), w.size(&one)), (0, 3));
}

#[test]
fn a_service_is_shared_by_everyone_who_uses_it() {
    let mut w = World::new(0);
    for i in 0..400 {
        w.join(Phone::at(&format!("https://ntfy.example/{i}")));
    }
    let small = World::new(1);
    let r = Phone::at("https://ntfy.example/small").register(&small.s, T);
    w.m.register(r, T).unwrap();
    let big = w.say(0, all(), "x");
    w.go(&big);
    let one = small.say(0, all(), "y");
    let mut sent = w.go(&one);
    for t in 1..=3 {
        sent.extend(w.c.tick(T + t));
    }
    assert!(sent.iter().any(|r| r.end().url.ends_with("/small")), "four seconds in, not two hundred");
}

#[test]
fn old_addresses_shelter_no_flood() {
    let budget = 1_500_000;
    let mut w = World::new(0);
    w.m.set_budget(budget);
    let (olds, fakes) = (long_standing(&mut w, 30), long_standing(&mut w, 10));
    let later = T + 3 * 86_400;
    for i in 0..4_000 {
        let r = Phone::new().register(&fakes[i % 10].1, later);
        let _ = w.m.apply(crate::bell::matcher::Entry::Register(r, later));
    }
    assert!(weight(&w.m) < budget);
    assert!(olds.iter().all(|(_, s)| w.size(s) == 1));

    // The same with moves, each new address behind an old one's name.
    w.now = later;
    let (f, s) = &fakes[0];
    let mut at = s.clone();
    for i in 0..6_000 {
        let to = Scope::new(&f.line, &f.read, None, &Auth { mods: vec![pk(&f.b), pk(&f.a), h("x", &[&u32::to_be_bytes(i)])], mover: pk(&f.a), everyone: pk(&f.every) });
        let m = member::relist(&at, &to, &f.a, false, vec![], later);
        let _ = w.m.apply(crate::bell::matcher::Entry::Move(m, later));
        if i % 16 == 15 {
            at = to;
        }
    }
    assert!(weight(&w.m) < budget);
    assert!(olds.iter().all(|(_, s)| w.size(s) == 1));
}

#[test]
fn a_moderators_flood_of_words_goes_before_anyones_bans() {
    let mut w = World::new(0);
    w.m.set_budget(1_500_000);
    let olds = long_standing(&mut w, 30);
    let later = T + 86_400 * 2;
    for (o, s) in &olds {
        w.m.out(member::out(s, &o.a, vec![random()], Some(true), later), later).unwrap();
    }
    let words = |w: &World| olds.iter().map(|(o, s)| fetch(&w.m, s, &o.a, later)).count();
    let had = words(&w);
    for (o, s) in long_standing(&mut w, 10) {
        for _ in 0..8 {
            let m = member::out(&s, &o.a, (0..500).map(|_| random()).collect(), None, later);
            let _ = w.m.apply(crate::bell::matcher::Entry::Out(m, later));
        }
    }
    assert_eq!(words(&w), had);
    assert!(olds.iter().all(|(_, s)| w.m.words(&s.addr) == 1 && w.size(s) == 1));
}

#[test]
fn a_port_nobody_answers_on_silences_only_itself() {
    let mut w = World::new(0);
    w.join(Phone::at("https://ntfy.example/a"));
    w.join(Phone::at("https://ntfy.example/b"));
    for t in 0..300 {
        w.c.outcome("https://ntfy.example/a", true, T + t);
    }
    let r = w.say(0, all(), "x");
    w.go(&r);
    for t in 0..300 {
        w.c.outcome("https://ntfy.example/b", true, T + t);
    }
    for _ in 0..50 {
        w.c.outcome("https://ntfy.example:81/x", false, T + 300);
        w.c.outcome("https://ntfy.example./x", false, T + 300);
    }
    w.now = T + 301;
    let sent = w.go(&w.say(0, all(), "y"));
    assert!(w.rang(1, &sent) && sent[0].pool == crate::bell::courier::Pool::Proven);

    // Nor is it forgotten for thousands of made-up ones.
    for i in 0..5_000 {
        w.stranger(&format!("https://{i}.evil.example/x"), w.now);
    }
    w.now += 5;
    w.go(&w.say(0, all(), "z"));
    w.now += 5;
    let sent = w.go(&w.say(0, to(&[w.at(1)]), "again"));
    assert_eq!(sent[0].pool, crate::bell::courier::Pool::Proven);
}

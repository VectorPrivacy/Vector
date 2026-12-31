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
    assert!(w.m.behind(&at.addr).len() <= 513);
}

#[test]
fn a_push_address_is_one_host_however_it_is_spelled() {
    use crate::bell::courier::host;
    for same in ["https://victim.example/x", "https://VICTIM.example/y", "https://victim.example:443/z"] {
        assert_eq!(host(same).as_deref(), Some("victim.example:443"), "{same}");
    }
    for bad in ["https://victim.example?1/x", "https://victim.example#1/x", "https://me@victim.example/x", "http://victim.example/x", "https://a\\b/x", "https:///x"] {
        assert_eq!(host(bad), None, "{bad}");
    }
    let mut w = World::new(1);
    for i in 0..300 {
        w.stranger(&format!("https://victim.example?{i}/x"), T);
        w.stranger(&format!("https://{}.example/{i}", if i % 2 == 0 { "Victim" } else { "victim" }), T);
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

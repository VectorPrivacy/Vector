use super::world::*;
use crate::bell::keys::*;
use crate::bell::member::{self, Kept, Saying};
use crate::bell::wire::*;
use crate::bell::Bell;
use crate::{random, webpush};

#[test]
fn one_request_rings_who_it_should_once_each() {
    let mut w = World::with(4, |i, p| {
        if i == 2 {
            p.level = 0
        }
    });
    let b = w.at(1);
    let o = w.go(&w.say(0, to(&[b]), "hey"));
    assert_eq!(o.len(), 2);
    assert_eq!(w.got(1, &o).as_deref(), Some("hey"), "who it names");
    assert_eq!(w.got(2, &o).as_deref(), Some("hey"), "who wants every message");

    let c = w.at(2);
    assert_eq!(w.go(&w.say(0, to(&[c]), "x")).len(), 1, "named and on All Messages rings once");

    let o = w.go(&w.say(0, all(), "all"));
    assert_eq!(o.len(), 3);
    assert_eq!(w.got(3, &o).as_deref(), Some("all"));
    assert!(!w.rang(0, &o), "never the sender's own phone");
}

#[test]
fn every_answer_says_who_needs_a_request() {
    let w = World::with(2, |i, p| p.level = i as u8);
    let q = World::new(2);
    assert_eq!(w.m.board(&[w.s.addr]), (true, true));
    assert_eq!(w.m.board(&[[0; 32]]), (false, false));
    assert_eq!(q.m.board(&[q.s.addr]), (true, false));
}

#[test]
fn everyone_needs_its_own_key() {
    let mut w = World::new(4);
    let mut f = w.say(3, all(), "x");
    resign(&mut f, &w.ring, Some(&w.ring));
    assert!(w.go(&f).is_empty(), "a member without the permission");

    let mine = Auth { everyone: pk(&w.ring), ..Auth::default() };
    let mut f = w.say(3, all(), "x");
    f.auths.insert(0, (mine.hash(), mine.everyone));
    resign(&mut f, &w.ring, Some(&w.ring));
    assert!(w.go(&f).is_empty(), "nor beside an authority they made up");
}

#[test]
fn nobody_can_pose_as_someone_else() {
    let mut w = World::new(4);
    let b = w.at(1);
    let theirs = Card { npub: w.p[0].id(), ..w.p[3].card() };
    let say = Saying { chan: w.chan(), thread: None, whom: to(&[b]), ring: random(), id: random(), at: T, kind: SAID_TEXT, text: "i am them" };
    let f = member::ring(&w.p[3].bell, &theirs, &w.s, &[], &w.ring, &[], say);
    let o = w.go(&f);
    assert!(w.rang(1, &o) && w.got(1, &o).is_none(), "the generic line, not their name");

    // Another member's real card, with words its bell key didn't sign.
    let say = Saying { chan: w.chan(), thread: None, whom: to(&[b]), ring: random(), id: random(), at: T, kind: SAID_TEXT, text: "i am them" };
    let f = member::ring(&w.p[3].bell, &w.p[0].card(), &w.s, &[], &w.ring, &[], say);
    let o = w.go(&f);
    assert!(w.got(1, &o).is_none());
}

#[test]
fn in_use_elsewhere_holds_all_but_mentions() {
    let mut w = World::with(2, |_, p| p.level = 0);
    w.c.hold(w.p[1].end.busy, T + 300, T);
    assert!(w.go(&w.say(0, to(&[]), "x")).is_empty());
    let b = w.at(1);
    assert_eq!(w.go(&w.say(0, to(&[b]), "x")).len(), 1);
    w.c.hold(w.p[1].end.busy, 0, T);
    assert_eq!(w.go(&w.say(0, to(&[]), "x")).len(), 1, "released");
}

#[test]
fn two_accounts_on_one_phone_ring_it_once_for_the_one_called() {
    for held in [true, false] {
        for _ in 0..50 {
            let mut w = World::new(1);
            for level in [0u8, 1] {
                let mut p = Phone::at(&format!("{APPLE}/one"));
                p.prefs.level = level;
                w.join(p);
            }
            if held {
                w.c.hold(w.p[1].end.busy, T + 300, T);
            }
            let b = w.at(2);
            let o = w.go(&w.say(0, to(&[b]), "x"));
            assert_eq!(o.len(), 1);
            assert_eq!(o[0].hand.hint, w.p[2].lines[&w.line].hint);
        }
    }
}

#[test]
fn a_push_opens_with_what_a_closed_phone_holds() {
    let mut w = World::new(2);
    let (a, b) = (w.a, w.at(1));
    let (s2, r2) = w.next(&a);
    let s = w.s.clone();
    w.step(&s, &s2, &a, true);
    for more in [0, 3] {
        let r = w.say_at(0, &s2, &r2, to(&[b]), "hey, ça va?");
        let mut o = w.go(&r).remove(0);
        o.more = more;
        let plain = webpush::decrypt(&w.p[1].ua, &w.p[1].end.auth, &o.body().unwrap()).unwrap();
        let (hint, more_, note) = member::payload(&plain).unwrap();
        let l = &w.p[1].lines[&w.line];
        assert_eq!((hint, more_), (l.hint, more));
        let h = member::read(&w.p[1].bell, &Kept { line: w.line, body: l.body }, more_, &note).unwrap();
        assert_eq!((h.text.as_str(), h.npub, h.chan, h.more), ("hey, ça va?", w.p[0].id(), w.chan(), more));
    }
}

/// `web/bells.js` reads these pushes too (`scripts/test-web-bells.mjs`). WORKER_FIXTURE=1 writes
/// them again, for a format that changed on purpose.
#[test]
fn the_browsers_worker_is_tested_against_what_this_reads() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bell/tests/worker.json");
    if std::env::var_os("WORKER_FIXTURE").is_some() {
        let mut w = World::new(2);
        let (a, b) = (w.a, w.at(1));
        let s = w.s.clone();
        let (hint, body) = (w.p[1].lines[&w.line].hint, w.p[1].lines[&w.line].body);
        let known = w.go(&w.say(0, to(&[b]), "hey, ça va?")).remove(0);
        let (s2, r2) = w.next(&a);
        w.step(&s, &s2, &a, true);
        let wrapped = w.go(&w.say_at(0, &s2, &r2, to(&[b]), "a new key")).remove(0);
        let note = |o: &crate::bell::courier::Ready| {
            let plain = webpush::decrypt(&w.p[1].ua, &w.p[1].end.auth, &o.body().unwrap()).unwrap();
            serde_json::from_slice::<serde_json::Value>(&plain).unwrap()["notification"]["data"].clone()
        };
        let json = serde_json::json!({
            "secret": crate::hex(&w.p[1].bell.secret().secret_bytes()),
            "hint": crate::hex(&hint), "line": crate::hex(&w.line.0), "body": crate::hex(&body), "chan": crate::hex(&w.chan()),
            "npub": crate::hex(&w.p[0].id()),
            "known": note(&known), "wrapped": note(&wrapped),
        });
        std::fs::write(path, serde_json::to_string_pretty(&json).unwrap() + "\n").unwrap();
    }
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let k = |f: &str| -> K { crate::unhex(v[f].as_str().unwrap()).unwrap().try_into().unwrap() };
    let secret = secp256k1::SecretKey::from_byte_array(&k("secret")).unwrap();
    for (which, text) in [("known", "hey, ça va?"), ("wrapped", "a new key")] {
        let message = serde_json::json!({ "notification": { "data": v[which] } }).to_string();
        let (_, more, note) = member::payload(message.as_bytes()).unwrap();
        assert_eq!(note.wrap.is_some(), which == "wrapped");
        let h = member::read_with(&secret, &Kept { line: Line(k("line")), body: k("body") }, more, &note).unwrap();
        assert_eq!((h.text.as_str(), h.npub), (text, k("npub")));
    }
}

#[test]
fn the_longest_message_fits_one_request_and_one_push() {
    let mut w = World::new(2);
    let (a, b) = (w.a, w.at(1));
    let (s2, r2) = w.next(&a);
    let s = w.s.clone();
    w.step(&s, &s2, &a, true);
    let mut names = vec![b];
    names.extend((1..MAX_NAMED).map(|_| random::<16>()));
    let whom = Whom { people: names, roles: (0..8).map(|_| random()).collect(), everyone: true };
    let r = w.say_from(0, &s2, &r2, &[Auth::default(), Auth::default(), Auth::default()], whom, &"é".repeat(1500));
    let pusher = nostr::prelude::Keys::generate();
    let (event, _) = request(&pusher.public_key(), &[Op::Ring(r.clone())]).unwrap();
    let small = request(&pusher.public_key(), &[Op::Ask(member::ask(&w.s, &w.a, true, T))]).unwrap().0;
    assert_eq!(event.content.len(), small.content.len(), "every request looks the same size to a relay");
    let mut o = w.go(&r).remove(0);
    o.more = u32::MAX;
    assert!(o.body().is_ok());
    let text = w.got(1, &[o]).unwrap();
    assert!(text.ends_with('…') && text.len() <= member::MAX_TEXT);
}

#[test]
fn requests_and_answers_cross_the_relay() {
    let mut w = World::new(1);
    let pusher = nostr::prelude::Keys::generate();
    let ops = vec![Op::Register(w.p[0].register(&w.s, T)), Op::Ring(w.say(0, all(), "x")), Op::Busy(Busy { id: random(), until: T })];
    let (event, me) = request(&pusher.public_key(), &ops).unwrap();
    assert_eq!(open_request(&pusher, &event).unwrap(), ops);
    assert!(matches!(crate::Incoming::open(&pusher, &event), Ok(crate::Incoming::Bell(read)) if read == ops));
    // A pusher from before bells takes only version 1.
    assert!(crate::request::Request::open(&pusher, &event).is_err());
    assert!(open_request(&nostr::prelude::Keys::generate(), &event).is_err());

    let said = Answers { now: T, answers: vec![(0, Answer::Done), (1, Answer::Refused(Refusal::Nobody))] };
    let back = answer(&pusher, &event.pubkey, &said).unwrap();
    // Signed by hand, so held to what a relay and an app check.
    back.verify().unwrap();
    assert_eq!(back.tags.len(), 1);
    assert_eq!(open_answer(&me, &pusher.public_key(), &back), Some(said.clone()));
    let forged = answer(&nostr::prelude::Keys::generate(), &event.pubkey, &said).unwrap();
    assert_eq!(open_answer(&me, &pusher.public_key(), &forged), None);
}

#[test]
fn a_card_is_a_nostr_event_any_signer_can_make() {
    use nostr::prelude::*;
    let keys = Keys::generate();
    let bell = Bell::from_secret(random());
    let make = |content: String, d: &str, kind: u16| {
        EventBuilder::new(Kind::Custom(kind), content).tag(Tag::identifier(d)).finalize(&keys).unwrap()
    };
    let card = Card::from_event(&make(Card::content(&bell.public()), CARD_D, CARD_KIND)).unwrap();
    assert!(card.valid());
    assert_eq!((card.npub, card.key()), (keys.public_key().to_bytes(), Some(bell.public())));
    assert!(Card::from_event(&make(Card::content(&bell.public()), "vector/other", CARD_KIND)).is_none());
    assert!(Card::from_event(&make(Card::content(&bell.public()), CARD_D, 1)).is_none());
    assert!(!Card { bell: Bell::from_secret(random()).public().serialize().to_vec(), ..card }.valid());
}

#[test]
fn announcement_channels_ring_readers_and_only_for_posters() {
    let mut w = World::new(3);
    let (read, post) = (random::<32>(), random_secret());
    let line = Line::new(&random(), Some(&random()));
    let a = Scope::new(&line, &read, Some(&public(&post)), &w.auth);
    for i in 0..3 {
        w.reg(i, &a, T).unwrap();
    }
    assert_eq!(w.size(&w.s), 3, "a second line leaves the Community's registration alone");
    let said = |w: &World, i: usize, s: &Scope, k: &secp256k1::SecretKey| {
        let say = Saying { chan: line.channel("news"), thread: None, whom: all(), ring: random(), id: random(), at: T, kind: SAID_TEXT, text: "news" };
        member::ring(&w.p[i].bell, &w.p[i].card(), s, &[], k, &[w.every], say)
    };
    let o = w.go(&said(&w, 0, &a, &Scope::ring_secret(&read, Some(&post))));
    assert_eq!(o.len(), 2);
    assert_eq!(w.p[1].read(&line, o.iter().find(|r| r.end().url == w.p[1].end.url).unwrap()).unwrap().text, "news");
    let r = said(&w, 1, &a, &Scope::ring_secret(&read, None));
    assert_eq!(w.m.ring(&r, T).err(), Some(Refusal::MayNotPost));

    // Someone loses the right to post there: one small request, and readers' closed phones still ring.
    let post2 = random_secret();
    let a2 = Scope::new(&line, &read, Some(&public(&post2)), &w.auth);
    let by = w.a;
    w.relist(&a, &a2, &by, true, vec![]).unwrap();
    assert!(w.go(&said(&w, 0, &a, &Scope::ring_secret(&read, Some(&post)))).is_empty());
    let o = w.go(&said(&w, 0, &a2, &Scope::ring_secret(&read, Some(&post2))));
    assert_eq!(o.len(), 2);
}

#[test]
fn one_community_everyone_key_works_on_every_line_of_it() {
    let key = random_secret();
    let (l1, l2) = (Line::new(&random(), None), Line::new(&random(), None));
    assert_eq!(pk(&l1.everyone_secret(&key)), l1.everyone(&public(&key)));
    assert_ne!(l1.everyone(&public(&key)), l2.everyone(&public(&key)), "and matches on none of them");
    let bell = Bell::from_secret(random());
    assert_eq!(pk(&bell.moderator(&l1)), l1.moderator(&bell.public()));
    assert_eq!(public(&bell.owner(&l1)), l1.owner(&bell.public()));
    assert_ne!(bell.moderator(&l1), bell.owner(&l1));
}

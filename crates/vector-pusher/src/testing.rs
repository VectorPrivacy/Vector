use std::path::PathBuf;

use vector_push::bell::keys::*;
use vector_push::bell::member::{self, Saying};
use vector_push::bell::wire::*;

pub const T: u64 = 1_800_000_000;

pub fn tempdir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vector-pusher-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// One line with a moderator, and accounts numbered from 0.
pub struct TestLine {
    pub scope: Scope,
    pub moderator: secp256k1::SecretKey,
    read: K,
    everyone: secp256k1::SecretKey,
}

fn pk(k: &secp256k1::SecretKey) -> K {
    x_only(&public(k))
}

impl TestLine {
    pub fn new() -> Self {
        let (read, moderator, everyone) = (random_secret().secret_bytes(), random_secret(), random_secret());
        let auth = Auth { mods: vec![pk(&moderator)], mover: pk(&moderator), everyone: pk(&everyone) };
        TestLine { scope: Scope::new(&Line(random_secret().secret_bytes()), &read, None, &auth), moderator, read, everyone }
    }

    fn account(i: u32) -> (Bell, Card) {
        let seed = |what: &str| h(what, &[&i.to_be_bytes()]);
        let (npub, bell) = (to_secret(seed("npub")), Bell::from_secret(seed("bell")));
        let mut card = Card { npub: pk(&npub), bell: bell.public().serialize().to_vec(), at: T, sig: vec![] };
        card.sig = sign(&npub, &card.id());
        (bell, card)
    }

    pub fn register(&self, i: u32) -> Register {
        let (bell, card) = Self::account(i);
        let me = self.scope.line.person(&card.npub);
        let prefs = Prefs {
            me,
            level: 1,
            mute: 0,
            everyone: true,
            role_pings: true,
            channels: vec![],
            hidden: vec![],
            roles: vec![],
            threads: vec![],
            blocked: vec![me],
            hint: cut(&h("hint", &[&me])),
            end: Endpoint { url: format!("https://web.push.apple.com/{i}"), ..Default::default() },
        };
        member::register(&bell, &card, &self.scope, &prefs, cut(&h("dev", &[&self.read, &me])), T * 1000, false)
    }

    pub fn everyone(&self, from: u32, now: u64) -> Ring {
        let (bell, card) = Self::account(from);
        let say = Saying {
            chan: [1; 8],
            thread: None,
            whom: Whom { everyone: true, ..Default::default() },
            ring: cut(&random_secret().secret_bytes()),
            id: cut(&random_secret().secret_bytes()),
            at: now,
            kind: SAID_TEXT,
            text: "hey",
        };
        member::ring(&bell, &card, &self.scope, &[], &Scope::ring_secret(&self.read, None), &[self.everyone], say)
    }
}

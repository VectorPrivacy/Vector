//! Holding a phone's DM pushes while its owner reads at a computer.
//!
//! Each phone keeps a hold id and a label key of its own, and tells only its account's other
//! devices, in a [`Record`] nobody else writes. Every ticket it mints carries the hold id and
//! [`who`] sealed to the pusher. A computer in use asks the pusher to keep that phone's pushes
//! for a moment ([`Lease`]), and says which it has seen read, so those are thrown away.

use hmac::{Hmac, Mac};
use nostr::prelude::{Event, PublicKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Error, Result};

/// Records are the account's own kind 30078, found by this hashtag.
pub const RECORD_HASHTAG: &str = "vector-desk";
const RECORD_D_PREFIX: &str = "vector/desk/";

/// One phone, as its account's devices know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub v: u8,
    /// Hold id, 32 hex.
    pub h: String,
    /// Label key, 64 hex. Never sent to the pusher.
    pub k: String,
    /// False once the phone turned notifications off.
    pub on: bool,
    /// Unix day it was last said.
    pub at: u64,
}

impl Record {
    pub fn valid(&self) -> bool {
        self.v == 1 && is_hex(&self.h, 32) && is_hex(&self.k, 64)
    }

    /// One address per phone, so two phones never overwrite each other.
    pub fn d_tag(&self) -> String {
        format!("{RECORD_D_PREFIX}{}", &digest(b"vector-desk/record", self.h.as_bytes())[..16])
    }
}

pub fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn digest(label: &[u8], input: &[u8]) -> String {
    let mut s = Sha256::new();
    s.update(label);
    s.update([0]);
    s.update(input);
    crate::hex(&s.finalize()[..16])
}

/// What the pusher calls one contact of one phone: it can't tell which contact without `k`.
pub fn who(k: &str, npub: &str) -> Result<String> {
    let k = crate::unhex(k)?;
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(&k).map_err(|_| Error::Key("bad label key"))?;
    m.update(npub.as_bytes());
    Ok(crate::hex(&m.finalize().into_bytes()[..16]))
}

/// Names one message to the pusher without its id.
pub fn seen_tag(msg: &str) -> String {
    digest(b"vector-desk/seen", msg.as_bytes())
}

/// A computer's word to the pusher: hold these phones until then, and drop what was read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    pub v: u8,
    pub desk: Vec<Phone>,
    /// Which computer is speaking: one letting go leaves another's hold standing.
    pub c: String,
    /// Orders one computer's words (unix ms), as relays may not.
    pub s: u64,
    /// Filler to a push request's size.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub p: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phone {
    pub h: String,
    /// Unix seconds to hold until; 0 lets go.
    pub u: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub r: Vec<Read>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Read {
    pub w: String,
    /// [`seen_tag`] of the message.
    pub i: String,
    /// The message's send time, unix seconds: how one from an app that names none is matched.
    pub t: u64,
}

/// Reads one [`Lease`] carries, across all its phones, and still fits the shared message size.
pub const READS_PER_LEASE: usize = 40;
/// Phones one account's computer holds at once.
pub const PHONES_MOST: usize = 8;

impl Lease {
    pub fn event(&self, pusher: &PublicKey) -> Result<Event> {
        crate::request::seal_padded(pusher, self, |p, filler| p.p = filler)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Incoming;
    use nostr::prelude::Keys;

    #[test]
    fn a_full_lease_looks_like_a_push_to_the_relay() {
        let pusher = Keys::generate();
        let read = Read { w: "a".repeat(32), i: "b".repeat(32), t: 1_900_000_000 };
        let mut desk: Vec<Phone> = (0..PHONES_MOST).map(|_| Phone { h: "c".repeat(32), u: 1_900_000_000, r: vec![] }).collect();
        desk[0].r = vec![read; READS_PER_LEASE];
        let lease = Lease { v: 1, desk, c: "d".repeat(16), s: 1_900_000_000_000, p: String::new() };
        let ev = lease.event(&pusher.public_key()).unwrap();
        let ctl = crate::Control::new(vec![]).event(&pusher.public_key()).unwrap();
        assert_eq!(ev.content.len(), ctl.content.len(), "same NIP-44 bucket");
        match Incoming::open(&pusher, &ev).unwrap() {
            Incoming::Lease(got) => assert_eq!((got.desk, got.c, got.s), (lease.desk, lease.c, lease.s)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn labels_need_the_phones_key() {
        let npub = "npub1example";
        let a = who(&"11".repeat(32), npub).unwrap();
        assert_eq!(a, who(&"11".repeat(32), npub).unwrap());
        assert_ne!(a, who(&"22".repeat(32), npub).unwrap());
        assert!(is_hex(&a, 32));
        let r = Record { v: 1, h: "0a".repeat(16), k: "11".repeat(32), on: true, at: 1 };
        assert!(r.valid());
        assert_ne!(r.d_tag(), Record { h: "0b".repeat(16), ..r.clone() }.d_tag());
        assert!(!Record { h: "zz".repeat(16), ..r }.valid());
    }
}

//! Opening many phones' settings under one lock. The key is set up once for a ring, and who a
//! phone belongs to can be read without opening the rest.

use aes::cipher::{BlockCipherEncrypt, KeyInit};
use ring::aead::{self, Aad, LessSafeKey, Nonce, UnboundKey};
use zeroize::Zeroize;

use super::keys::{Id, K};
use super::wire::Prefs;

/// Where [`Prefs::me`] sits in what was sealed: after the padding's version and length.
const ME: std::ops::Range<usize> = 5..21;
const NONCE: usize = 12;
const TAG: usize = 16;

pub(super) struct Opener {
    lock: K,
    gcm: LessSafeKey,
    block: aes::Aes256,
    /// Where each phone's settings are opened, one after another.
    plain: Vec<u8>,
}

impl Opener {
    pub fn new(lock: K) -> Opener {
        let gcm = LessSafeKey::new(UnboundKey::new(&aead::AES_256_GCM, &lock).expect("32 bytes"));
        Opener { lock, gcm, block: aes::Aes256::new(&lock.into()), plain: vec![] }
    }

    pub fn is_for(&self, lock: &K) -> bool {
        self.lock == *lock
    }

    /// Whose settings these are, before anything vouches for them: enough to pass by a phone a
    /// message doesn't name, never to ring one.
    pub fn me(&self, sealed: &[u8]) -> Option<Id> {
        let nonce: [u8; NONCE] = sealed.get(..NONCE)?.try_into().ok()?;
        let body = sealed.get(NONCE..sealed.len().checked_sub(TAG)?)?;
        let ct = body.get(..32)?;
        let mut out = [0u8; 32];
        for (i, half) in out.chunks_exact_mut(16).enumerate() {
            let mut block = [0u8; 16];
            block[..NONCE].copy_from_slice(&nonce);
            // GCM's first block of message is counter 2.
            block[NONCE..].copy_from_slice(&(i as u32 + 2).to_be_bytes());
            let mut block = block.into();
            self.block.encrypt_block(&mut block);
            for (o, (k, c)) in half.iter_mut().zip(block.iter().zip(&ct[16 * i..])) {
                *o = k ^ c;
            }
        }
        out[ME].try_into().ok()
    }

    pub fn open(&mut self, sealed: &[u8]) -> Option<Prefs> {
        let nonce: [u8; NONCE] = sealed.get(..NONCE)?.try_into().ok()?;
        self.plain.clear();
        self.plain.extend_from_slice(&sealed[NONCE..]);
        let plain = self.gcm.open_in_place(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut self.plain).ok()?;
        Prefs::read_padded(plain)
    }
}

impl Drop for Opener {
    fn drop(&mut self) {
        self.plain.zeroize();
        self.lock.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bell::wire::Endpoint;

    fn prefs(me: Id, extra: usize) -> Prefs {
        Prefs {
            me,
            level: 1,
            mute: 0,
            everyone: true,
            role_pings: true,
            channels: vec![],
            hidden: vec![[3; 8]; extra],
            roles: vec![],
            threads: vec![],
            blocked: vec![],
            hint: [4; 8],
            end: Endpoint { url: "https://web.push.apple.com/x".into(), ..Default::default() },
        }
    }

    #[test]
    fn it_opens_what_a_phone_seals() {
        let mut opener = Opener::new([7; 32]);
        for extra in [0, 1, 70, 300] {
            let me: Id = crate::random();
            let sealed = prefs(me, extra).seal(&[7; 32]);
            assert_eq!(opener.me(&sealed), Some(me));
            assert_eq!(opener.open(&sealed), Some(prefs(me, extra)));
            assert_eq!(opener.open(&sealed), Prefs::open(&[7; 32], &sealed));
            let mut touched = sealed.clone();
            *touched.last_mut().unwrap() ^= 1;
            assert_eq!(opener.open(&touched), None, "nothing unvouched for is opened");
            assert_eq!(Opener::new([8; 32]).open(&sealed), None);
            assert_ne!(Opener::new([8; 32]).me(&sealed), Some(me));
        }
        for junk in [&[][..], &[0; 11], &[0; 12], &[0; 28], &[0; 59]] {
            assert_eq!(opener.me(junk), None);
            assert_eq!(opener.open(junk), None);
        }
    }
}

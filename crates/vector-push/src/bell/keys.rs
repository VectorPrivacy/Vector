//! One curve (secp256k1), one hash and one cipher: a browser's worker opens a push with these.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use secp256k1::{schnorr::Signature, All, Keypair, PublicKey, Scalar, Secp256k1, SecretKey, XOnlyPublicKey};
use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};

static SECP: std::sync::LazyLock<Secp256k1<All>> = std::sync::LazyLock::new(Secp256k1::new);

pub type K = [u8; 32];
pub type Id = [u8; 16];
pub type Tag = [u8; 8];
pub type Bytes = Vec<u8>;

/// A labelled hash of length-prefixed parts, so no two inputs read as the same bytes.
pub fn h(label: &str, parts: &[&[u8]]) -> K {
    let mut s = Sha256::new();
    s.update((label.len() as u32).to_be_bytes());
    s.update(label);
    for p in parts {
        s.update((p.len() as u32).to_be_bytes());
        s.update(p);
    }
    s.finalize().into()
}

pub fn cut<const N: usize>(k: &K) -> [u8; N] {
    std::array::from_fn(|i| k[i])
}

/// A hash as a secret key: hashed again on the ~2^-128 chance it lies outside the group.
pub fn to_secret(mut b: K) -> SecretKey {
    loop {
        if let Ok(k) = SecretKey::from_byte_array(&b) {
            return k;
        }
        b = h("again", &[&b]);
    }
}

fn to_scalar(mut b: K) -> Scalar {
    loop {
        if let Ok(k) = Scalar::from_be_bytes(b) {
            return k;
        }
        b = h("again", &[&b]);
    }
}

pub fn random_secret() -> SecretKey {
    to_secret(crate::random())
}

pub fn public(s: &SecretKey) -> PublicKey {
    s.public_key(&SECP)
}

pub fn x_only(p: &PublicKey) -> K {
    p.x_only_public_key().0.serialize()
}

/// `p + t·G`. Only an adversary who already knows a discrete log makes it the point at infinity.
pub fn tweak_public(p: &PublicKey, t: &K) -> PublicKey {
    p.add_exp_tweak(&SECP, &to_scalar(*t)).unwrap_or(*p)
}

/// The secret of [`tweak_public`].
pub fn tweak_secret(s: &SecretKey, t: &K) -> SecretKey {
    s.add_tweak(&to_scalar(*t)).unwrap_or(*s)
}

pub fn shared(s: &SecretKey, p: &PublicKey) -> K {
    secp256k1::ecdh::SharedSecret::new(p, s).secret_bytes()
}

pub fn sign(s: &SecretKey, m: &K) -> Bytes {
    SECP.sign_schnorr_with_aux_rand(m, &Keypair::from_secret_key(&SECP, s), &crate::random()).to_byte_array().to_vec()
}

pub fn verify(p: &K, m: &K, sig: &[u8]) -> bool {
    let (Ok(p), Ok(s)) = (XOnlyPublicKey::from_byte_array(p), <[u8; 64]>::try_from(sig)) else { return false };
    SECP.verify_schnorr(&Signature::from_byte_array(s), m, &p).is_ok()
}

/// AES-256-GCM, the random nonce in front.
pub fn seal(k: &K, plain: &[u8]) -> Bytes {
    let n: [u8; 12] = crate::random();
    let mut out = n.to_vec();
    out.extend(Aes256Gcm::new(&(*k).into()).encrypt(&Nonce::from(n), plain).expect("AES-GCM takes any message this short"));
    out
}

pub fn open(k: &K, sealed: &[u8]) -> Option<Bytes> {
    let n: [u8; 12] = sealed.get(..12)?.try_into().ok()?;
    Aes256Gcm::new(&(*k).into()).decrypt(&Nonce::from(n), &sealed[12..]).ok()
}

pub fn enc<T: Serialize + ?Sized>(v: &T) -> Bytes {
    postcard::to_stdvec(v).expect("plain data always encodes")
}

pub fn dec<T: DeserializeOwned>(b: &[u8]) -> Option<T> {
    postcard::from_bytes(b).ok()
}

/// A Community, or a Channel read or written with keys of its own, for as long as it lives. Its
/// members know it; the pusher never does.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Line(pub K);

impl Line {
    /// `channel` is `None` for the Community itself.
    pub fn new(community: &K, channel: Option<&K>) -> Line {
        Line(h("vector/bell/line", &[community, channel.map_or(&[][..], |c| c)]))
    }

    pub fn channel(&self, id: &str) -> Tag {
        cut(&h("chan", &[&self.0, id.as_bytes()]))
    }

    pub fn role(&self, id: &str) -> Tag {
        cut(&h("role", &[&self.0, id.as_bytes()]))
    }

    pub fn thread(&self, root: &str) -> Tag {
        cut(&h("thread", &[&self.0, root.as_bytes()]))
    }

    /// How this line names an account, to itself.
    pub fn person(&self, npub: &K) -> Id {
        cut(&h("person", &[&self.0, npub]))
    }

    fn blind(&self, what: &str, bell: &PublicKey) -> K {
        h(what, &[&self.0, &bell.serialize()])
    }

    /// Who a registration belongs to: the account's bell key, blinded per line, so two lines'
    /// can't be matched.
    pub fn owner(&self, bell: &PublicKey) -> PublicKey {
        tweak_public(bell, &self.blind("owner", bell))
    }

    /// The key an account moderates this line with.
    pub fn moderator(&self, bell: &PublicKey) -> K {
        x_only(&tweak_public(bell, &self.blind("mod", bell)))
    }

    /// The public key @everyone is signed with here, from the Community's one.
    pub fn everyone(&self, key: &PublicKey) -> K {
        x_only(&tweak_public(key, &self.blind("everyone", key)))
    }

    pub fn everyone_secret(&self, key: &SecretKey) -> SecretKey {
        tweak_secret(key, &self.blind("everyone", &public(key)))
    }
}

/// The one key an account registers with, on all its devices. Its npub signs it once
/// ([`wire::Card`](super::wire::Card)); nothing here touches the npub's own key.
#[derive(Clone)]
pub struct Bell(zeroize::Zeroizing<K>);

impl Bell {
    pub fn from_secret(b: K) -> Bell {
        Bell(zeroize::Zeroizing::new(to_secret(b).secret_bytes()))
    }

    pub fn secret(&self) -> SecretKey {
        to_secret(*self.0)
    }

    pub fn public(&self) -> PublicKey {
        public(&self.secret())
    }

    pub fn owner(&self, line: &Line) -> SecretKey {
        tweak_secret(&self.secret(), &line.blind("owner", &self.public()))
    }

    pub fn moderator(&self, line: &Line) -> SecretKey {
        tweak_secret(&self.secret(), &line.blind("mod", &self.public()))
    }

    /// Names this account's phones to the pusher, so another of its devices can hold them.
    pub fn busy(&self) -> Id {
        cut(&h("busy", &[&self.0[..]]))
    }
}

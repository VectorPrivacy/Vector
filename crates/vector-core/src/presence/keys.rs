//! Presence keys: one random root per account, an audience seed per (audience, generation), and
//! from each seed a signing secret only the owner holds plus a view key every grantee holds.
//!
//! Per UTC day `e` a viewer derives the publisher's signing pubkey `P_e = X + H(c, e)·G`
//! (BIP32-style public derivation) and the content key `K_e = HKDF(s, "vector/presence", e)`.
//! Nothing here touches the nsec.

use hkdf::Hkdf;
use nostr_sdk::prelude::nip44::v2::ConversationKey;
use nostr_sdk::prelude::*;
use secp256k1::Scalar;
use sha2::{Digest, Sha256};

static SECP: std::sync::LazyLock<secp256k1::Secp256k1<secp256k1::All>> = std::sync::LazyLock::new(secp256k1::Secp256k1::new);

pub const DAY_SECS: u64 = 86_400;
/// Publishers switch day keys up to this long after 00:00 UTC; viewers watch both days meanwhile.
pub const ROLLOVER_SECS: u64 = 600;

fn hkdf(ikm: &[u8], info: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(Some(b"vector/presence/v1"), ikm)
        .expand(info, &mut out)
        .expect("32 bytes is a valid HKDF-SHA256 length");
    out
}

fn sha(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u32).to_be_bytes());
        h.update(p);
    }
    h.finalize().into()
}

/// A 32-byte hash reduced into a valid scalar or secret key: rehash on the ~2^-128 overflow.
fn to_secret(mut bytes: [u8; 32]) -> secp256k1::SecretKey {
    loop {
        if let Ok(sk) = secp256k1::SecretKey::from_byte_array(&bytes) {
            return sk;
        }
        bytes = sha(&[b"rehash", &bytes]);
    }
}

fn to_scalar(mut bytes: [u8; 32]) -> Scalar {
    loop {
        if let Ok(s) = Scalar::from_be_bytes(bytes) {
            return s;
        }
        bytes = sha(&[b"rehash", &bytes]);
    }
}

/// The UTC day number of `secs`.
pub fn day_of(secs: u64) -> u64 {
    secs / DAY_SECS
}

/// Who an audience seed is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Audience {
    /// Accepted contacts, granted by DM.
    Contacts,
    /// Communities shown in full, granted by a card in each.
    Communities,
    /// Communities that see the status dot only.
    Dot,
    /// Communities shown in full that hold someone this account hides from: the key travels
    /// wrapped per member on restricted cards, never on a shared card.
    Restricted,
    /// The dot-only counterpart of [`Audience::Restricted`].
    RestrictedDot,
}

impl Audience {
    pub const ALL: [Audience; 5] =
        [Audience::Contacts, Audience::Communities, Audience::Dot, Audience::Restricted, Audience::RestrictedDot];

    pub fn as_str(self) -> &'static str {
        match self {
            Audience::Contacts => "contacts",
            Audience::Communities => "communities",
            Audience::Dot => "dot",
            Audience::Restricted => "restricted",
            Audience::RestrictedDot => "restricted-dot",
        }
    }

    /// Sees the status dot and nothing else.
    pub fn is_dot(self) -> bool {
        matches!(self, Audience::Dot | Audience::RestrictedDot)
    }

    pub fn is_restricted(self) -> bool {
        matches!(self, Audience::Restricted | Audience::RestrictedDot)
    }

    /// The Community audience for a Show level, shared or restricted.
    pub fn for_community(dot: bool, restricted: bool) -> Audience {
        match (dot, restricted) {
            (false, false) => Audience::Communities,
            (true, false) => Audience::Dot,
            (false, true) => Audience::Restricted,
            (true, true) => Audience::RestrictedDot,
        }
    }

    pub fn parse(s: &str) -> Option<Audience> {
        Audience::ALL.into_iter().find(|a| a.as_str() == s)
    }
}

/// The account's presence root: random, synced to the account's devices only.
#[derive(Clone, zeroize::ZeroizeOnDrop)]
pub struct Root([u8; 32]);

impl Root {
    pub fn generate() -> Root {
        let mut b = [0u8; 32];
        rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
        Root(b)
    }

    pub fn from_bytes(b: [u8; 32]) -> Root {
        Root(b)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Two devices that bump the same generation land on the same seed.
    pub fn seed(&self, audience: Audience, generation: u32) -> Seed {
        let info = format!("seed/{}/{generation}", audience.as_str());
        Seed(hkdf(&self.0, info.as_bytes()))
    }

    /// The seed this account's own devices publish their claims under. Never granted, so it
    /// never needs a new generation.
    pub fn own_seed(&self) -> Seed {
        Seed(hkdf(&self.0, b"seed/own"))
    }
}

/// One audience's seed at one generation. Held by the owner and by delegates only.
#[derive(Clone, zeroize::ZeroizeOnDrop)]
pub struct Seed(pub(crate) [u8; 32]);

impl Seed {
    pub fn from_bytes(b: [u8; 32]) -> Seed {
        Seed(b)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    fn secret(&self) -> secp256k1::SecretKey {
        to_secret(hkdf(&self.0, b"x"))
    }

    /// What a grantee receives: enough to find and read, never to sign.
    pub fn view(&self) -> ViewKey {
        let x = self.secret();
        ViewKey {
            point: secp256k1::PublicKey::from_secret_key(&SECP, &x),
            view: hkdf(&self.0, b"view"),
        }
    }

    /// The signing keys for day `day`: `x + H(c, day)`.
    pub fn day_keys(&self, day: u64) -> Keys {
        let view = self.view();
        let x = self.secret();
        let xe = x.add_tweak(&view.tweak(day)).expect("tweak of a hash never cancels the key");
        Keys::new(SecretKey::from(xe))
    }

    /// A stable signing key for an addressable event of this seed, such as a Community card.
    pub fn sub_keys(&self, label: &str) -> Keys {
        Keys::new(SecretKey::from(to_secret(hkdf(&self.0, format!("sub/{label}").as_bytes()))))
    }

    /// When this seed's publisher moves to the next day's key: 00:00 UTC plus a per-seed jitter, so
    /// every device on Earth doesn't switch in the same second.
    pub fn publish_day(&self, now_secs: u64) -> u64 {
        let view = self.view();
        let jitter = u64::from_be_bytes(sha(&[&view.point.serialize()])[..8].try_into().unwrap()) % ROLLOVER_SECS;
        day_of(now_secs.saturating_sub(jitter))
    }
}

/// A grantee's key: the public point `X` and the view secret `v`, from which the chain code
/// `c` and read seed `s` derive.
#[derive(Clone, PartialEq, Eq)]
pub struct ViewKey {
    pub point: secp256k1::PublicKey,
    pub view: [u8; 32],
}

impl std::fmt::Debug for ViewKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ViewKey({})", self.id())
    }
}

impl ViewKey {
    fn chain(&self) -> [u8; 32] {
        hkdf(&self.view, b"c")
    }

    fn read(&self) -> [u8; 32] {
        hkdf(&self.view, b"s")
    }

    fn tweak(&self, day: u64) -> Scalar {
        to_scalar(sha(&[&self.chain(), &day.to_be_bytes()]))
    }

    /// `P_e`: the author every event of day `day` carries.
    pub fn pubkey(&self, day: u64) -> PublicKey {
        let p = self
            .point
            .add_exp_tweak(&SECP, &self.tweak(day))
            .expect("tweak of a hash never cancels the point");
        PublicKey::from(p.x_only_public_key().0)
    }

    /// `K_e`: the NIP-44 conversation key day `day`'s content is sealed under.
    pub fn content_key(&self, day: u64) -> ConversationKey {
        let info = format!("vector/presence/{day}");
        ConversationKey::new(hkdf(&self.read(), info.as_bytes()))
    }

    /// A short public name for this key, used to tag its re-seed envelope.
    pub fn id(&self) -> String {
        let h = sha(&[b"id", &self.point.serialize(), &self.view]);
        crate::simd::hex::bytes_to_hex_string(&h[..16])
    }

    /// `H(id, e)`: how a scoped detail (a channel, an app instance) is named, so only someone
    /// who already knows `id` can recognise it.
    pub fn scoped(&self, id: &str, day: u64) -> String {
        let h = sha(&[b"scoped", &self.view, id.as_bytes(), &day.to_be_bytes()]);
        crate::simd::hex::bytes_to_hex_string(&h[..12])
    }

    /// 65 bytes: compressed `X`, then `v`.
    pub fn to_bytes(&self) -> [u8; 65] {
        let mut out = [0u8; 65];
        out[..33].copy_from_slice(&self.point.serialize());
        out[33..].copy_from_slice(&self.view);
        out
    }

    pub fn from_bytes(b: &[u8]) -> Option<ViewKey> {
        if b.len() != 65 {
            return None;
        }
        Some(ViewKey {
            point: secp256k1::PublicKey::from_slice(&b[..33]).ok()?,
            view: b[33..].try_into().ok()?,
        })
    }

    pub fn to_hex(&self) -> String {
        crate::simd::hex::bytes_to_hex_string(&self.to_bytes())
    }

    pub fn from_hex(s: &str) -> Option<ViewKey> {
        ViewKey::from_bytes(&unhex(s)?)
    }
}

pub(crate) fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// The days a viewer must watch at `now_secs`: today, plus yesterday during the rollover window.
pub fn watch_days(now_secs: u64) -> smallvec_days::Days {
    let day = day_of(now_secs);
    if now_secs % DAY_SECS < ROLLOVER_SECS + 60 && day > 0 {
        smallvec_days::Days::two(day - 1, day)
    } else if DAY_SECS - now_secs % DAY_SECS < 60 {
        smallvec_days::Days::two(day, day + 1)
    } else {
        smallvec_days::Days::one(day)
    }
}

pub mod smallvec_days {
    /// One or two day numbers, without an allocation.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Days([u64; 2], usize);

    impl Days {
        pub fn one(a: u64) -> Days {
            Days([a, a], 1)
        }
        pub fn two(a: u64, b: u64) -> Days {
            Days([a, b], 2)
        }
        pub fn iter(&self) -> impl Iterator<Item = u64> + '_ {
            self.0[..self.1].iter().copied()
        }
    }
}

/// The NIP-44 conversation key between a local secret and a peer, for re-seed entries.
pub fn conversation_key(secret: &SecretKey, peer: &PublicKey) -> Option<ConversationKey> {
    ConversationKey::derive(secret, peer).ok()
}

/// A re-seed entry's index and sealing key under one conversation key and generation.
/// An entry's index, key and nonce. The key and nonce also bind the old view key, so two roots
/// reaching the same generation never seal under one key and nonce.
pub fn reseed_entry_keys(ck: &ConversationKey, generation: u32, old: &ViewKey) -> ([u8; 8], [u8; 32], [u8; 12]) {
    let g = generation.to_be_bytes();
    let old = old.to_bytes();
    let idx = sha(&[b"reseed-idx", ck.as_bytes(), &g]);
    let key = sha(&[b"reseed-key", ck.as_bytes(), &g, &old]);
    let nonce = sha(&[b"reseed-nonce", ck.as_bytes(), &g, &old]);
    (idx[..8].try_into().unwrap(), key, nonce[..12].try_into().unwrap())
}

/// A Community card's index tag `H(epoch_key, member)` and its content key.
pub fn card_tag(epoch_key: &[u8; 32], member: &PublicKey) -> String {
    let h = sha(&[b"card-z", epoch_key, &member.to_bytes()]);
    crate::simd::hex::bytes_to_hex_string(&h[..16])
}

pub fn card_key(epoch_key: &[u8; 32]) -> ConversationKey {
    ConversationKey::new(hkdf(epoch_key, b"card"))
}

/// Bucket counts a restricted card may use; a viewer asks for its bucket under each at once.
pub const RCARD_BUCKETS: [u32; 5] = [1, 4, 16, 64, 256];

/// Which of `buckets` holds `viewer`'s entry on `member`'s restricted card.
pub fn rcard_bucket(epoch_key: &[u8; 32], member: &PublicKey, viewer: &PublicKey, buckets: u32) -> u32 {
    let h = sha(&[b"rcard-bucket", epoch_key, &member.to_bytes(), &viewer.to_bytes()]);
    (u64::from_be_bytes(h[..8].try_into().unwrap()) % u64::from(buckets.max(1))) as u32
}

/// A restricted card bucket's index tag `H(epoch_key, member, buckets, bucket)`.
pub fn rcard_tag(epoch_key: &[u8; 32], member: &PublicKey, buckets: u32, bucket: u32) -> String {
    let h = sha(&[b"rcard-z", epoch_key, &member.to_bytes(), &buckets.to_be_bytes(), &bucket.to_be_bytes()]);
    crate::simd::hex::bytes_to_hex_string(&h[..16])
}

/// A restricted card entry's index, key and nonce. `salt` is fresh per posted bucket, so no
/// key and nonce ever seal two different view keys.
pub fn rcard_entry_keys(ck: &ConversationKey, cid: &str, generation: u32, salt: &[u8; 16]) -> ([u8; 8], [u8; 32], [u8; 12]) {
    let g = generation.to_be_bytes();
    let idx = sha(&[b"rcard-idx", ck.as_bytes(), cid.as_bytes(), &g, salt]);
    let key = sha(&[b"rcard-key", ck.as_bytes(), cid.as_bytes(), &g, salt]);
    let nonce = sha(&[b"rcard-nonce", ck.as_bytes(), cid.as_bytes(), &g, salt]);
    (idx[..8].try_into().unwrap(), key, nonce[..12].try_into().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewers_derive_the_publishers_day_key() {
        let root = Root::generate();
        let seed = root.seed(Audience::Contacts, 3);
        let view = seed.view();
        for day in [0u64, 20_430, 20_431, u32::MAX as u64] {
            assert_eq!(seed.day_keys(day).public_key(), view.pubkey(day));
        }
        assert_ne!(view.pubkey(1), view.pubkey(2), "a fresh key every day");
    }

    #[test]
    fn seeds_converge_per_generation_and_differ_across() {
        let root = Root::from_bytes([7; 32]);
        assert_eq!(root.seed(Audience::Contacts, 1).as_bytes(), root.seed(Audience::Contacts, 1).as_bytes());
        assert_ne!(root.seed(Audience::Contacts, 1).as_bytes(), root.seed(Audience::Contacts, 2).as_bytes());
        assert_ne!(root.seed(Audience::Contacts, 1).as_bytes(), root.seed(Audience::Communities, 1).as_bytes());
    }

    #[test]
    fn view_key_round_trips_and_content_keys_rotate() {
        let view = Root::generate().seed(Audience::Dot, 0).view();
        assert_eq!(ViewKey::from_hex(&view.to_hex()), Some(view.clone()));
        assert_ne!(view.content_key(1).as_bytes(), view.content_key(2).as_bytes());
        assert_eq!(view.scoped("chan", 4), view.scoped("chan", 4));
        assert_ne!(view.scoped("chan", 4), view.scoped("chan", 5));
    }

    #[test]
    fn the_rollover_window_watches_both_days() {
        let midnight = 20_000 * DAY_SECS;
        assert_eq!(watch_days(midnight + 5).iter().collect::<Vec<_>>(), vec![19_999, 20_000]);
        assert_eq!(watch_days(midnight + 3 * 3600).iter().collect::<Vec<_>>(), vec![20_000]);
        assert_eq!(watch_days(midnight - 10).iter().collect::<Vec<_>>(), vec![19_999, 20_000]);
        let seed = Root::generate().seed(Audience::Contacts, 0);
        let day = seed.publish_day(midnight + ROLLOVER_SECS + 1);
        assert_eq!(day, 20_000, "every publisher has switched by the window's end");
        assert!(watch_days(midnight + 1).iter().any(|d| d == seed.publish_day(midnight + 1)));
    }

    #[test]
    fn reseed_entries_bind_both_sides() {
        let (a, b) = (Keys::generate(), Keys::generate());
        let ab = conversation_key(a.secret_key(), &b.public_key()).unwrap();
        let ba = conversation_key(b.secret_key(), &a.public_key()).unwrap();
        let old = Root::generate().seed(Audience::Contacts, 3).view();
        assert_eq!(reseed_entry_keys(&ab, 4, &old), reseed_entry_keys(&ba, 4, &old));
        assert_ne!(reseed_entry_keys(&ab, 4, &old).0, reseed_entry_keys(&ab, 5, &old).0);
        let other = Root::generate().seed(Audience::Contacts, 3).view();
        let ((_, k1, n1), (_, k2, n2)) = (reseed_entry_keys(&ab, 4, &old), reseed_entry_keys(&ab, 4, &other));
        assert!(k1 != k2 && n1 != n2, "another root never shares a generation's key or nonce");
    }
}

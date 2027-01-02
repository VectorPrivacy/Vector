//! RFC 8292 application server keys. Each device makes its own, so no key links two devices
//! at the push service, and whoever holds a device's key plus its endpoint can push to it.

use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::SecretKey;

use crate::{b64url, unb64url, Error, Result};

/// A fresh key pair: the private scalar and the uncompressed public point, both base64url.
/// The public half is the `applicationServerKey` a browser subscribes with.
pub fn generate() -> (String, String) {
    let secret = crate::random_key();
    let public = secret.public_key().to_sec1_point(false);
    (b64url(&secret.to_bytes()), b64url(public.as_bytes()))
}

pub fn public_key(secret_b64: &str) -> Result<String> {
    let secret = parse(secret_b64)?;
    Ok(b64url(secret.public_key().to_sec1_point(false).as_bytes()))
}

pub(crate) fn parse(secret_b64: &str) -> Result<SecretKey> {
    SecretKey::from_slice(&unb64url(secret_b64)?).map_err(|_| Error::Key("bad VAPID key"))
}

/// The `Authorization` header for a push to `endpoint`, valid for 12 hours from `now`.
pub fn authorization(secret_b64: &str, endpoint: &str, subject: &str, now: u64) -> Result<String> {
    let secret = parse(secret_b64)?;
    let audience = origin(endpoint).ok_or(Error::Format("endpoint is not an https URL".into()))?;
    let header = b64url(br#"{"typ":"JWT","alg":"ES256"}"#);
    let claims = serde_json::json!({ "aud": audience, "exp": now + 12 * 3600, "sub": subject });
    let unsigned = format!("{header}.{}", b64url(claims.to_string().as_bytes()));
    let signature: Signature = SigningKey::from(&secret).sign(unsigned.as_bytes());
    let public = b64url(secret.public_key().to_sec1_point(false).as_bytes());
    Ok(format!("vapid t={unsigned}.{}, k={public}", b64url(&signature.to_bytes())))
}

/// How long a signed header is sent again before the next is made, well within the 12 hours it
/// names and the 24 a push service allows.
#[cfg(feature = "server")]
const REUSE: u64 = 6 * 3600;

/// Headers longer than this aren't kept: a known service's is about 350 bytes, and a made-up
/// address could name one far longer.
#[cfg(feature = "server")]
const KEPT_LEN: usize = 600;

/// [`authorization`] for a server: a phone's header is signed once in six hours instead of for
/// every push. Each is kept sealed under a key made from that phone's VAPID secret, which is here
/// only while one of its pushes is, so what is kept opens for no one in between.
#[cfg(feature = "server")]
pub struct Headers {
    kept: std::sync::Mutex<Generations>,
    most: usize,
    /// Made each run, so what is kept says nothing to anyone holding a phone's secret later.
    salt: [u8; 32],
}

#[cfg(feature = "server")]
#[derive(Default)]
struct Generations {
    kept: [std::collections::HashMap<[u8; 32], Vec<u8>>; 2],
    turned: u64,
}

#[cfg(feature = "server")]
impl Headers {
    /// `most` headers at once, about 500 bytes each.
    pub fn new(most: usize) -> Self {
        Headers { kept: Default::default(), most: most.max(2), salt: crate::random() }
    }

    pub fn authorization(&self, secret_b64: &str, endpoint: &str, subject: &str, now: u64) -> Result<String> {
        use crate::bell::keys::{h, open, seal};
        let audience = origin(endpoint).ok_or(Error::Format("endpoint is not an https URL".into()))?;
        let parts: [&[u8]; 4] = [&self.salt, secret_b64.as_bytes(), audience.as_bytes(), subject.as_bytes()];
        let (id, key) = (h("vapid/id", &parts), h("vapid/key", &parts));
        let found = {
            let g = self.kept.lock().unwrap();
            g.kept[0].get(&id).or_else(|| g.kept[1].get(&id)).cloned()
        };
        if let Some(plain) = found.and_then(|sealed| open(&key, &sealed)) {
            let header = plain.split_first_chunk::<8>().and_then(|(issued, header)| {
                let issued = u64::from_be_bytes(*issued);
                (issued <= now && now - issued < REUSE).then(|| String::from_utf8(header.to_vec()).ok())?
            });
            if let Some(header) = header {
                return Ok(header);
            }
        }
        let header = sign_fast(secret_b64, audience, subject, now)?;
        if header.len() > KEPT_LEN {
            return Ok(header);
        }
        let sealed = seal(&key, &[&now.to_be_bytes()[..], header.as_bytes()].concat());
        let mut g = self.kept.lock().unwrap();
        // Two generations: the older goes whole when the newer fills, or has had its time.
        if g.kept[0].len() >= self.most / 2 || now.saturating_sub(g.turned) >= REUSE {
            g.kept[1] = std::mem::take(&mut g.kept[0]);
            g.turned = now;
        }
        g.kept[0].insert(id, sealed);
        Ok(header)
    }
}

/// [`authorization`] with the signature made by ring, keeping nothing.
#[cfg(feature = "server")]
pub fn authorization_fast(secret_b64: &str, endpoint: &str, subject: &str, now: u64) -> Result<String> {
    let audience = origin(endpoint).ok_or(Error::Format("endpoint is not an https URL".into()))?;
    sign_fast(secret_b64, audience, subject, now)
}

#[cfg(feature = "server")]
fn sign_fast(secret_b64: &str, audience: &str, subject: &str, now: u64) -> Result<String> {
    use ring::signature::{EcdsaKeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
    static RNG: std::sync::LazyLock<ring::rand::SystemRandom> = std::sync::LazyLock::new(ring::rand::SystemRandom::new);
    let secret = parse(secret_b64)?;
    let public = secret.public_key().to_sec1_point(false);
    let claims = serde_json::json!({ "aud": audience, "exp": now + 12 * 3600, "sub": subject });
    let unsigned = format!("{}.{}", b64url(br#"{"typ":"JWT","alg":"ES256"}"#), b64url(claims.to_string().as_bytes()));
    let bytes = zeroize::Zeroizing::new(secret.to_bytes());
    let pair = EcdsaKeyPair::from_private_key_and_public_key(&ECDSA_P256_SHA256_FIXED_SIGNING, &bytes, public.as_bytes(), &*RNG)
        .map_err(|_| Error::Key("bad VAPID key"))?;
    let signature = pair.sign(&*RNG, unsigned.as_bytes()).map_err(|_| Error::Crypto("signing failed"))?;
    Ok(format!("vapid t={unsigned}.{}, k={}", b64url(signature.as_ref()), b64url(public.as_bytes())))
}

/// `https://host[:port]` of an endpoint, the JWT's audience.
pub fn origin(endpoint: &str) -> Option<&str> {
    let rest = endpoint.strip_prefix("https://")?;
    let host_end = rest.find('/').unwrap_or(rest.len());
    if host_end == 0 {
        return None;
    }
    Some(&endpoint[..8 + host_end])
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Verifier;
    use p256::ecdsa::VerifyingKey;

    #[test]
    fn the_jwt_verifies_against_the_advertised_key() {
        let (secret, public) = generate();
        let header = authorization(&secret, "https://web.push.apple.com/QGuQyavXutnMH", "mailto:push@vectorapp.io", 1_800_000_000).unwrap();
        let (t, k) = header.strip_prefix("vapid t=").unwrap().split_once(", k=").unwrap();
        assert_eq!(k, public);
        let (unsigned, sig) = t.rsplit_once('.').unwrap();
        let claims: serde_json::Value = serde_json::from_slice(&unb64url(unsigned.split('.').nth(1).unwrap()).unwrap()).unwrap();
        assert_eq!(claims["aud"], "https://web.push.apple.com");
        assert_eq!(claims["exp"], 1_800_000_000u64 + 43_200);
        let key = VerifyingKey::from_sec1_bytes(&unb64url(k).unwrap()).unwrap();
        let sig = Signature::from_slice(&unb64url(sig).unwrap()).unwrap();
        key.verify(unsigned.as_bytes(), &sig).unwrap();
    }

    #[cfg(feature = "server")]
    #[test]
    fn a_kept_header_is_signed_once_and_verifies() {
        let (secret, public) = generate();
        let (other, other_public) = generate();
        let headers = Headers::new(4);
        let (at, subject) = (1_800_000_000, "mailto:push@vectorapp.io");
        let apple = "https://web.push.apple.com/QGuQyavXutnMH";
        let check = |header: &str, key: &str, aud: &str, issued: u64| {
            let (t, k) = header.strip_prefix("vapid t=").unwrap().split_once(", k=").unwrap();
            assert_eq!(k, key);
            let (unsigned, sig) = t.rsplit_once('.').unwrap();
            let claims: serde_json::Value = serde_json::from_slice(&unb64url(unsigned.split('.').nth(1).unwrap()).unwrap()).unwrap();
            assert_eq!((claims["aud"].as_str(), claims["sub"].as_str()), (Some(aud), Some(subject)));
            assert_eq!(claims["exp"], issued + 12 * 3600);
            let key = VerifyingKey::from_sec1_bytes(&unb64url(k).unwrap()).unwrap();
            key.verify(unsigned.as_bytes(), &Signature::from_slice(&unb64url(sig).unwrap()).unwrap()).unwrap();
        };
        let first = headers.authorization(&secret, apple, subject, at).unwrap();
        check(&first, &public, "https://web.push.apple.com", at);
        let again = headers.authorization(&secret, "https://web.push.apple.com/another", subject, at + REUSE - 1).unwrap();
        assert_eq!(again, first, "the same phone and service");
        let later = headers.authorization(&secret, apple, subject, at + REUSE).unwrap();
        check(&later, &public, "https://web.push.apple.com", at + REUSE);
        let elsewhere = headers.authorization(&secret, "https://fcm.googleapis.com/x", subject, at).unwrap();
        check(&elsewhere, &public, "https://fcm.googleapis.com", at);
        check(&headers.authorization(&other, apple, subject, at).unwrap(), &other_public, "https://web.push.apple.com", at);
        // A clock set back never sends a header from its future.
        check(&headers.authorization(&secret, apple, subject, at - 100).unwrap(), &public, "https://web.push.apple.com", at - 100);
        for i in 0..40 {
            headers.authorization(&generate().0, apple, subject, at + i).unwrap();
        }
        assert!(headers.kept.lock().unwrap().kept.iter().map(|g| g.len()).sum::<usize>() <= 4, "it stays bounded");
        assert!(headers.authorization("junk", apple, subject, at).is_err());
        assert!(headers.authorization(&secret, "http://web.push.apple.com/x", subject, at).is_err());
    }

    #[test]
    fn audience_is_scheme_host_and_port() {
        assert_eq!(origin("https://fcm.googleapis.com/fcm/send/abc"), Some("https://fcm.googleapis.com"));
        assert_eq!(origin("https://push.example:8443/x"), Some("https://push.example:8443"));
        assert_eq!(origin("https://push.example"), Some("https://push.example"));
        assert_eq!(origin("http://push.example/x"), None);
    }
}

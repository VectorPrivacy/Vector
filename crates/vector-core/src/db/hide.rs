//! Identities sealed at rest. With a PIN set, an npub or public key is stored as a token that is
//! the same every time for the same account key, so lookups, joins, UNIQUE and indexes still work.
//! SQL binds with `hide(?)` and reads back with `show(col)`; without a PIN both pass text through.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::simd::base64::URL_SAFE_NO_PAD;

/// Opens no bech32, hex or JSON, so a token is never mistaken for what it stands for.
const MARK: char = '~';
const TAG: usize = 16;

fn derive(key: &[u8; 32], label: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("any key length");
    mac.update(label);
    Zeroizing::new(mac.finalize().into_bytes().into())
}

fn tag_of(key: &[u8; 32], plain: &[u8]) -> [u8; TAG] {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(&*derive(key, b"vector/identity/tag")).expect("any key length");
    mac.update(plain);
    let mut tag = [0u8; TAG];
    tag.copy_from_slice(&mac.finalize().into_bytes()[..TAG]);
    tag
}

/// The tag doubles as the nonce, so a nonce repeats only for the same text.
fn stream(key: &[u8; 32], tag: &[u8; TAG], buf: &mut [u8]) {
    use chacha20::cipher::{KeyIvInit, StreamCipher};
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&tag[..12]);
    let sub = derive(key, b"vector/identity/stream");
    chacha20::ChaCha20::new((&*sub).into(), (&nonce).into()).apply_keystream(buf);
}

pub fn is_hidden(text: &str) -> bool {
    text.starts_with(MARK)
}

/// `plain` as it is stored under `key`. Text already hidden, and empty text, stay as they are.
pub fn hide_with(key: &[u8; 32], plain: &str) -> String {
    if plain.is_empty() || is_hidden(plain) {
        return plain.to_string();
    }
    let tag = tag_of(key, plain.as_bytes());
    let mut out = Vec::with_capacity(TAG + plain.len());
    out.extend_from_slice(&tag);
    out.extend_from_slice(plain.as_bytes());
    stream(key, &tag, &mut out[TAG..]);
    let mut token = String::from(MARK);
    URL_SAFE_NO_PAD.encode_append(out, &mut token);
    token
}

/// What a token stands for, `None` when `key` did not make it.
pub fn show_with(key: &[u8; 32], token: &str) -> Option<String> {
    let mut raw = URL_SAFE_NO_PAD.decode_to_vec(token.strip_prefix(MARK)?).ok()?;
    if raw.len() < TAG {
        return None;
    }
    let mut tag = [0u8; TAG];
    tag.copy_from_slice(&raw[..TAG]);
    stream(key, &tag, &mut raw[TAG..]);
    let plain = raw.split_off(TAG);
    (tag_of(key, &plain) == tag).then(|| String::from_utf8(plain).ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const K: [u8; 32] = [3; 32];

    #[test]
    fn a_token_is_stable_opens_only_under_its_key_and_shows_nothing_of_the_text() {
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";
        let token = hide_with(&K, npub);
        assert_eq!(hide_with(&K, npub), token);
        assert_eq!(hide_with(&K, &token), token, "hiding twice changes nothing");
        assert!(!token.contains("npub") && !token.contains(&npub[5..15]));
        assert_eq!(show_with(&K, &token).as_deref(), Some(npub));
        assert_eq!(show_with(&[4; 32], &token), None);
        assert_ne!(hide_with(&[4; 32], npub), token);
        assert_ne!(hide_with(&K, "npub1other"), token);
        assert_eq!(hide_with(&K, ""), "");
        assert_eq!(show_with(&K, npub), None, "clear text is no token");
    }
}

//! The retired wallet's escape hatch: its keys and codes, read from the account's database
//! and nothing else. No network, no signing, no balances beyond what was last stored.

use vector_core::crypto::sha256::digest;
use vector_core::db;
use vector_core::state;
use zeroize::{Zeroize, Zeroizing};

/// Mainnet WIF version byte (`SECRET_KEY` in the chain's params).
const WIF_VERSION: u8 = 212;
const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"; // i18n-exempt: Base58 alphabet
const NOTICE_SEEN: &str = "wallet_retired_seen";

pub struct Key {
    pub address: String,
    pub wif: Zeroizing<String>,
    /// The last balance the wallet stored for it.
    pub amount: f64,
    /// Handed to a chat as a payment: its recipient may have claimed it since.
    pub sent: bool,
}

/// A payment code someone sent this account, which the wallet's own rows don't hold.
pub struct Code {
    pub code: Zeroizing<String>,
    pub amount: f64,
}

#[derive(Default)]
pub struct Export {
    pub keys: Vec<Key>,
    pub codes: Vec<Code>,
}

impl Export {
    /// What the wallet last knew it held, from keys never handed out.
    pub fn total(&self) -> f64 {
        self.keys.iter().filter(|k| !k.sent).map(|k| k.amount).sum()
    }
}

/// Base58Check of a compressed key, as wallets import it.
pub fn wif(secret: &[u8; 32]) -> Zeroizing<String> {
    let mut payload = Zeroizing::new([0u8; 38]);
    payload[0] = WIF_VERSION;
    payload[1..33].copy_from_slice(secret);
    payload[33] = 1;
    let check = digest(&digest(&payload[..34]));
    payload[34..].copy_from_slice(&check[..4]);
    base58(&payload[..])
}

fn base58(data: &[u8]) -> Zeroizing<String> {
    let zeros = data.iter().take_while(|b| **b == 0).count();
    let mut digits = Zeroizing::new(Vec::with_capacity(data.len() * 138 / 100 + 1));
    for &byte in data {
        let mut carry = byte as u32;
        for d in digits.iter_mut() {
            carry += (*d as u32) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut out = Zeroizing::new(String::with_capacity(zeros + digits.len()));
    out.extend(std::iter::repeat_n('1', zeros));
    out.extend(digits.iter().rev().map(|&d| ALPHABET[d as usize] as char));
    out
}

fn tag<'a>(tags: &'a [Vec<String>], name: &str) -> Option<&'a str> {
    tags.iter().find(|t| t.len() >= 2 && t[0] == name).map(|t| t[1].as_str())
}

fn is_payment(tags: &[Vec<String>]) -> bool {
    tag(tags, "d") == Some("pivx-payment")
}

fn amount_of(tags: &[Vec<String>]) -> f64 {
    tag(tags, "amount").and_then(|a| a.parse::<u64>().ok()).unwrap_or(0) as f64 / 100_000_000.
}

/// The account ever held a wallet key or took part in a payment.
pub fn present() -> bool {
    let Ok(conn) = db::get_db_connection_guard_static() else { return false };
    let keys = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM pivx_promos)", [], |r| r.get::<_, bool>(0)) // i18n-exempt: SQL
        .unwrap_or(false);
    keys || conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM events WHERE kind = ?1 AND tags LIKE '%pivx-payment%')", // i18n-exempt: SQL
            [vector_core::stored_event::event_kind::APPLICATION_SPECIFIC as i32],
            |r| r.get::<_, bool>(0),
        )
        .unwrap_or(false)
}

pub fn notice_due() -> bool {
    db::settings::get_sql_setting(NOTICE_SEEN.into()).ok().flatten().is_none()
}

pub fn notice_seen() {
    let _ = db::settings::set_sql_setting(NOTICE_SEEN.into(), "1".into());
}

/// A chat's payments as the timeline merges them: id, amount, sender, side and time.
pub fn chat_payments(chat: &str) -> Vec<serde_json::Value> {
    let events = db::events::get_pivx_payments_for_chat(chat).unwrap_or_default();
    events
        .iter()
        .map(|e| {
            serde_json::json!({
                "message_id": e.id,
                "amount_piv": amount_of(&e.tags),
                "sender": e.npub,
                "is_mine": e.mine,
                "at": e.created_at * 1000,
            })
        })
        .collect()
}

/// Every key the wallet stored and every code received in a chat that it never took in.
/// An encrypted account proves its credential first, as the identity export does.
pub async fn export(credential: Option<Zeroizing<String>>) -> Result<Export, String> {
    let session = db::current_session();
    if state::is_encryption_enabled_fast() {
        super::security::prove(credential).await?;
    }
    let (rows, payments) = {
        let conn = db::get_db_connection_guard_static()?;
        let mut stmt = conn
            .prepare("SELECT gift_code, address, privkey_encrypted, COALESCE(amount_piv, 0), status FROM pivx_promos WHERE status != 'claimed' ORDER BY created_at") // i18n-exempt: SQL
            .map_err(|e| e.to_string())?;
        let rows: Vec<(String, String, Zeroizing<String>, f64, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, Zeroizing::new(r.get(2)?), r.get(3)?, r.get(4)?)))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        drop(stmt);
        let mut stmt = conn
            .prepare("SELECT tags, mine FROM events WHERE kind = ?1 AND tags LIKE '%pivx-payment%' ORDER BY created_at") // i18n-exempt: SQL
            .map_err(|e| e.to_string())?;
        let payments: Vec<(String, bool)> = stmt
            .query_map([vector_core::stored_event::event_kind::APPLICATION_SPECIFIC as i32], |r| {
                Ok((r.get(0)?, r.get::<_, i32>(1)? != 0))
            })
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        (rows, payments)
    };
    let mut out = Export::default();
    let mut ours = std::collections::HashSet::new();
    for (code, address, sealed, amount, status) in rows {
        ours.insert(code);
        let hex = Zeroizing::new(
            vector_core::crypto::maybe_decrypt(String::clone(&sealed))
                .await
                .map_err(|_| crate::t::oldwallet_unreadable().to_string())?,
        );
        let mut bytes = vector_core::simd::hex::hex_string_to_bytes(&hex);
        let Ok(secret) = <[u8; 32]>::try_from(bytes.as_slice()) else {
            bytes.zeroize();
            continue;
        };
        bytes.zeroize();
        let secret = Zeroizing::new(secret);
        out.keys.push(Key { address, wif: wif(&secret), amount, sent: status == "sent" });
    }
    for (tags, mine) in payments {
        let tags: Vec<Vec<String>> = serde_json::from_str(&tags).unwrap_or_default();
        if mine || !is_payment(&tags) {
            continue;
        }
        let Some(code) = tag(&tags, "gift-code").filter(|c| !c.is_empty() && !ours.contains(*c)) else { continue };
        if out.codes.iter().any(|c| c.code.as_str() == code) {
            continue;
        }
        out.codes.push(Code { code: Zeroizing::new(code.to_string()), amount: amount_of(&tags) });
    }
    if !session.is_live() {
        return Err(crate::t::security_export_account_changed().into());
    }
    Ok(out)
}

/// The fixture's keys, from throwaway secrets.
pub fn fixture(v: &serde_json::Value) -> Export {
    let mut out = Export::default();
    for k in v.get("keys").and_then(|k| k.as_array()).into_iter().flatten() {
        let hex = k.get("secret").and_then(|s| s.as_str()).unwrap_or_default();
        let Ok(secret) = <[u8; 32]>::try_from(vector_core::simd::hex::hex_string_to_bytes(hex).as_slice()) else { continue };
        out.keys.push(Key {
            address: k.get("address").and_then(|a| a.as_str()).unwrap_or_default().into(),
            wif: wif(&secret),
            amount: k.get("amount").and_then(|a| a.as_f64()).unwrap_or(0.),
            sent: k.get("sent").and_then(|a| a.as_bool()).unwrap_or(false),
        });
    }
    for c in v.get("codes").and_then(|k| k.as_array()).into_iter().flatten() {
        out.codes.push(Code {
            code: Zeroizing::new(c.get("code").and_then(|a| a.as_str()).unwrap_or_default().into()),
            amount: c.get("amount").and_then(|a| a.as_f64()).unwrap_or(0.),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base58_matches_the_reference_vectors() {
        assert_eq!(base58(b"").as_str(), "");
        assert_eq!(base58(&[0, 0, 0, 0x28, 0x7f, 0xb4, 0xcd]).as_str(), "111233QC4");
        assert_eq!(base58(b"hello world").as_str(), "StV1DL6CwTryKyV");
        assert_eq!(base58(&[0x00, 0x01, 0x09, 0x66, 0x77, 0x60, 0x06, 0x95, 0x3d, 0x55, 0x67, 0x43, 0x9e, 0x5e, 0x39, 0xf8, 0x6a, 0x0d, 0x27, 0x3b, 0xee, 0xd6, 0x19, 0x67, 0xf6]).as_str(), "16UwLL9Risc3QfPqBUvKofHmBQ7wMtjvM");
    }

    #[test]
    fn wif_matches_a_known_answer() {
        let mut one = [0u8; 32];
        one[31] = 1;
        assert_eq!(wif(&one).as_str(), "YMvgDDPi7bE9ahorF4gKmu4Fm7bHyiV7Wf4ddJT56SmthgCGhJww");
    }

    #[test]
    fn wif_is_a_compressed_mainnet_key() {
        let w = wif(&[0x42; 32]);
        assert!(w.starts_with('Y'), "{}", w.as_str());
        assert_eq!(w.len(), 52);
        // Decode it back: version, the secret, the compressed flag, and a valid checksum.
        let mut n = vec![0u8; 0];
        for ch in w.bytes() {
            let mut carry = ALPHABET.iter().position(|&a| a == ch).unwrap() as u32;
            for b in n.iter_mut().rev() {
                carry += *b as u32 * 58;
                *b = carry as u8;
                carry >>= 8;
            }
            while carry > 0 {
                n.insert(0, carry as u8);
                carry >>= 8;
            }
        }
        assert_eq!(n.len(), 38);
        assert_eq!(n[0], WIF_VERSION);
        assert_eq!(&n[1..33], &[0x42; 32]);
        assert_eq!(n[33], 1);
        assert_eq!(&n[34..], &digest(&digest(&n[..34]))[..4]);
    }

    #[test]
    fn payment_amounts_read_in_whole_coins() {
        let tags = vec![vec!["d".into(), "pivx-payment".into()], vec!["amount".into(), "250000000".into()]];
        assert!(is_payment(&tags));
        assert_eq!(amount_of(&tags), 2.5);
    }
}

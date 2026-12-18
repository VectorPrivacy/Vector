//! A game played alone, opened to friends: its own log under a fresh topic and plane, on this
//! account's inbox relays, joined by the host as the first guest of its own invite. The solo save
//! seeds the log, so whoever joins picks up where the host is.

use nostr_sdk::prelude::ToBech32;

use super::invite::{self, Invite, InviteFile};
use crate::db::xdc_state as store;

/// The message id a hosted seat stands in for: there is no app message behind it.
pub const HOSTED: &str = "hosted:";

/// Host the app `bytes` played alone under storage key `app_key`. Returns the host's invite,
/// already kept as its own seat; the window then plays as [`invite::guest_chat`] of its topic.
pub async fn host_solo(app_key: &str, name: &str, store_id: Option<&str>, bytes: &[u8]) -> Result<Invite, String> {
    let me = crate::state::my_public_key().ok_or("Not logged in")?;
    let client = crate::state::nostr_client().ok_or("Not connected")?;
    let relays = crate::inbox_relays::inbox_of(&client, &me).await;
    if relays.is_empty() {
        return Err("this account lists no inbox relay".into());
    }
    let hash = crate::crypto::sha256_hex(bytes);
    let file = match known_file(&hash).await {
        Some(f) => f,
        None => upload(name, &hash, bytes).await?,
    };
    let mut secret = [0u8; 32];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut secret);
    let mut relays = relays;
    relays.sort();
    relays.dedup();
    let invite = Invite {
        v: 1,
        id: invite::new_id(),
        name: name.chars().take(64).collect(),
        store: store_id.map(str::to_string),
        topic: crate::webxdc::mint_topic_id(&hash, &me.to_hex()),
        planes: vec![crate::simd::hex::bytes_to_hex_32(&secret)],
        relays,
        host: me.to_bech32().map_err(|e| e.to_string())?,
        public: false,
        expires: None,
        file: Some(file),
        epoch: None,
    };
    seed(&format!("solo:{app_key}"), &invite.topic)?;
    invite::join(invite.clone(), &invite::guest_chat(&invite.topic), &format!("{HOSTED}{}", invite.id))?;
    Ok(invite)
}

/// Copy the solo save into the hosted log, unsent, so its first flush hands it to every guest.
pub fn seed(solo_topic: &str, topic: &str) -> Result<usize, String> {
    let held = store::updates_after(solo_topic, 0)?;
    let rows: Vec<store::Incoming> = held.iter().map(|s| store::Incoming { update: &s.update, author: &s.author, wrap: None }).collect();
    Ok(store::store(topic, &rows)?.len())
}

/// The app as some message already carries it on a server: no second upload.
async fn known_file(hash: &str) -> Option<InviteFile> {
    for id in crate::db::attachments::events_with_attachment_hash(hash).ok()?.into_iter().take(4) {
        let Ok(Some((_, m))) = crate::db::events::get_message_by_id(&id).await else { continue };
        if let Some(a) = m.attachments.iter().find(|a| a.id.eq_ignore_ascii_case(hash) && !a.url.is_empty() && !a.key.is_empty()) {
            return Some(InviteFile::from_attachment(a));
        }
    }
    None
}

async fn upload(name: &str, hash: &str, bytes: &[u8]) -> Result<InviteFile, String> {
    use std::sync::Arc;
    let (key, nonce): ([u8; 32], [u8; 16]) = (rand::random(), rand::random());
    let params = crate::crypto::EncryptionParams { key: crate::simd::hex::bytes_to_hex_string(&key), nonce: crate::simd::hex::bytes_to_hex_string(&nonce) };
    let sealed = crate::crypto::encrypt_data(bytes, &params)?;
    let size = sealed.len() as u64;
    let signer = crate::signer::active_signer().map_err(|e| e.to_string())?;
    let servers = crate::blossom_servers::compute_enabled_servers();
    if servers.is_empty() {
        return Err("No Blossom servers configured".into());
    }
    let quiet: crate::blossom::ProgressCallback = Arc::new(|_, _| Ok(()));
    let mime = crate::crypto::mime_from_extension("xdc");
    let accepted = crate::blossom::upload_blob_with_progress_and_failover(
        signer,
        servers,
        Arc::new(sealed),
        Some(mime),
        true,
        quiet,
        Some(3),
        Some(std::time::Duration::from_secs(2)),
        None,
    )
    .await?;
    let file_name = format!("{}.xdc", if name.is_empty() { "app" } else { name }); // i18n-exempt: a file name
    Ok(InviteFile {
        url: accepted.url.to_string(),
        fallback: Vec::new(),
        key: params.key,
        nonce: params.nonce,
        hash: hash.to_string(),
        ox: Some(hash.to_string()),
        size,
        name: crate::crypto::sanitize_filename(&file_name),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xdc_state::Update;

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let tmp = tempfile::tempdir().unwrap();
        let account = nostr_sdk::prelude::Keys::generate().public_key().to_bech32().unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        (tmp, guard)
    }

    fn up(uid: &str, n: u64) -> Update {
        Update { uid: uid.into(), ms: n, payload: serde_json::json!({ "move": n }), info: None, href: None, document: None, summary: None, notify: None }
    }

    #[test]
    fn a_hosted_game_starts_from_the_solo_save_in_order_and_unsent() {
        let (_tmp, _guard) = init_test_db();
        let me = "aa".repeat(32);
        for (i, uid) in ["a", "b", "c"].iter().enumerate() {
            crate::xdc_state::instance::write_local("solo:snek", &me, &up(uid, i as u64)).unwrap();
        }
        let topic = crate::webxdc::base32_nopad_encode(&[3u8; 32]);
        assert_eq!(seed("solo:snek", &topic).unwrap(), 3);
        let got = store::updates_after(&topic, 0).unwrap();
        assert_eq!(got.iter().map(|s| s.update.uid.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert!(store::has_unsent(&topic).unwrap(), "the save goes out on the first flush");
        assert_eq!(store::updates_after("solo:snek", 0).unwrap().len(), 3, "the solo save stays");
    }
}

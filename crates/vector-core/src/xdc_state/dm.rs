//! A Mini App in a DM (CORD-XDC §2.3, §7): its log on both parties' inbox relays, and its chat
//! fields as a gift-wrapped rumor.

use nostr_sdk::prelude::{EventBuilder, Kind, PublicKey, Tag, Timestamp};

use super::instance::Log;
use super::{kind, InfoBody};
use crate::event_ext::FinalizeUnsignedWithId;

/// The log of an app sent in the DM with `peer`, opened with the app file's key.
pub async fn log(peer: &PublicKey, file_key_hex: &str, topic: &str) -> Result<Log, String> {
    let client = crate::state::nostr_client().ok_or("Not connected")?;
    let me = crate::state::my_public_key().ok_or("Not logged in")?;
    let mut relays = crate::inbox_relays::inbox_of(&client, &me).await;
    relays.extend(crate::inbox_relays::inbox_of(&client, peer).await);
    if relays.is_empty() {
        return Err("neither side of this chat lists an inbox relay".into());
    }
    Log::dm(file_key_hex, topic, relays)
}

/// The info rumor for app message `app_id` in the DM with `peer`, expiring with it.
pub fn info_rumor(me: PublicKey, peer: PublicKey, app_id: &str, body: &InfoBody, expiration: Option<u64>, at_ms: u64) -> Result<nostr_sdk::prelude::UnsignedEvent, String> {
    let mut tags = vec![Tag::public_key(peer), Tag::custom("e", [app_id.to_string()]), Tag::custom("ms", [(at_ms % 1000).to_string()])];
    if let Some(e) = expiration {
        tags.push(Tag::expiration(Timestamp::from_secs(e)));
    }
    let content = serde_json::to_string(body).map_err(|e| e.to_string())?;
    Ok(EventBuilder::new(Kind::Custom(kind::INFO), content)
        .tags(tags)
        .custom_created_at(Timestamp::from_secs(at_ms / 1000))
        .finalize_unsigned_with_id(me))
}

/// Gift-wrap the info rumor to `peer` and to this account's other devices; the self copy is what
/// puts the line in this chat too.
pub async fn send_info(peer: &PublicKey, app_id: &str, body: &InfoBody, expiration: Option<u64>) -> Result<(), String> {
    let client = crate::state::nostr_client().ok_or("Not connected")?;
    let me = crate::state::my_public_key().ok_or("Not logged in")?;
    let rumor = info_rumor(me, *peer, app_id, body, expiration, crate::clock::now_ms())?;
    crate::inbox_relays::send_gift_wrap_retained(&client, peer, rumor.clone(), []).await?;
    crate::inbox_relays::send_gift_wrap_retained(&client, &me, rumor, []).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rumor_names_its_app_and_carries_the_apps_expiry() {
        let me = nostr_sdk::prelude::Keys::generate().public_key();
        let body = InfoBody { topic: "t".into(), updates: Vec::new() };
        let peer = nostr_sdk::prelude::Keys::generate().public_key();
        let r = info_rumor(me, peer, &"ab".repeat(32), &body, Some(99), 5_123).unwrap();
        assert_eq!(r.kind.as_u16(), kind::INFO);
        assert_eq!(r.created_at.as_secs(), 5);
        assert_eq!(r.tags.public_keys().collect::<Vec<_>>(), [peer]);
        assert!(r.tags.iter().any(|t| t.as_slice() == ["e", "ab".repeat(32).as_str()]));
        assert!(r.tags.iter().any(|t| t.as_slice() == ["ms", "123"]));
        assert_eq!(r.tags.expiration().map(|t| t.as_secs()), Some(99));
        let back: InfoBody = serde_json::from_str(&r.content).unwrap();
        assert_eq!(back, body);
    }
}

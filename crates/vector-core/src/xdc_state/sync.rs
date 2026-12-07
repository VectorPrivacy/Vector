//! Reading and writing an instance's log on relays (CORD-XDC §3-§4).
//!
//! A read names every plane the device can derive at once. Where a relay reconciles (NIP-77) it
//! is asked only for what the device lacks; otherwise the read resumes from the newest wrap held.

use std::collections::HashMap;

use nostr_sdk::prelude::{Event, EventId, PublicKey, Tag, Timestamp};

use super::{kind, EntryBody, Update, INLINE_MAX};
use crate::community::transport::{Query, ReconcileFail, Transport};
use crate::community::v2::derive::GroupKey;
use crate::community::v2::stream::{self, SealForm, KIND_WRAP};

/// One update read from a relay, with who signed it and the wrap that carried it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fetched {
    pub update: Update,
    pub author: PublicKey,
    pub wrap_id: String,
    pub wrap_at: u64,
}

/// An entry whose updates live in a Blossom blob, still to be downloaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlobEntry {
    pub blobs: Vec<super::BlobPart>,
    pub size: u64,
    pub author: PublicKey,
    pub wrap_id: String,
    pub wrap_at: u64,
}

/// What a read found: updates to judge and store, blobs to fetch, and every wrap looked at.
#[derive(Default, Debug)]
pub struct Read {
    pub updates: Vec<Fetched>,
    pub blobs: Vec<BlobEntry>,
    pub seen: Vec<(String, u64)>,
}

/// A resumed read re-asks this far before the newest wrap held: relays answer by `created_at`,
/// and a wrap stamped a little earlier than one already seen may land after it.
const RESUME_SLACK_SECS: u64 = 600;

/// Open the wraps found on `planes` into updates. Anything that isn't a well-formed entry from a
/// verified author is skipped and only noted as seen.
pub fn open_entries(events: &[Event], planes: &[GroupKey]) -> Read {
    let by_pk: HashMap<PublicKey, &GroupKey> = planes.iter().map(|g| (g.pk(), g)).collect();
    let mut out = Read::default();
    for wrap in events {
        let Some(group) = by_pk.get(&wrap.pubkey) else { continue };
        let (wrap_id, wrap_at) = (wrap.id.to_hex(), wrap.created_at.as_secs());
        out.seen.push((wrap_id.clone(), wrap_at));
        let Ok(opened) = stream::open_wrap(wrap, group) else { continue };
        if opened.rumor.kind.as_u16() != kind::STATE {
            continue;
        }
        match serde_json::from_str::<EntryBody>(&opened.rumor.content) {
            Ok(EntryBody::Inline(updates)) => out.updates.extend(updates.into_iter().map(|update| Fetched {
                update,
                author: opened.author,
                wrap_id: wrap_id.clone(),
                wrap_at,
            })),
            Ok(EntryBody::Blob { blobs, size }) => out.blobs.push(BlobEntry { blobs, size, author: opened.author, wrap_id: wrap_id.clone(), wrap_at }),
            Err(_) => {}
        }
    }
    out
}

fn plane_query(planes: &[GroupKey]) -> Query {
    Query { kinds: vec![KIND_WRAP], authors: planes.iter().map(|g| g.pk_hex()).collect(), ..Default::default() }
}

/// Read what `planes` hold that `held` doesn't: by reconciliation where every relay offers it,
/// else from shortly before the newest held wrap.
pub async fn read<T: Transport + ?Sized>(t: &T, relays: &[String], planes: &[GroupKey], held: &[(String, u64)]) -> Result<Read, String> {
    if planes.is_empty() || relays.is_empty() {
        return Ok(Read::default());
    }
    let query = plane_query(planes);
    let events = match reconciled(t, relays, &query, held).await {
        Some(ids) if ids.is_empty() => Vec::new(),
        Some(ids) => t.fetch(&Query { ids, ..query.clone() }, relays).await?,
        None => {
            let since = held.iter().map(|(_, at)| *at).max().map(|at| at.saturating_sub(RESUME_SLACK_SECS));
            t.fetch(&Query { since, ..query.clone() }, relays).await?
        }
    };
    let held: std::collections::HashSet<&str> = held.iter().map(|(id, _)| id.as_str()).collect();
    let fresh: Vec<Event> = events.into_iter().filter(|e| !held.contains(e.id.to_hex().as_str())).collect();
    Ok(open_entries(&fresh, planes))
}

/// The wraps any relay holds beyond `held`, or None when a relay can't say.
async fn reconciled<T: Transport + ?Sized>(t: &T, relays: &[String], query: &Query, held: &[(String, u64)]) -> Option<Vec<String>> {
    let r = t.reconciler()?;
    let held: Vec<(EventId, u64)> = held.iter().filter_map(|(id, at)| EventId::from_hex(id).ok().map(|e| (e, *at))).collect();
    let mut need: Vec<String> = Vec::new();
    for relay in relays {
        match r.reconcile(query, &held, relay, usize::MAX).await {
            Ok(diff) if diff.complete => need.extend(diff.need.iter().map(|e| e.to_hex())),
            Ok(_) | Err(ReconcileFail::Unsupported | ReconcileFail::Gated | ReconcileFail::Failed(_)) => return None,
            Err(ReconcileFail::Unreached) => {}
        }
    }
    need.sort();
    need.dedup();
    Some(need)
}

/// An entry's rumor content: the updates inline, or the blob that holds them.
pub fn entry_content(body: &EntryBody) -> Result<String, String> {
    serde_json::to_string(body).map_err(|e| e.to_string())
}

/// Whether `updates` fit one inline entry.
pub fn fits_inline(updates: &[Update]) -> bool {
    serde_json::to_vec(updates).map(|v| v.len() <= INLINE_MAX).unwrap_or(false)
}

/// Seal `body` as `author` and publish it on `plane`. `expires` is the app message's NIP-40
/// expiry, mirrored so relays drop the log with the app. The wrap names the author's CORD-01
/// owner key, so the author can delete it later. Returns the wrap's id and `created_at`.
pub async fn publish<T: Transport + ?Sized, S: crate::signer::VectorSigner + ?Sized>(
    t: &T,
    relays: &[String],
    signer: &S,
    author: PublicKey,
    plane: &GroupKey,
    body: &EntryBody,
    at_ms: u64,
    expires: Option<u64>,
) -> Result<(String, u64), String> {
    let rumor = stream::build_rumor_ms(kind::STATE, author, &entry_content(body)?, Vec::new(), at_ms);
    let rumor_id = rumor.id.ok_or("rumor has no id")?;
    let owner = crate::community::message_delete::own_wrap_owner(&author, &plane.pk(), &rumor_id);
    let extra: Vec<Tag> = expires.map(|e| Tag::expiration(Timestamp::from_secs(e))).into_iter().collect();
    let at = Timestamp::from_secs(at_ms / 1000);
    let wrap = stream::seal_and_wrap_signed_for(signer, author, &rumor, SealForm::Encrypted, plane, KIND_WRAP, at, &extra, &owner.public_key())
        .await
        .map_err(|e| e.to_string())?;
    t.publish(&wrap, relays).await?;
    Ok((wrap.id.to_hex(), at.as_secs()))
}

/// A first read lands in the order the updates were made, so every device numbers an instance's
/// history the same way; later reads append in arrival order, as the spec allows.
pub fn order_first_read(updates: &mut [Fetched]) {
    updates.sort_by(|a, b| a.update.ms.cmp(&b.update.ms).then_with(|| a.update.uid.cmp(&b.update.uid)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::transport::memory::MemoryRelay;
    use crate::signer::ActiveSigner;
    use crate::community::v2::derive;
    use nostr_sdk::prelude::Keys;

    fn up(uid: &str, ms: u64) -> Update {
        Update { uid: uid.into(), ms, payload: serde_json::json!({ "n": ms }), info: None, href: None, document: None, summary: None, notify: None }
    }

    fn relays() -> Vec<String> {
        vec!["wss://a".into(), "wss://b".into()]
    }

    #[tokio::test]
    async fn an_entry_round_trips_and_only_its_plane_opens_it() {
        let relay = MemoryRelay::new();
        let me = Keys::generate();
        let plane = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        let other = derive::xdc_state_group_key(&[1; 32], &[3; 32]);
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &EntryBody::Inline(vec![up("a", 1000), up("b", 1001)]), 5_000, None).await.unwrap();
        let got = read(&relay, &relays(), std::slice::from_ref(&plane), &[]).await.unwrap();
        assert_eq!(got.updates.iter().map(|f| f.update.uid.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert!(got.updates.iter().all(|f| f.author == me.public_key()));
        assert!(read(&relay, &relays(), &[other], &[]).await.unwrap().updates.is_empty());
    }

    #[tokio::test]
    async fn a_held_wrap_is_not_read_again() {
        let relay = MemoryRelay::new();
        let me = Keys::generate();
        let plane = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        let first = publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &EntryBody::Inline(vec![up("a", 1)]), 5_000, None).await.unwrap();
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &EntryBody::Inline(vec![up("b", 2)]), 6_000, None).await.unwrap();
        let got = read(&relay, &relays(), std::slice::from_ref(&plane), &[first]).await.unwrap();
        assert_eq!(got.updates.iter().map(|f| f.update.uid.as_str()).collect::<Vec<_>>(), ["b"]);
    }

    #[tokio::test]
    async fn the_wrap_carries_the_apps_expiry() {
        let relay = MemoryRelay::new();
        let me = Keys::generate();
        let plane = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &EntryBody::Inline(vec![up("a", 1)]), 5_000, Some(99_999)).await.unwrap();
        let wraps = relay.fetch(&plane_query(std::slice::from_ref(&plane)), &relays()).await.unwrap();
        assert_eq!(wraps[0].tags.expiration().map(|t| t.as_secs()), Some(99_999));
    }

    #[tokio::test]
    async fn a_blob_entry_is_handed_back_to_fetch() {
        let relay = MemoryRelay::new();
        let me = Keys::generate();
        let plane = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &EntryBody::Blob { blobs: vec![super::super::BlobPart { url: "https://b/x".into(), key: "k".into(), nonce: "n".into() }], size: 70_000 }, 5_000, None).await.unwrap();
        let got = read(&relay, &relays(), &[plane], &[]).await.unwrap();
        assert!(got.updates.is_empty());
        assert_eq!(got.blobs.len(), 1);
        assert_eq!(got.blobs[0].size, 70_000);
    }

    #[test]
    fn a_first_read_orders_by_time_then_uid() {
        let pk = Keys::generate().public_key();
        let f = |uid: &str, ms| Fetched { update: up(uid, ms), author: pk, wrap_id: String::new(), wrap_at: 0 };
        let mut v = vec![f("b", 2), f("z", 1), f("a", 2)];
        order_first_read(&mut v);
        assert_eq!(v.iter().map(|f| f.update.uid.as_str()).collect::<Vec<_>>(), ["z", "a", "b"]);
    }

    #[test]
    fn inline_stops_where_nip44_would() {
        assert!(fits_inline(&[up("a", 1)]));
        let mut big = up("a", 1);
        big.payload = serde_json::Value::String("x".repeat(INLINE_MAX));
        assert!(!fits_inline(&[big]));
    }
}

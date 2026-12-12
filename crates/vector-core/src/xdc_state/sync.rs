//! Reading and writing an instance's log on relays (CORD-XDC §3-§4).
//!
//! A read names every plane the device can derive at once. Where a relay reconciles (NIP-77) it
//! is asked only for what the device lacks; otherwise the read resumes from the newest wrap held.

use std::collections::HashMap;

use nostr_sdk::prelude::{Event, EventId, PublicKey, Tag, Timestamp};

use super::{entry_content, kind, Update};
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

/// What a read found: updates to judge and store, control entries by wrap, and every wrap looked at.
#[derive(Default, Debug)]
pub struct Read {
    pub updates: Vec<Fetched>,
    pub controls: Vec<(String, crate::db::xdc_state::StoredControl)>,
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
        if opened.rumor.kind.as_u16() == kind::CONTROL {
            if let Ok(control) = serde_json::from_str::<super::invite::Control>(&opened.rumor.content) {
                let stored = crate::db::xdc_state::StoredControl {
                    author: opened.author.to_hex(),
                    plane: group.pk_hex(),
                    at_ms: opened.rumor.created_at.as_secs() * 1000,
                    control,
                };
                out.controls.push((wrap_id.clone(), stored));
            }
            continue;
        }
        if opened.rumor.kind.as_u16() != kind::STATE {
            continue;
        }
        if let Ok(updates) = serde_json::from_str::<Vec<Update>>(&opened.rumor.content) {
            out.updates.extend(updates.into_iter().map(|update| Fetched { update, author: opened.author, wrap_id: wrap_id.clone(), wrap_at }));
        }
    }
    out
}

fn plane_query(planes: &[GroupKey]) -> Query {
    Query { kinds: vec![KIND_WRAP], authors: planes.iter().map(|g| g.pk_hex()).collect(), ..Default::default() }
}

/// Read what `planes` hold that `held` doesn't: by reconciliation where every relay offers it,
/// else paged back from now to shortly before the newest held wrap (all the way on a first read).
pub async fn read<T: Transport + ?Sized>(t: &T, relays: &[String], planes: &[GroupKey], held: &[(String, u64)]) -> Result<Read, String> {
    if planes.is_empty() || relays.is_empty() {
        return Ok(Read::default());
    }
    let query = plane_query(planes);
    let held_ids: std::collections::HashSet<&str> = held.iter().map(|(id, _)| id.as_str()).collect();
    let events = match reconciled(t, relays, &query, held).await {
        Some(ids) => {
            let mut out = Vec::new();
            for chunk in ids.chunks(PAGE) {
                out.extend(t.fetch(&Query { ids: chunk.to_vec(), ..query.clone() }, relays).await?);
            }
            out
        }
        None => {
            let since = held.iter().map(|(_, at)| *at).max().map(|at| at.saturating_sub(RESUME_SLACK_SECS));
            paged(t, relays, &query, since).await?
        }
    };
    let fresh: Vec<Event> = events.into_iter().filter(|e| !held_ids.contains(e.id.to_hex().as_str())).collect();
    Ok(open_entries(&fresh, planes))
}

/// Relays cap one answer, commonly at a few hundred events: a log is read a page at a time.
const PAGE: usize = 500;
/// A log's depth is up to whoever holds its key, so a walk is bounded.
const MAX_PAGES: usize = 400;

/// Every wrap at or after `since`, newest first, a page at a time. Pages step by inclusive
/// `until`, deduped by id, so a page ending mid-second loses none of that second; a full page of
/// nothing new is a same-second wall, stepped past (filters are second-granular, so that
/// second's wraps beyond the relay's cap can't be reached).
async fn paged<T: Transport + ?Sized>(t: &T, relays: &[String], query: &Query, since: Option<u64>) -> Result<Vec<Event>, String> {
    let mut seen: std::collections::HashSet<EventId> = std::collections::HashSet::new();
    let mut out = Vec::new();
    let mut until: Option<u64> = None;
    for _ in 0..MAX_PAGES {
        let page = t.fetch(&Query { since, until, limit: Some(PAGE), paged: true, ..query.clone() }, relays).await?;
        let full = page.len() >= PAGE;
        let oldest = page.iter().map(|e| e.created_at.as_secs()).min();
        let before = out.len();
        out.extend(page.into_iter().filter(|e| seen.insert(e.id)));
        let Some(oldest) = oldest else { break };
        if out.len() == before {
            if !full || oldest == 0 || since.is_some_and(|s| oldest <= s) {
                break;
            }
            crate::log_warn!("[xdc] same-second wall at {oldest}: stepping past it");
            until = Some(oldest - 1);
            continue;
        }
        if !full && until.is_some_and(|u| oldest < u) {
            break;
        }
        until = Some(oldest);
    }
    Ok(out)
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

/// Seal `updates` as `author` and publish it on `plane`. `expires` is the app message's NIP-40
/// expiry, mirrored so relays drop the log with the app. The wrap names the author's CORD-01
/// owner key, so the author can delete it later. Returns the wrap's id and `created_at`.
pub async fn publish<T: Transport + ?Sized, S: crate::signer::VectorSigner + ?Sized>(
    t: &T,
    relays: &[String],
    signer: &S,
    author: PublicKey,
    plane: &GroupKey,
    updates: &[Update],
    at_ms: u64,
    expires: Option<u64>,
) -> Result<(String, u64), String> {
    publish_rumor(t, relays, signer, author, plane, kind::STATE, &entry_content(updates)?, at_ms, expires).await
}

/// Seal one rumor of `kind` as `author` and publish it on `plane`; see [`publish`].
#[allow(clippy::too_many_arguments)]
pub async fn publish_rumor<T: Transport + ?Sized, S: crate::signer::VectorSigner + ?Sized>(
    t: &T,
    relays: &[String],
    signer: &S,
    author: PublicKey,
    plane: &GroupKey,
    rumor_kind: u16,
    content: &str,
    at_ms: u64,
    expires: Option<u64>,
) -> Result<(String, u64), String> {
    let rumor = stream::build_rumor_ms(rumor_kind, author, content, Vec::new(), at_ms);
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
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &[up("a", 1000), up("b", 1001)], 5_000, None).await.unwrap();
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
        let first = publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &[up("a", 1)], 5_000, None).await.unwrap();
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &[up("b", 2)], 6_000, None).await.unwrap();
        let got = read(&relay, &relays(), std::slice::from_ref(&plane), &[first]).await.unwrap();
        assert_eq!(got.updates.iter().map(|f| f.update.uid.as_str()).collect::<Vec<_>>(), ["b"]);
    }

    #[tokio::test]
    async fn the_wrap_carries_the_apps_expiry() {
        let relay = MemoryRelay::new();
        let me = Keys::generate();
        let plane = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &[up("a", 1)], 5_000, Some(99_999)).await.unwrap();
        let wraps = relay.fetch(&plane_query(std::slice::from_ref(&plane)), &relays()).await.unwrap();
        assert_eq!(wraps[0].tags.expiration().map(|t| t.as_secs()), Some(99_999));
    }

    #[test]
    fn a_first_read_orders_by_time_then_uid() {
        let pk = Keys::generate().public_key();
        let f = |uid: &str, ms| Fetched { update: up(uid, ms), author: pk, wrap_id: String::new(), wrap_at: 0 };
        let mut v = vec![f("b", 2), f("z", 1), f("a", 2)];
        order_first_read(&mut v);
        assert_eq!(v.iter().map(|f| f.update.uid.as_str()).collect::<Vec<_>>(), ["z", "a", "b"]);
    }

    #[tokio::test]
    async fn an_entry_at_the_limit_fits_the_64_kb_relays_take() {
        let relay = MemoryRelay::new();
        let me = Keys::generate();
        let plane = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        let mut u = up("a", 9_999_999_999_999);
        u.uid = super::super::new_uid();
        u.payload = serde_json::Value::String(String::new());
        let room = super::super::ENTRY_MAX - (serde_json::to_string(&entry_content(std::slice::from_ref(&u)).unwrap()).unwrap().len());
        u.payload = serde_json::Value::String("x".repeat(room));
        assert!(super::super::entry_fits(std::slice::from_ref(&u)));
        publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &[u], 9_999_999_999_999, Some(9_999_999_999)).await.unwrap();
        let wraps = relay.fetch(&plane_query(std::slice::from_ref(&plane)), &relays()).await.unwrap();
        use nostr_sdk::prelude::*;
        assert!(wraps[0].as_json().len() <= 65_536);
    }

    #[tokio::test]
    async fn a_log_deeper_than_a_relay_page_is_read_whole_across_shared_seconds() {
        let relay = MemoryRelay::new();
        let me = Keys::generate();
        let plane = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        let n = PAGE * 2 + 37;
        for i in 0..n {
            // Three wraps a second, so page edges land mid-second.
            let at_ms = 1_000_000 + (i as u64 / 3) * 1000;
            publish(&relay, &relays(), &ActiveSigner::Keys(me.clone()), me.public_key(), &plane, &[up(&format!("u{i}"), at_ms)], at_ms, None).await.unwrap();
        }
        let whole = |got: Read| {
            let mut uids: Vec<String> = got.updates.iter().map(|f| f.update.uid.clone()).collect();
            uids.sort();
            uids.dedup();
            assert_eq!(uids.len(), n, "every entry, none twice");
            assert_eq!(got.seen.len(), n);
        };
        whole(read(&relay, &relays(), std::slice::from_ref(&plane), &[]).await.unwrap());
        relay.without_reconcile(&relays());
        whole(read(&relay, &relays(), std::slice::from_ref(&plane), &[]).await.unwrap());
    }
}

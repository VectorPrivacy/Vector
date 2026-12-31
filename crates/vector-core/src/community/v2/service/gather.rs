//! A whole plane read in a few round trips, for a joiner who holds none of it yet: each relay
//! names what it has (NIP-77), and every wrap named is downloaded once, several requests at a time.

use std::collections::{HashMap, HashSet};

use futures_util::stream::StreamExt;
use nostr_sdk::prelude::{Event, EventId};

use super::control_sync::FETCH_BATCH;
use super::{stream, Query, Transport, FOLLOW_MAX_PAGES, FOLLOW_PAGE};
use crate::community::transport::{Evidence, ReconcileFail};

/// Downloads one read keeps in flight.
const IN_FLIGHT: usize = 8;

/// Every wrap at `address` that `held` lacks, or `None` when that can't be said: a relay that
/// answers can't name its set to the end, or a wrap one named never came. A joiner judges bans by
/// what this returns, so a gap must send it to read by pages, never pass for the whole.
pub(super) async fn gather<T: Transport + ?Sized>(transport: &T, address: &str, relays: &[String], held: &[(EventId, u64)]) -> Option<Vec<Event>> {
    let Some(reconciler) = transport.reconciler() else { return None };
    let plane = Query { kinds: vec![stream::KIND_WRAP], authors: vec![address.to_string()], ..Default::default() };
    let budget = FOLLOW_MAX_PAGES * FOLLOW_PAGE;
    let named = futures_util::future::join_all(relays.iter().map(|relay| {
        let plane = &plane;
        async move { (relay, reconciler.reconcile(plane, held, relay, budget).await) }
    }))
    .await;
    let mut namers: HashMap<EventId, Vec<&String>> = HashMap::new();
    let mut answered = false;
    for (relay, diff) in &named {
        match diff {
            Ok(diff) if diff.complete => {
                answered = true;
                diff.need.iter().for_each(|id| namers.entry(*id).or_default().push(relay));
            }
            // It can't be read by pages either.
            Err(ReconcileFail::Unreached) => {}
            _ => return None,
        }
    }
    if !answered || namers.len() > budget {
        return None;
    }
    let wanted: HashSet<EventId> = namers.keys().copied().collect();
    let mut out: Vec<Event> = Vec::with_capacity(namers.len());
    let mut got: HashSet<EventId> = HashSet::with_capacity(namers.len());
    // Each id is asked of one relay that named it, and of the next should that one not serve it.
    while !namers.is_empty() {
        let mut shares: HashMap<&String, Vec<EventId>> = HashMap::new();
        for (id, queue) in namers.iter_mut() {
            let Some(at) = (0..queue.len()).min_by_key(|i| shares.get(queue[*i]).map_or(0, Vec::len)) else { continue };
            shares.entry(queue.swap_remove(at)).or_default().push(*id);
        }
        namers.retain(|_, queue| !queue.is_empty());
        let mut asks = Vec::new();
        for (relay, ids) in &shares {
            for chunk in ids.chunks(FETCH_BATCH) {
                let query = Query { ids: chunk.iter().map(EventId::to_hex).collect(), evidence: Evidence::Full, ..plane.clone() };
                asks.push(async move { transport.fetch(&query, std::slice::from_ref(*relay)).await.unwrap_or_default() });
            }
        }
        let mut pages = futures_util::stream::iter(asks).buffer_unordered(IN_FLIGHT);
        while let Some(page) = pages.next().await {
            out.extend(page.into_iter().filter(|e| wanted.contains(&e.id) && got.insert(e.id)));
        }
        namers.retain(|id, _| !got.contains(id));
    }
    (got.len() == wanted.len()).then_some(out)
}

//! Chat-plane volley — the boot paint pass (CONCORD_CHAT_PLANE_VOLLEY_DESIGN.md).
//!
//! Paints every channel's CURRENT-epoch chat plane from stored state in a few
//! batched multi-filter REQs on the shared warm community client. No per-plane
//! clients, no NIP-42 warmups, no dial storms: a cold `fetch_plane` per plane
//! pays a connect + per-relay warmup gauntlet, which is how a 47-channel boot
//! became a 36s crawl. Auth-gating relays contribute nothing to a batch (they
//! CLOSE REQs whose authors aren't the connection's authed key); the planes
//! also live on the non-gating relays, and anything held ONLY by a gating
//! relay still arrives via the verification sweep behind this.
//!
//! Non-authoritative by design: chat planes carry nothing that needs verifying
//! before display. The control plane folds AFTER paint and enforces
//! retroactively (retro-hide revokes a banned member's painted rows). Epochs
//! rotated while offline make these filters return silence — never lies — and
//! the rekey walk behind this repaints the channel under its new epoch.

use std::collections::{HashMap, HashSet};

use futures_util::stream::{FuturesUnordered, StreamExt};
use nostr_sdk::prelude::*;

use crate::community::transport::{Evidence, LiveTransport, Query, Transport};
use crate::community::v2::derive::{channel_group_key, GroupKey};
use crate::community::v2::service::FetchedEvent;
use crate::community::v2::{chat, stream};
use crate::community::{ChannelId, CommunityId, Epoch};
use crate::state::{self};

/// One channel to paint. `since` = the chat's last held message (seconds,
/// minus the caller's slack) so the page carries only genuinely-new wraps.
pub struct PaintTarget {
    pub community_id: CommunityId,
    pub channel_hex: String,
    pub since: Option<u64>,
}

/// Filters per REQ — comfortably under every relay's max_filters cap.
const BATCH_FILTERS: usize = 20;

struct Job {
    community: CommunityId,
    channel_hex: String,
    channel_id: ChannelId,
    /// The read epoch's group: its conversation key opens every plane of the channel.
    group: GroupKey,
    epoch: Epoch,
    since: Option<u64>,
    /// Where a read address's newest stretch ends below a quiet one (unix seconds).
    until: Option<u64>,
    relay_set: usize,
    /// The address fetched: the read plane's, or a restricted Channel's live writer.
    address: PublicKey,
    /// A writer address's epoch, and its keys when this device is a writer.
    writer: Option<(Epoch, Option<Keys>)>,
    /// How the Channel's writers' rules judge what it reads, when it keeps a ledger.
    judge: Option<std::sync::Arc<crate::community::v2::service::Judge>>,
}

impl Job {
    /// Open one wrap fetched for this job, holding what its Channel's rules don't stand behind.
    fn open(&self, wrap: &Event) -> Option<chat::ChatEvent> {
        if wrap.pubkey != self.address {
            return None;
        }
        let wepoch = self.writer.as_ref().map(|(w, _)| *w);
        let opened = match wepoch {
            Some(w) => chat::open_writer_chat_event(wrap, &self.address, w, self.group.conv_key(), &self.channel_id, self.epoch),
            None => chat::open_chat_event(wrap, &self.group, &self.channel_id, self.epoch),
        };
        crate::community::v2::service::judge_arrival(self.judge.as_deref(), &self.community.0, &self.channel_id, wrap, opened.ok()?, wepoch)
    }

    /// The keys a relay that gates reads must see this connection authenticated as.
    fn auth_keys(&self) -> Option<Keys> {
        match &self.writer {
            Some((_, keys)) => keys.clone(),
            None => Some(self.group.keys().clone()),
        }
    }
}

/// Learned from live NIP-42 challenges (streamauth records the KV): a gating
/// relay answers batch REQs with silence no matter what it holds.
fn relay_auth_gating(url: &str) -> bool {
    crate::community::transport::auth_gate_live(url)
}

/// The subset of `relays` currently CONNECTED on the shared client, waiting up
/// to `allowance` for the first one — cold boots dial these sockets moments
/// before the volley needs them.
async fn connected_targets(
    client: &Client,
    relays: &[String],
    allowance: std::time::Duration,
) -> Vec<String> {
    let deadline = crate::rt::time::Instant::now() + allowance;
    loop {
        // A Community's own relays carry no read or write flag, which a plain `relays()` asks for.
        let pool = client.relays().all().await;
        let up: Vec<String> = relays
            .iter()
            .filter(|r| {
                RelayUrl::parse(r)
                    .ok()
                    .and_then(|u| pool.get(&u).map(|rl| rl.status() == RelayStatus::Connected))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        if !up.is_empty() || crate::rt::time::Instant::now() >= deadline {
            return up;
        }
        crate::rt::time::sleep(std::time::Duration::from_millis(150)).await;
    }
}

/// Stage timing + hit counts for the boot log — the volley is a performance
/// feature, and every regression so far was found by reading these.
#[derive(Default)]
pub struct VolleyStats {
    pub batch_ms: u128,
    pub fallback_ms: u128,
    pub batch_events: usize,
    pub fallback_events: usize,
}

/// Paint every target's latest page. Returns `(channel_hex, new)` per channel
/// that gained messages (callers own the logging) plus stage stats.
pub async fn paint_all(targets: Vec<PaintTarget>) -> (Vec<(String, usize)>, VolleyStats) {
    crate::db::scoped(async move {
        let session = crate::db::current_session();
        let mut stats = VolleyStats::default();
        let Some(my_pk) = state::my_public_key() else {
            return (Vec::new(), stats);
        };

        // Group targets per community: one DB load each, current-epoch planes only.
        let mut by_community: Vec<(CommunityId, Vec<PaintTarget>)> = Vec::new();
        for t in targets {
            match by_community.iter_mut().find(|(id, _)| *id == t.community_id) {
                Some((_, v)) => v.push(t),
                None => by_community.push((t.community_id, vec![t])),
            }
        }

        let mut relay_sets: Vec<Vec<String>> = Vec::new();
        let mut jobs: Vec<Job> = Vec::new();
        let mut plane_index: HashMap<PublicKey, usize> = HashMap::new();
        for (cid, ts) in by_community {
            let cid_hex = crate::simd::hex::bytes_to_hex_32(&cid.0);
            if crate::db::community::get_community_dissolved(&cid_hex).unwrap_or(false) {
                continue;
            }
            let Ok(Some(community)) = crate::db::community::load_community_v2(&cid) else {
                continue;
            };
            let mut sorted = community.relays.clone();
            sorted.sort();
            let relay_set = match relay_sets.iter().position(|r| {
                let mut s = r.clone();
                s.sort();
                s == sorted
            }) {
                Some(i) => i,
                None => {
                    relay_sets.push(community.relays.clone());
                    relay_sets.len() - 1
                }
            };
            for t in ts {
                let ch_id = ChannelId(crate::simd::hex::hex_to_bytes_32(&t.channel_hex));
                let Some(ch) = community.channel(&ch_id) else { continue };
                // ONE plane per channel, at the MAX HELD epoch: the community
                // row's epoch fields can lag a rotation the rekey walk already
                // archived, so "current" means the freshest key the DB holds.
                // Older epochs stay the history-pagination system's job.
                let ch_hex = crate::simd::hex::bytes_to_hex_32(&ch.id.0);
                let (group, epoch) = if ch.private {
                    let mut best: Option<(crate::community::Epoch, [u8; 32])> =
                        ch.key.map(|k| (ch.epoch, k));
                    for (ep, k) in
                        crate::db::community::held_epoch_keys(&cid_hex, &ch_hex).unwrap_or_default()
                    {
                        // A private plane is never derived from the root value.
                        if k == community.community_root {
                            continue;
                        }
                        if best.is_none_or(|(be, _)| ep.0 > be.0) {
                            best = Some((ep, k));
                        }
                    }
                    let Some((ep, key)) = best else { continue };
                    (channel_group_key(&key, &ch_id, ep), ep)
                } else {
                    let mut best = (community.root_epoch, community.community_root);
                    for (ep, k) in crate::db::community::held_epoch_keys(
                        &cid_hex,
                        crate::community::SERVER_ROOT_SCOPE_HEX,
                    )
                    .unwrap_or_default()
                    {
                        if ep.0 > best.0 .0 {
                            best = (ep, k);
                        }
                    }
                    (channel_group_key(&best.1, &ch_id, best.0), best.0)
                };
                // A duplicated target would orphan the first job (unroutable) and
                // burn a fallback dial — first derivation wins.
                if plane_index.contains_key(&group.pk()) {
                    continue;
                }
                let judge = crate::community::v2::service::Judge::of(&community, ch).map(std::sync::Arc::new);
                let writer = ch.writers.as_ref().and_then(|l| l.current_writer()).and_then(|(we, pk)| PublicKey::from_slice(&pk).ok().map(|a| (we, a)));
                if let Some((wepoch, address)) = writer.filter(|(_, a)| !plane_index.contains_key(a)) {
                    let keys = crate::community::v2::service::live_writer_of(&community, ch).filter(|(e, ..)| *e == wepoch).map(|(_, _, g)| g.keys().clone());
                    plane_index.insert(address, jobs.len());
                    jobs.push(Job {
                        community: t.community_id,
                        channel_hex: t.channel_hex.clone(),
                        channel_id: ch_id,
                        group: group.clone(),
                        epoch,
                        since: t.since,
                        until: None,
                        relay_set,
                        address,
                        writer: Some((wepoch, keys)),
                        judge: judge.clone(),
                    });
                }
                // The read address only where it took anything: a Locked run's quiet span is skipped,
                // and nothing at all is asked of it when everything since the paint is quiet.
                let now = crate::clock::now_secs().saturating_mul(1000);
                let range = ch.writers.as_ref().map_or(Some((0, now)), |l| l.read_range(now));
                let Some((floor, top)) = range else { continue };
                let since = t.since.max((floor > 0).then_some(floor / 1000));
                let until = (top < now).then_some(top / 1000);
                if since.zip(until).is_some_and(|(s, u)| s > u) {
                    continue;
                }
                plane_index.insert(group.pk(), jobs.len());
                jobs.push(Job {
                    community: t.community_id,
                    channel_hex: t.channel_hex,
                    channel_id: ch_id,
                    address: group.pk(),
                    group,
                    epoch,
                    since,
                    until,
                    relay_set,
                    writer: None,
                    judge,
                });
            }
        }
        if jobs.is_empty() {
            return (Vec::new(), stats);
        }

        // One multi-filter REQ per ≤BATCH_FILTERS jobs per relay, all concurrent,
        // all on the shared warm client. Callers pass targets recency-first and
        // job order preserves it, so the hottest channels ride the first batches.
        let mut by_set: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, j) in jobs.iter().enumerate() {
            by_set.entry(j.relay_set).or_default().push(i);
        }
        let batch_start = web_time::Instant::now();
        // Register every job's plane key BEFORE any relay contact: gating relays
        // serve a multi-author REQ only when EVERY author is authed on the
        // connection (proven live: all-authed → EOSE; partial → CLOSED), and the
        // responder auths exactly the registered set.
        crate::community::v2::streamauth::register(jobs.iter().filter_map(Job::auth_keys));
        let shared = LiveTransport::warm_client(
            relay_sets.iter().flat_map(|r| r.iter().cloned()).collect::<Vec<_>>().as_slice(),
            std::time::Duration::from_secs(4),
        )
        .await
        .ok();

        // Per-set pipelines: each set gates on its own first live socket, then
        // fires its filter chunks — independent, so a dead-only set's allowance
        // never holds another set's filters hostage.
        let fetch_budget = crate::relay_request_timeout(std::time::Duration::from_secs(4));
        let mut fetches = FuturesUnordered::new();
        for (set, idxs) in by_set {
            // A reader holds no key to authenticate as a writer address, and a gating relay fails
            // a whole filter set over one plane it can't: those ride their own chunks.
            let (authed, keyless): (Vec<usize>, Vec<usize>) = idxs.into_iter().partition(|&i| jobs[i].auth_keys().is_some());
            let chunks: Vec<Vec<Filter>> = authed
                .chunks(BATCH_FILTERS)
                .chain(keyless.chunks(BATCH_FILTERS))
                .map(|chunk| {
                    chunk
                        .iter()
                        .map(|&i| {
                            let j = &jobs[i];
                            Query {
                                kinds: vec![stream::KIND_WRAP],
                                authors: vec![j.address.to_hex()],
                                since: j.since,
                                until: j.until,
                                limit: Some(50),
                                ..Default::default()
                            }
                            .to_filter()
                        })
                        .collect()
                })
                .collect();
            let relays = relay_sets[set].clone();
            let client = shared.clone();
            fetches.push(async move {
                let Some(client) = client else {
                    return (set, Vec::new(), Vec::new(), false);
                };
                let live =
                    connected_targets(&client, &relays, std::time::Duration::from_millis(2500)).await;
                if live.is_empty() {
                    return (set, live, Vec::new(), false);
                }
                // Prime the AUTH gate on live gating relays so the mass batch is
                // served there too — priming must be COMPLETE before the REQ (one
                // unauthenticated plane fails the whole filter set).
                let gating_live: Vec<String> = live
                    .iter()
                    .filter(|r| relay_auth_gating(r))
                    .cloned()
                    .collect();
                if !gating_live.is_empty() {
                    crate::community::v2::streamauth::prime_auth(&client, &gating_live).await;
                }
                let mut evs: Vec<Event> = Vec::new();
                // Bounded width: chunk×relay all-at-once can blow past a relay's
                // subscription cap (strfry default 20) alongside the DM walk,
                // realtime subs, and the hot lane — overflow CLOSEs read as
                // coverage failure and trigger the very fallback this avoids.
                let client_ref = &client;
                let mut per = futures_util::stream::iter(chunks.iter().flat_map(|chunk| {
                    live.iter().map(move |r| {
                        let c = client_ref.clone();
                        let f = chunk.clone();
                        let r = r.clone();
                        async move {
                            let res = crate::community::transport::fetch_relay_eose_filters(
                                &c, &r, f, fetch_budget,
                            )
                            .await;
                            (r, res)
                        }
                    })
                }).collect::<Vec<_>>())
                .buffer_unordered(6);
                // The set is COVERED only when EVERY live relay EOSE'd every
                // chunk — then batch silence is authoritative everywhere. One
                // open relay's EOSE must not mask a gating relay whose priming
                // failed (its CLOSED hides events only it holds); any shortfall
                // keeps the per-plane fallback in play for this set.
                let mut ok_chunks: HashMap<String, usize> = HashMap::new();
                while let Some((r, res)) = per.next().await {
                    if let Ok(batch) = res {
                        *ok_chunks.entry(r).or_insert(0) += 1;
                        evs.extend(batch);
                    }
                }
                let covered = !live.is_empty()
                    && live
                        .iter()
                        .all(|r| ok_chunks.get(r).copied().unwrap_or(0) == chunks.len());
                (set, live, evs, covered)
            });
        }

        // Route each wrap to its job by plane author as sets complete, and
        // INGEST each set's pages immediately — the hottest channels paint the
        // moment their batch lands instead of waiting out the slowest set and
        // the fallback stage.
        let mut live_by_set: HashMap<usize, Vec<String>> = HashMap::new();
        let mut covered_sets: HashSet<usize> = HashSet::new();
        let mut seen_wraps: HashSet<EventId> = HashSet::new();
        let mut ingested: HashSet<usize> = HashSet::new();
        let mut painted: Vec<(String, usize)> = Vec::new();
        while let Some((set, live, evs, covered)) = fetches.next().await {
            // Each set is a page to open and persist. Once the user has moved
            // on there is nobody to paint for, so stop rather than decrypt the
            // rest of the boot for a screen that is gone.
            if session.stopped() {
                break;
            }
            live_by_set.insert(set, live);
            if covered {
                covered_sets.insert(set);
            }
            let mut pages: HashMap<usize, Vec<FetchedEvent>> = HashMap::new();
            for wrap in evs {
                if !seen_wraps.insert(wrap.id) {
                    continue;
                }
                let Some(&job_idx) = plane_index.get(&wrap.pubkey) else { continue };
                let j = &jobs[job_idx];
                if let Some(event) = j.open(&wrap) {
                    stats.batch_events += 1;
                    pages.entry(job_idx).or_default().push(FetchedEvent { event, epoch: j.epoch, wrap: Some(wrap.clone()) });
                }
            }
            for (job_idx, mut page) in pages {
                page.sort_by_key(|f| f.event.opened().at_ms);
                let new = crate::VectorCore::v2_ingest_chat_page(
                    &jobs[job_idx].channel_hex,
                    my_pk,
                    session.clone(),
                    page,
                )
                .await;
                ingested.insert(job_idx);
                if new > 0 {
                    painted.push((jobs[job_idx].channel_hex.clone(), new));
                }
            }
        }
        stats.batch_ms = batch_start.elapsed().as_millis();
        let fallback_start = web_time::Instant::now();

        // Second barrel: jobs the batch couldn't see. When the only LIVE relay in
        // a set is auth-gating (Ditto serves plane reads solely to a connection
        // authed AS the plane), batches get protocol-correct silence — fetch_plane
        // pays the per-plane authed connection through its pool instead. Quiet
        // channels cost one pooled round trip; the breaker keeps dead relays from
        // taxing the warmups.
        let transport = LiveTransport::with_timeout(std::time::Duration::from_secs(4));
        // One KV read per relay, not three per missed job.
        let gating: HashSet<String> = live_by_set
            .values()
            .flat_map(|v| v.iter())
            .filter(|r| relay_auth_gating(r))
            .cloned()
            .collect();
        let missed: Vec<(usize, nostr_sdk::prelude::Keys, Query, Vec<String>)> = jobs
            .iter()
            .enumerate()
            .filter(|(idx, j)| {
                if ingested.contains(idx) {
                    return false;
                }
                // A covered set's batch silence IS the answer (a relay we authed
                // against EOSE'd every chunk): quiet channel, nothing to confirm.
                if covered_sets.contains(&j.relay_set) {
                    return false;
                }
                // NO live relay: nothing can answer at any price — the reconnect
                // catch-up owns the channel when its relays return.
                let live = live_by_set.get(&j.relay_set).map(Vec::as_slice).unwrap_or(&[]);
                if live.is_empty() {
                    return false;
                }
                // Every live relay gates: batch silence proved nothing.
                if live.iter().all(|r| gating.contains(r.as_str())) {
                    return true;
                }
                // A live OPEN relay answered with silence — usually a quiet
                // channel, but a flaky relay can hold HOLES (missed publishes),
                // so recently-active channels still confirm against a live gating
                // relay. Dormant ones trust the batch.
                const RECENT_SECS: u64 = 7 * 24 * 3600;
                let now = crate::clock::now_secs();
                j.since.is_some_and(|s| now.saturating_sub(s) < RECENT_SECS)
                    && live.iter().any(|r| gating.contains(r.as_str()))
            })
            .filter_map(|(idx, j)| {
                // The fallback authenticates as the plane; a reader holds no writer key.
                let keys = j.auth_keys()?;
                let q = Query {
                    kinds: vec![stream::KIND_WRAP],
                    authors: vec![j.address.to_hex()],
                    since: j.since,
                    until: j.until,
                    limit: Some(50),
                    // Declared intent — fetch_plane does not consult evidence
                    // yet (#370); its 4s transport bound is the effective limit.
                    evidence: Evidence::Fast,
                    ..Default::default()
                };
                // Confirmations go to the gating relays only — the open ones
                // already answered this job in the batch.
                let live = live_by_set.get(&j.relay_set).map(Vec::as_slice).unwrap_or(&[]);
                let gate_targets: Vec<String> =
                    live.iter().filter(|r| gating.contains(r.as_str())).cloned().collect();
                let targets = if gate_targets.is_empty() { live.to_vec() } else { gate_targets };
                Some((idx, keys, q, targets))
            })
            .collect();
        let fallback_pages: Vec<(usize, Vec<Event>)> = futures_util::stream::iter(missed)
            .map(|(idx, keys, q, relays)| {
                let t = &transport;
                async move { (idx, t.fetch_plane(&keys, &q, &relays).await.map(|p| p.events).unwrap_or_default()) }
            })
            .buffer_unordered(24)
            .collect()
            .await;
        let mut fb_pages: HashMap<usize, Vec<FetchedEvent>> = HashMap::new();
        for (job_idx, evs) in fallback_pages {
            if session.stopped() {
                break;
            }
            let j = &jobs[job_idx];
            for wrap in evs {
                if !seen_wraps.insert(wrap.id) {
                    continue;
                }
                if let Some(event) = j.open(&wrap) {
                    stats.fallback_events += 1;
                    fb_pages.entry(job_idx).or_default().push(FetchedEvent { event, epoch: j.epoch, wrap: Some(wrap.clone()) });
                }
            }
        }
        for (job_idx, mut page) in fb_pages {
            page.sort_by_key(|f| f.event.opened().at_ms);
            let new = crate::VectorCore::v2_ingest_chat_page(
                &jobs[job_idx].channel_hex,
                my_pk,
                session.clone(),
                page,
            )
            .await;
            if new > 0 {
                painted.push((jobs[job_idx].channel_hex.clone(), new));
            }
        }
        stats.fallback_ms = fallback_start.elapsed().as_millis();
        (painted, stats)
    })
    .await
}

//! A send counts as sent on its first relay OK. The relays that hadn't taken it are kept
//! here and given the identical wrap until each has it, across restarts: a recipient may
//! read only the ones that missed it.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use nostr_sdk::prelude::*;

use crate::db::wrap_outbox as store;
use crate::inbox_relays::{normalize_relay_url, spawn_tracked_publish};
use crate::ClientRelayExt;

/// The first try waits out the publishes still in flight.
const FIRST_DELAY_SECS: u64 = 20;
const BACKOFF_SECS: [u64; 5] = [30, 60, 180, 600, 1800];
/// NIP-59 backdates a wrap up to two days, so this is as long as any catch-up would look.
const GIVE_UP_SECS: u64 = 48 * 3600;
const BATCH: usize = 32;
const NUDGE_EVERY_SECS: u64 = 15;
/// A wrap expiring this soon is a live signal, stale by any later try.
const WORTH_KEEPING_SECS: u64 = 120;

pub(crate) type Publish = crate::rt::JoinHandle<(RelayUrl, Result<EventId, String>)>;

#[derive(Default)]
struct Worker {
    running: AtomicBool,
    nudged_at: AtomicU64,
    wake: tokio::sync::Notify,
}

struct Key;

fn worker() -> std::sync::Arc<Worker> {
    crate::db::current_session().scoped::<Key, Worker>()
}

/// Whether the relay's answer will be the same every time it is asked.
fn refused_for_good(error: &str) -> bool {
    ["blocked:", "invalid:", "restricted:", "pow:"].iter().any(|p| error.contains(p))
}

fn settled(url: &RelayUrl, result: &Result<EventId, String>) -> Option<String> {
    match result {
        Ok(_) => Some(url.to_string()),
        Err(e) if refused_for_good(e) || e.contains("duplicate:") => Some(url.to_string()),
        Err(_) => None,
    }
}

/// `targeted` less those in `done` still need `wrap`. `in_flight` are publishes already
/// running, struck off as they land.
pub(crate) fn owe(wrap: &Event, targeted: &[String], done: &[String], in_flight: Vec<Publish>) {
    let done: Vec<String> = done.iter().map(|u| normalize_relay_url(u)).collect();
    let owed: Vec<String> = targeted.iter().filter(|u| !done.contains(&normalize_relay_url(u))).cloned().collect();
    let brief = wrap.tags.expiration().is_some_and(|at| at.as_secs() < crate::clock::now_secs() + WORTH_KEEPING_SECS);
    if owed.is_empty() || brief {
        return;
    }
    let wrap_id = wrap.id.to_hex();
    let next_at = crate::clock::now_secs() + FIRST_DELAY_SECS;
    if let Err(e) = store::put(&wrap_id, &wrap.as_json(), &owed, next_at) {
        crate::log_warn!("[Outbox] {e}");
        return;
    }
    if !in_flight.is_empty() {
        crate::db::spawn_bound(async move {
            use futures_util::stream::{FuturesUnordered, StreamExt};
            let mut publishes: FuturesUnordered<_> = in_flight.into_iter().collect();
            while let Some(joined) = publishes.next().await {
                let Ok((url, result)) = joined else { continue };
                if let Some(url) = settled(&url, &result) {
                    let _ = store::settle(&wrap_id, &[url]);
                }
            }
        });
    }
    start();
    worker().wake.notify_one();
}

/// Stop delivering these: their message is being deleted.
pub fn cancel(wraps: impl IntoIterator<Item = EventId>) {
    let ids: Vec<String> = wraps.into_iter().map(|id| id.to_hex()).collect();
    if let Err(e) = store::remove(&ids) {
        crate::log_warn!("[Outbox] {e}");
    }
}

/// A relay came back: try what is queued now rather than at its next turn.
pub fn nudge() {
    let w = worker();
    let now = crate::clock::now_secs();
    if now.saturating_sub(w.nudged_at.swap(now, Ordering::SeqCst)) < NUDGE_EVERY_SECS {
        return;
    }
    if store::hurry().is_ok_and(|n| n > 0) {
        w.wake.notify_one();
    }
}

/// Run this account's queue. Once per session.
pub fn start() {
    let w = worker();
    if w.running.swap(true, Ordering::SeqCst) {
        return;
    }
    crate::db::spawn_bound(async move {
        while !crate::db::session_stopped() {
            run_due().await;
            let now = crate::clock::now_secs();
            // A row still due after a pass means no client yet, or more than one batch.
            let wait = match store::next_at() {
                Ok(Some(at)) => at.saturating_sub(now).max(2),
                _ => 600,
            };
            let _ = crate::rt::time::timeout(Duration::from_secs(wait), w.wake.notified()).await;
        }
    });
}

/// Give every due wrap to the relays that still lack it.
pub(crate) async fn run_due() {
    let Some(client) = crate::state::nostr_client() else { return };
    let now = crate::clock::now_secs();
    let due = match store::due(now, BATCH) {
        Ok(due) => due,
        Err(_) => return,
    };
    let mut jobs = Vec::new();
    for owed in due {
        let event = crate::event_json::event(&owed.wrap_json).ok().filter(|event| {
            event.tags.expiration().is_none_or(|at| at.as_secs() > now)
        });
        match event {
            Some(event) if now.saturating_sub(owed.created_at) < GIVE_UP_SECS => jobs.push((owed, event)),
            _ => {
                let _ = store::remove(std::slice::from_ref(&owed.wrap_id));
            }
        }
    }
    if jobs.is_empty() {
        return;
    }

    // Relays outside the pool are a recipient's: dialled once for the whole pass, then dropped.
    let mut relays = std::collections::HashMap::<String, Relay>::new();
    let mut added: Vec<RelayUrl> = Vec::new();
    for url in jobs.iter().flat_map(|(owed, _)| owed.relays.iter()) {
        let key = normalize_relay_url(url);
        if relays.contains_key(&key) || crate::transport::refusal(url).is_some() {
            continue;
        }
        let pooled = matches!(client.relay(url.as_str()).await, Ok(Some(_)));
        if !pooled
            && client
                .add_managed_relay(url.as_str())
                .capabilities(nostr_sdk::prelude::RelayCapabilities::WRITE)
                .await
                .is_err()
        {
            continue;
        }
        if let Ok(Some(relay)) = client.relay(url.as_str()).await {
            if !pooled {
                relay.connect();
                added.push(relay.url().clone());
            }
            relays.insert(key, relay);
        }
    }

    let publishes = jobs.into_iter().map(|(owed, event)| {
        let targets: Vec<(RelayUrl, Relay)> = owed
            .relays
            .iter()
            .filter_map(|u| relays.get(&normalize_relay_url(u)))
            .map(|r| (r.url().clone(), r.clone()))
            .collect();
        async move {
            let done: Vec<String> = futures_util::future::join_all(spawn_tracked_publish(targets, event))
                .await
                .into_iter()
                .filter_map(|joined| joined.ok())
                .filter_map(|(url, result)| settled(&url, &result))
                .collect();
            (owed, done)
        }
    });
    for (owed, done) in futures_util::future::join_all(publishes).await {
        let _ = store::settle(&owed.wrap_id, &done);
        let wait = BACKOFF_SECS[(owed.attempts as usize).min(BACKOFF_SECS.len() - 1)];
        let _ = store::retry_at(&owed.wrap_id, owed.attempts + 1, crate::clock::now_secs() + wait);
    }
    for url in &added {
        let _ = client.remove_relay(url).await;
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    use crate::event_ext::FinalizeOnClock;
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        let tmp = tempfile::tempdir().unwrap();
        let npub = Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(tmp.path().join(&npub)).unwrap();
        crate::db::set_app_data_dir(tmp.path().to_path_buf());
        crate::db::set_current_account(npub.clone()).unwrap();
        crate::db::init_database(&npub).unwrap();
        // The tests drive the queue themselves.
        worker().running.store(true, Ordering::SeqCst);
        (tmp, guard)
    }

    /// A relay that refuses its first `refusals` events with `reason`, then takes them,
    /// recording every id it was handed.
    async fn relay(refusals: usize, reason: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let log = seen.clone();
        // spawn-detached: the test's own relay.
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let log = log.clone();
                // spawn-detached: one test connection.
                tokio::spawn(async move {
                    let Ok(mut ws) = tokio_tungstenite::accept_async(stream).await else { return };
                    while let Some(Ok(msg)) = ws.next().await {
                        let Message::Text(text) = msg else { continue };
                        let v: serde_json::Value = serde_json::from_str(text.as_str()).unwrap();
                        if v[0] != "EVENT" {
                            continue;
                        }
                        let id = v[1]["id"].as_str().unwrap().to_string();
                        let taken = {
                            let mut log = log.lock().unwrap();
                            log.push(id.clone());
                            log.len() > refusals
                        };
                        let reply = serde_json::json!(["OK", id, taken, if taken { "" } else { reason }]);
                        let _ = ws.send(Message::text(reply.to_string())).await;
                    }
                });
            }
        });
        (url, seen)
    }

    fn queued() -> Vec<store::Owed> {
        store::due(u64::MAX >> 1, 100).unwrap()
    }

    fn wrap(expires: Option<u64>) -> Event {
        let mut builder = EventBuilder::new(Kind::GiftWrap, "sealed");
        if let Some(at) = expires {
            builder = builder.tag(Tag::expiration(Timestamp::from_secs(at)));
        }
        builder.finalize_on_clock(&Keys::generate()).unwrap()
    }

    async fn until(mut done: impl FnMut() -> bool) -> bool {
        for _ in 0..200 {
            if done() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        false
    }

    #[tokio::test]
    async fn a_relay_that_missed_a_sent_wrap_is_given_it_again() {
        let (_tmp, _guard) = init_test_db();
        let (up, _) = relay(0, "").await;
        let (flaky, flaky_seen) = relay(1, "error: busy").await;
        let client = Client::default();
        crate::state::set_nostr_client(client.clone());
        let peer = Keys::generate().public_key();
        crate::inbox_relays::seed_inbox_relays_for_test(peer, &[up.as_str(), flaky.as_str()]);

        let event = wrap(None);
        let targets = crate::inbox_relays::resolve_gift_wrap_targets(&client, &peer).await;
        let sent = crate::inbox_relays::publish_gift_wrap_to_targets(&client, &targets, &event).await.unwrap();
        assert_eq!(sent.success.len(), 1, "one OK is enough to call it sent");
        assert!(until(|| flaky_seen.lock().unwrap().len() == 1).await);
        crate::inbox_relays::teardown_gift_wrap_targets(&client, &targets).await;
        let owed = queued();
        assert_eq!(owed.len(), 1);
        assert_eq!(owed[0].relays, vec![flaky.clone()], "only the one that lacks it");

        store::hurry().unwrap();
        run_due().await;
        assert_eq!(*flaky_seen.lock().unwrap(), vec![event.id.to_hex(); 2], "the identical wrap");
        assert!(queued().is_empty());
        assert!(client.relays().await.is_empty(), "a recipient's relays are not kept");

        client.shutdown().await;
        crate::state::take_nostr_client();
    }

    #[tokio::test]
    async fn a_relay_that_will_never_take_it_is_not_asked_again() {
        let (_tmp, _guard) = init_test_db();
        let (never, seen) = relay(usize::MAX, "blocked: no gift wraps").await;
        let client = Client::default();
        crate::state::set_nostr_client(client.clone());

        owe(&wrap(None), std::slice::from_ref(&never), &[], Vec::new());
        store::hurry().unwrap();
        run_due().await;
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert!(queued().is_empty());

        client.shutdown().await;
        crate::state::take_nostr_client();
    }

    #[tokio::test]
    async fn an_unreachable_relay_stays_owed_until_cancelled_or_expired() {
        let (_tmp, _guard) = init_test_db();
        let client = Client::default();
        crate::state::set_nostr_client(client.clone());
        let dead = vec!["ws://127.0.0.1:1".to_string()];

        let kept = wrap(None);
        owe(&kept, &dead, &[], Vec::new());
        owe(&wrap(Some(crate::clock::now_secs() + 30)), &dead, &[], Vec::new());
        assert_eq!(queued().len(), 1, "a short-lived signal is not kept");
        let expired = wrap(Some(1));
        store::put(&expired.id.to_hex(), &expired.as_json(), &dead, 0).unwrap();
        store::hurry().unwrap();
        run_due().await;
        let owed = queued();
        assert_eq!(owed.iter().map(|o| o.wrap_id.clone()).collect::<Vec<_>>(), vec![kept.id.to_hex()], "the expired one is let go");
        assert_eq!(owed[0].attempts, 1);
        assert!(store::next_at().unwrap().unwrap() > crate::clock::now_secs(), "and waits its turn");

        cancel([kept.id]);
        assert!(queued().is_empty());

        client.shutdown().await;
        crate::state::take_nostr_client();
    }
}

//! A DM catch-up from wraps to rows: what `dm_catchup::absorb` does with a relay's answer.

use std::time::{Duration, Instant};

use nostr_sdk::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use vector_core::event_handler::{self, BatchingPersist, NoOpEventHandler};

const PEERS: usize = 8;

/// `VECTOR_BENCH_DMS` wraps (4,000 unless set) opened, committed and stored, split by stage.
/// One run a process: compare builds by alternating them.
pub fn catch_up() {
    let n: usize = std::env::var("VECTOR_BENCH_DMS").ok().and_then(|v| v.parse().ok()).unwrap_or(4_000);
    let me = Keys::generate();
    let peers: Vec<Keys> = (0..PEERS).map(|_| Keys::generate()).collect();
    let line = "Did you see the \"new\" build? It's fast. https://vectorapp.io/?a=1&b=2\n";
    let wraps: Vec<Event> = (0..n)
        .map(|i| {
            let from = &peers[i % PEERS];
            let text = match i % 10 {
                0..=5 => line[..30].to_string(),
                6..=8 => line.repeat(2),
                _ => line.repeat(16),
            };
            let tags = vec![Tag::parse(["p", &me.public_key().to_hex()]).unwrap()];
            let rumor = EventBuilder::new(Kind::PrivateDirectMessage, format!("{text}{i}"))
                .tags(tags)
                .finalize_unsigned(from.public_key());
            GiftWrapBuilder::new(me.public_key(), rumor).finalize(from).unwrap()
        })
        .collect();

    let root = tempfile::tempdir().expect("tempdir");
    crate::open_account(root.path(), &me.public_key().to_bech32().unwrap());
    vector_core::state::MY_SECRET_KEY.store_from_keys(&me, &[&vector_core::ENCRYPTION_KEY]);
    vector_core::state::set_my_public_key(me.public_key());
    let my_pk = me.public_key();

    crate::multi_thread().block_on(async {
        let t = Instant::now();
        for chunk in wraps.chunks(event_handler::UNWRAP_BATCH) {
            std::hint::black_box(vector_core::signer::unwrap_gift_wraps(&chunk.iter().collect::<Vec<_>>()).await);
        }
        let unwrap = t.elapsed();

        let handler = NoOpEventHandler;
        let batcher = BatchingPersist::new(&handler);
        let (mut prepare, mut commit, mut flush) = (std::time::Duration::ZERO, std::time::Duration::ZERO, std::time::Duration::ZERO);
        let total = Instant::now();
        let mut new = 0usize;
        for chunk in wraps.chunks(event_handler::UNWRAP_BATCH) {
            let t = Instant::now();
            let prepared = event_handler::prepare_events(chunk, my_pk).await;
            prepare += t.elapsed();
            for p in prepared {
                let t = Instant::now();
                new += event_handler::commit_prepared_event(p, true, &batcher).await as usize;
                commit += t.elapsed();
                if batcher.buffered() >= 100 {
                    let t = Instant::now();
                    batcher.flush().await;
                    flush += t.elapsed();
                }
            }
        }
        let t = Instant::now();
        batcher.flush().await;
        flush += t.elapsed();
        let total = total.elapsed();
        assert_eq!(new, n, "every wrap is a new message");
        let us = |d: std::time::Duration| d.as_secs_f64() * 1e6 / n as f64;
        println!(
            "{n} wraps: total {:.0} ms ({:.1} us each) | prepare {:.1} commit {:.1} flush {:.1} us each | unwrap alone {:.1} us each | peak RSS {} MB",
            total.as_secs_f64() * 1e3,
            us(total),
            us(prepare),
            us(commit),
            us(flush),
            us(unwrap),
            peak_rss_mb(),
        );
    });
}

/// A whole catch-up of `VECTOR_BENCH_DMS` wraps (4,000 unless set) from one relay that is
/// `VECTOR_BENCH_RTT_MS` away (150 unless set): reconciliation, the fetches and the storing.
pub fn over_distance() {
    let n: usize = std::env::var("VECTOR_BENCH_DMS").ok().and_then(|v| v.parse().ok()).unwrap_or(4_000);
    let rtt: u64 = std::env::var("VECTOR_BENCH_RTT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let me = Keys::generate();
    let peers: Vec<Keys> = (0..PEERS).map(|_| Keys::generate()).collect();
    let wraps: Vec<Event> = (0..n)
        .map(|i| {
            let from = &peers[i % PEERS];
            let rumor = EventBuilder::new(Kind::PrivateDirectMessage, format!("see you at eight, then {i}"))
                .tags([Tag::public_key(me.public_key())])
                .finalize_unsigned(from.public_key());
            GiftWrapBuilder::new(me.public_key(), rumor).finalize(from).unwrap()
        })
        .collect();

    let root = tempfile::tempdir().expect("tempdir");
    crate::open_account(root.path(), &me.public_key().to_bech32().unwrap());
    vector_core::state::MY_SECRET_KEY.store_from_keys(&me, &[&vector_core::ENCRYPTION_KEY]);
    vector_core::state::set_my_public_key(me.public_key());
    vector_core::transport::set_preference(Some(vector_core::transport::Kind::Clearnet));

    crate::multi_thread().block_on(async {
        let relay = nostr_sdk::local_relay::LocalRelay::new();
        relay.run().await.expect("relay");
        for w in wraps {
            relay.add_event(w).await.expect("seed");
        }
        let direct = relay.url().await.to_string();
        let far = delayed(direct.trim_start_matches("ws://").trim_end_matches('/').to_string(), Duration::from_millis(rtt) / 2).await;
        let client = Client::default();
        client.add_relay(far.as_str()).await.expect("add");
        client.connect().and_wait(Duration::from_secs(10)).await;
        vector_core::state::set_nostr_client(client);

        let handler = NoOpEventHandler;
        let batcher = BatchingPersist::new(&handler);
        let opts = vector_core::dm_catchup::Opts { bootstrap: true, is_new: false, only: None };
        let t = Instant::now();
        let report = vector_core::dm_catchup::catch_up(&opts, &batcher, |p, is_new| event_handler::commit_prepared_event(p, is_new, &batcher)).await;
        batcher.flush().await;
        let took = t.elapsed();
        assert_eq!((report.fetched, report.incomplete.len()), (n, 0), "every wrap came down");
        println!("{n} wraps, {rtt} ms away: caught up in {:.2} s | peak RSS {} MB", took.as_secs_f64(), peak_rss_mb());
    });
}

/// A loopback door to `to` that holds every byte `each_way` before passing it on, in order.
async fn delayed(to: String, each_way: Duration) -> String {
    let door = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("ws://{}", door.local_addr().expect("addr"));
    // spawn-detached: the bench's own wire, gone with its runtime.
    tokio::spawn(async move {
        while let Ok((near, _)) = door.accept().await {
            let far = tokio::net::TcpStream::connect(&to).await.expect("relay");
            let ((nr, nw), (fr, fw)) = (near.into_split(), far.into_split());
            for (mut from, mut into) in [(nr, fw), (fr, nw)] {
                let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(tokio::time::Instant, Vec<u8>)>();
                // spawn-detached: one direction's reader.
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 64 * 1024];
                    while let Ok(n @ 1..) = from.read(&mut buf).await {
                        if tx.send((tokio::time::Instant::now() + each_way, buf[..n].to_vec())).is_err() {
                            break;
                        }
                    }
                });
                // spawn-detached: its writer.
                tokio::spawn(async move {
                    while let Some((due, bytes)) = rx.recv().await {
                        tokio::time::sleep_until(due).await;
                        if into.write_all(&bytes).await.is_err() {
                            break;
                        }
                    }
                });
            }
        }
    });
    url
}

fn peak_rss_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmHWM:"))?.split_whitespace().nth(1)?.parse::<u64>().ok())
        .map_or(0, |kb| kb / 1024)
}


//! Delegates: a scrobbler, game server or bot that publishes this account's activities with its
//! own slot, holding the audience seeds and never the nsec. A delegate slot carries no status, so
//! it never makes the account look online; its activities show only beside a live device.

use std::time::Duration;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};

use super::keys::{Audience, Seed};
use super::wire::{self, Activity, Content};

#[derive(Serialize, Deserialize)]
struct Token {
    v: u8,
    seeds: Vec<(Audience, String)>,
    relays: Vec<String>,
}

/// The token for this account's current seeds. A re-seed invalidates it.
pub fn token() -> Option<String> {
    let cfg = super::config::load()?;
    let seeds = Audience::ALL
        .into_iter()
        .filter_map(|a| Some((a, crate::simd::hex::bytes_to_hex_string(cfg.seed(a)?.as_bytes()))))
        .collect();
    let relays = crate::state::TRUSTED_RELAYS.iter().take(3).map(|s| s.to_string()).collect();
    let json = serde_json::to_vec(&Token { v: 1, seeds, relays }).ok()?;
    Some(crate::simd::base64::URL_SAFE_NO_PAD.encode_to_string(json))
}

/// A process publishing on someone's behalf.
pub struct Delegate {
    seeds: Vec<(Audience, Seed)>,
    relays: Vec<String>,
    slot: String,
    client: Client,
    n: std::sync::atomic::AtomicU64,
}

impl Delegate {
    pub async fn new(token: &str) -> Result<Delegate, String> {
        let raw = crate::simd::base64::URL_SAFE_NO_PAD.decode_to_vec(token.trim()).map_err(|e| e.to_string())?;
        let t: Token = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
        let seeds = t
            .seeds
            .into_iter()
            .filter_map(|(a, hex)| Some((a, Seed::from_bytes(super::keys::unhex(&hex)?.try_into().ok()?))))
            .collect::<Vec<_>>();
        if seeds.is_empty() {
            return Err("the token holds no seeds".into());
        }
        let client = crate::apply_transport(ClientBuilder::new(), crate::transport::Lane::Shared).build();
        for r in &t.relays {
            let _ = client.add_relay(r.as_str()).reconnect(true).await;
        }
        client.connect().await;
        let mut b = [0u8; 8];
        rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
        Ok(Delegate { seeds, relays: t.relays, slot: crate::simd::hex::bytes_to_hex_string(&b), client, n: 0.into() })
    }

    /// Publish `activities` (empty clears them). Call again within 12 minutes to keep them up.
    pub async fn set(&self, activities: Vec<Activity>) -> Result<(), String> {
        let n = self.n.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let now_s = crate::clock::now_secs();
        let act: Vec<Activity> = activities.into_iter().filter_map(Activity::sanitized).take(4).collect();
        let content = Content { v: 1, dev: Some("delegate".into()), off: act.is_empty(), act, ..Default::default() };
        for (a, seed) in &self.seeds {
            if *a == Audience::Dot {
                continue;
            }
            let day = seed.publish_day(now_s);
            let ttl = if content.off { wire::GONE_SECS } else { wire::EXPIRY_SECS };
            let ev = wire::slot_event(&seed.day_keys(day), &seed.view(), day, &self.slot, n, &content, now_s, ttl)?;
            crate::transport_aware(self.client.send_event(&ev)).to(self.relays.clone()).await.map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Keep `activities` up until the future is dropped.
    pub async fn hold(&self, activities: Vec<Activity>) {
        loop {
            if let Err(e) = self.set(activities.clone()).await {
                crate::log_warn!("[Presence] delegate publish failed: {e}");
            }
            crate::rt::time::sleep(Duration::from_secs(5 * 60)).await;
        }
    }
}

//! Cutting people off. Holding a seed lets a viewer derive every future day's key, so a block,
//! hide or leave bumps that audience's generation. Contacts who remain get the new key in one
//! envelope signed by the old key (an entry each, sealed under the conversation key); Communities
//! that remain get fresh cards. The old slot is replaced once the envelope has had time to land.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nostr_sdk::prelude::*;

use crate::event_ext::FinalizeOnClock;

use super::keys::{self, Audience, ViewKey};
use super::wire::{self, Grant};

/// Re-seeds asked for within this window run as one.
pub const COALESCE: Duration = Duration::from_secs(60);
/// How long remaining viewers have to switch before the old key's slot is replaced.
pub const GRACE: Duration = Duration::from_secs(30);
/// How long an envelope stays on the relays for contacts who were offline.
pub(super) const ENVELOPE_TTL_SECS: u64 = 30 * 86_400;

#[derive(Default)]
struct Pending(Mutex<HashSet<Audience>>);

struct Key;

fn pending() -> Arc<Pending> {
    crate::db::current_session().scoped::<Key, _>()
}

/// Ask for `a` to be re-seeded. Requests within [`COALESCE`] become one.
pub fn request(a: Audience) {
    let p = pending();
    let first = {
        let mut g = p.0.lock().unwrap_or_else(|e| e.into_inner());
        let first = g.is_empty();
        g.insert(a);
        first
    };
    if first {
        drain();
    }
}

/// Run what's pending. A request made before presence had a runtime waits here for [`resume`].
fn drain() {
    // False before presence starts: the request stays pending for `resume`.
    let _ = super::spawn(async {
            crate::rt::time::sleep(COALESCE).await;
            let due: Vec<Audience> = std::mem::take(&mut *pending().0.lock().unwrap_or_else(|e| e.into_inner())).into_iter().collect();
            for a in due {
                if let Err(e) = run(a).await {
                    crate::log_warn!("[Presence] re-seed of {} failed: {e}", a.as_str());
                }
            }
        });
}

/// Presence started: run any re-seed asked for before it could.
pub(super) fn resume() {
    if !pending().0.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        drain();
    }
}

async fn run(a: Audience) -> Result<(), String> {
    let before = super::config::load().ok_or("presence settings are still syncing")?;
    let old = before.seed(a).ok_or("no seed")?;
    let after = super::config::edit(|c| c.bump(a))?;
    let new = after.seed(a).ok_or("no seed")?;
    crate::log_info!("[Presence] re-seeded {} to generation {}", a.as_str(), after.gen(a));
    match a {
        Audience::Contacts => envelope(&after, &old, &new).await?,
        Audience::Communities | Audience::Dot | Audience::Restricted | Audience::RestrictedDot => super::cards::wake(),
    }
    // The publisher moves to the new key at once and retires the old slot after the grace.
    super::publish::wake();
    Ok(())
}

/// Publish the envelope: one entry per remaining contact this account had granted before.
async fn envelope(cfg: &super::Config, old: &keys::Seed, new: &keys::Seed) -> Result<(), String> {
    let generation = cfg.gen(Audience::Contacts);
    let remaining: Vec<String> = {
        let now_audience: HashSet<String> = super::grants::audience(cfg).await.into_iter().collect();
        super::store::with(|s| s.sent.keys().filter(|n| now_audience.contains(*n)).cloned().collect())
    };
    let (old_view, new_view) = (old.view(), new.view());
    let peers: Vec<PublicKey> = remaining.iter().filter_map(|n| PublicKey::parse(n).ok()).collect();
    // Entries need the conversation key: a remote signer can't hand it over, so a bunker account
    // re-grants by DM instead.
    let entries = crate::state::MY_SECRET_KEY.with_keys(|k| {
        peers
            .iter()
            .filter_map(|p| keys::conversation_key(k.secret_key(), p))
            .map(|ck| wire::reseed_entry(&ck, generation, &old_view, &new_view))
            .collect::<Vec<_>>()
    });
    let Some(entries) = entries else {
        super::store::update(|s| s.sent.clear());
        super::grants::wake();
        return Ok(());
    };
    let now_s = super::now_secs();
    let day = old.publish_day(now_s);
    let day_keys = old.day_keys(day);
    let tag = old_view.id();
    let bodies = wire::reseed_bodies(entries, generation);
    let client = super::pub_client().await.ok_or("not connected")?;
    let relays = super::home_relays().await;
    for (i, body) in bodies.into_iter().enumerate() {
        let d = if i == 0 { wire::RESEED_D.to_string() } else { format!("{}:{i}", wire::RESEED_D) };
        let ev = EventBuilder::new(Kind::Custom(wire::KIND), body)
            .tag(Tag::identifier(d))
            .tag(Tag::custom("z", [tag.clone()]))
            .tag(Tag::expiration(Timestamp::from_secs(now_s + ENVELOPE_TTL_SECS)))
            .custom_created_at(Timestamp::from_secs(now_s))
            .finalize_on_clock(&day_keys)
            .map_err(|e| e.to_string())?;
        crate::transport_aware(client.send_event(&ev)).to(relays.clone()).await.map_err(|e| e.to_string())?;
    }
    // The envelope is only the fast path: a viewer who misses it would hold the dead key with
    // nothing to tell us, so `sent` stays behind and every contact also gets the grant by DM.
    super::grants::wake();
    Ok(())
}

/// An envelope from someone this device watches: switch to the new key if it holds an entry.
pub(super) fn received(npub: String, sender: PublicKey, held: ViewKey, ev: Event) {
    super::spawn(async move {
        let Some(old) = super::store::with(|s| s.grants.get(&npub).cloned()) else { return };
        if old.view().as_ref() != Some(&held) {
            return;
        }
        let found = crate::state::MY_SECRET_KEY
            .with_keys(|k| keys::conversation_key(k.secret_key(), &sender))
            .flatten()
            .and_then(|ck| wire::reseed_find(&ev.content, &ck, &held));
        let Some((generation, key)) = found else {
            crate::log_debug!("[Presence] an envelope from {npub} holds no entry for us");
            return;
        };
        if generation <= old.gen {
            return;
        }
        crate::log_debug!("[Presence] {npub} re-seeded to generation {generation}: following");
        let grant = Grant { aud: Audience::Contacts, gen: generation, key: key.to_hex(), relays: old.relays.clone() };
        if super::store::take_grant(&npub, grant) {
            super::watch::reresolve(&npub);
        }
    });
}

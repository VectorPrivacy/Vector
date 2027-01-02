//! A phone's DM pushes held while this account is in use at a computer.
//!
//! As a phone: say, to this account's other devices only, what the pusher should hold it by.
//! As a computer: while in use, ask the pusher to keep those phones' pushes for a moment, and
//! say which messages a person here has read. The wire is [`vector_push::desk`].

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use vector_push::desk::{self, Lease, Phone, Read, Record};
pub use vector_push::desk::RECORD_HASHTAG;

use crate::clock::{now_ms, now_secs};
use crate::db::settings::{get_sql_setting, set_sql_setting};
use crate::state::{my_public_key, nostr_client, STATE};
use crate::stored_event::event_kind;

/// How long one word holds, and how often it is said again. A computer that vanishes stops
/// holding by itself, and what it held rings after the pusher's own short wait.
const LEASE_SECS: u64 = 300;
const RENEW_SECS: u64 = 240;
/// A read counts as a person's only with input no longer before it than this.
const INPUT_BEFORE_MS: u64 = 15_000;
/// Past this the pusher has rung anyway.
const READ_GIVEN_UP_MS: u64 = 40_000;
/// Only what arrived lately can still be waiting anywhere.
const RECENT_SECS: u64 = 600;
const DAY: u64 = 86_400;
/// A phone says its record again after this many days, and is forgotten after that many.
const SAY_AGAIN_DAYS: u64 = 7;
const FORGET_DAYS: u64 = 180;
/// How often a phone checks the relays still have its record, and a computer reads them.
const CHECK_SECS: u64 = 6 * 3600;

const MINE_KEY: &str = "push_desk";
const STAMP_KEY: &str = "push_desk_stamp";
const SAID_ON_KEY: &str = "push_desk_on";
const PHONES_KEY: &str = "push_desks";
const COMPUTER_KEY: &str = "push_desk_computer";

/// Seconds since a person last touched this device, `None` where nothing can tell.
static INPUT: OnceLock<fn() -> Option<f64>> = OnceLock::new();

pub fn set_input_probe(probe: fn() -> Option<f64>) {
    let _ = INPUT.set(probe);
}

#[derive(Clone, Serialize, Deserialize)]
struct Mine {
    h: String,
    k: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Known {
    record: Record,
    /// The `created_at` it was taken from: the newest wins, however relays order them.
    stamp: u64,
}

struct Queued {
    npub: String,
    i: String,
    t: u64,
    at_ms: u64,
}

#[derive(Default)]
struct Desk {
    /// Serialises the settings read-modify-writes.
    store: Mutex<()>,
    /// The phones to hold, read from settings only after a change.
    phones: Mutex<Option<Arc<Vec<Record>>>>,
    queued: Mutex<Vec<Queued>>,
    /// Messages already reported, so a marker that moves twice says each once.
    reported: Mutex<HashSet<String>>,
    /// Unix seconds the pusher holds until on our word, and when we said so.
    until: AtomicU64,
    said: AtomicU64,
    wake: tokio::sync::Notify,
}

fn session() -> Arc<Desk> {
    crate::db::current_session().scoped::<Desk, _>()
}

fn load<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    get_sql_setting(key.into()).ok().flatten().and_then(|s| serde_json::from_str(&s).ok())
}

fn save<T: Serialize>(key: &str, value: &T) -> Result<(), String> {
    set_sql_setting(key.into(), serde_json::to_string(value).map_err(|e| e.to_string())?)
}

fn random_hex<const N: usize>() -> String {
    use rand::RngCore;
    let mut b = [0u8; N];
    rand::thread_rng().fill_bytes(&mut b);
    crate::simd::hex::bytes_to_hex_string(&b)
}

// ============================================================================
// This device as a phone
// ============================================================================

/// This phone's hold id and label key, made once and kept with the account.
fn mine() -> Result<Mine, String> {
    let d = session();
    let _g = d.store.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = load::<Mine>(MINE_KEY).filter(|m| desk::is_hex(&m.h, 32) && desk::is_hex(&m.k, 64)) {
        return Ok(m);
    }
    let m = Mine { h: random_hex::<16>(), k: random_hex::<32>() };
    save(MINE_KEY, &m)?;
    Ok(m)
}

/// What a ticket's sealed part says for `npub`: this phone's hold id and their label.
pub(crate) fn labels(npub: &str) -> (String, String) {
    mine()
        .and_then(|m| desk::who(&m.k, npub).map(|w| (m.h, w)).map_err(|e| e.to_string()))
        .inspect_err(|e| crate::log_net_fail!("[Push] no hold labels: {}", e))
        .unwrap_or_default()
}

/// Tells tickets minted with another hold id apart.
pub(crate) fn ticket_mark() -> String {
    mine().map(|m| m.h[..8].to_string()).unwrap_or_default()
}

/// Make the relays hold this phone's current record: whether it takes pushes, and by what name.
/// A copy already there and fresh is left alone, so this repairs a lost one and costs a read.
pub(crate) async fn announce() -> Result<(), String> {
    let on = crate::push::device().is_some();
    // A device that never took pushes has nothing to take back.
    if !on && load::<bool>(SAID_ON_KEY) != Some(true) {
        return Ok(());
    }
    let mine = mine()?;
    let record = Record { v: 1, h: mine.h, k: mine.k, on, at: now_secs() / DAY };
    let client = nostr_client().ok_or("Not connected")?;
    let me = my_public_key().ok_or("Not logged in")?;
    let filter = Filter::new().author(me).kind(Kind::Custom(event_kind::APPLICATION_SPECIFIC)).identifier(record.d_tag()).limit(1);
    let found = crate::fetch_answered(&client, filter, crate::relay_request_timeout(Duration::from_secs(10))).await?;
    let found = crate::newest_replaceable(found);
    let mut stamp = load::<u64>(STAMP_KEY).unwrap_or(0);
    if let Some(event) = &found {
        stamp = stamp.max(event.created_at.as_secs());
        if let Some(there) = open(&me, event).await {
            if there.on == on && there.k == record.k && there.at + SAY_AGAIN_DAYS > record.at {
                return save(SAID_ON_KEY, &on);
            }
        }
    }
    let stamp = now_secs().max(stamp + 1);
    let signer = crate::signer::active_signer()?;
    let json = serde_json::to_string(&record).map_err(|e| e.to_string())?;
    let content = signer.nip44_encrypt_async(&me, &json).await.map_err(|e| e.to_string())?;
    let builder = EventBuilder::new(Kind::Custom(event_kind::APPLICATION_SPECIFIC), content)
        .tag(Tag::identifier(record.d_tag()))
        .tag(Tag::hashtag(desk::RECORD_HASHTAG))
        .custom_created_at(Timestamp::from_secs(stamp));
    let out = crate::sign_and_send(&client, builder).await?;
    if out.success.is_empty() {
        return Err("no relay took this phone's record".into());
    }
    save(STAMP_KEY, &stamp)?;
    save(SAID_ON_KEY, &on)
}

/// Push was turned on, moved or off.
pub(crate) fn phone_changed() {
    crate::db::spawn_bound(async {
        if let Err(e) = crate::signer::unprompted(announce()).await {
            crate::log_net_fail!("[Push] this phone's hold record: {}", e);
        }
    });
}

// ============================================================================
// This device as a computer
// ============================================================================

async fn open(me: &PublicKey, event: &Event) -> Option<Record> {
    let signer = crate::signer::active_signer().ok()?;
    let json = signer.nip44_decrypt_async(me, &event.content).await.ok()?;
    serde_json::from_str::<Record>(&json).ok().filter(Record::valid)
}

/// A record of one of this account's phones, from the self-sync subscription or a fetch.
pub async fn ingest(event: &Event) {
    let Some(me) = my_public_key() else { return };
    if event.pubkey != me || event.kind != Kind::Custom(event_kind::APPLICATION_SPECIFIC) {
        return;
    }
    let Some(record) = open(&me, event).await else { return };
    if event.tags.identifier() != Some(record.d_tag()) {
        return;
    }
    let d = session();
    {
        let _g = d.store.lock().unwrap_or_else(|e| e.into_inner());
        let mut known: BTreeMap<String, Known> = load(PHONES_KEY).unwrap_or_default();
        let stamp = event.created_at.as_secs();
        if known.get(&record.h).is_some_and(|k| k.stamp >= stamp) {
            return;
        }
        known.insert(record.h.clone(), Known { record, stamp });
        if let Err(e) = save(PHONES_KEY, &known) {
            crate::log_net_fail!("[Push] keeping a phone's record: {}", e);
        }
    }
    forget_cached(&d);
    // A new phone is held at once, not at the next renewal.
    d.said.store(0, Ordering::Relaxed);
    d.wake.notify_one();
}

fn forget_cached(d: &Desk) {
    *d.phones.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The other phones to hold.
fn held_phones() -> Arc<Vec<Record>> {
    session().phones.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| Arc::new(read_phones())).clone()
}

/// On, said lately, newest first.
fn read_phones() -> Vec<Record> {
    let own = load::<Mine>(MINE_KEY).map(|m| m.h);
    let today = now_secs() / DAY;
    let known: BTreeMap<String, Known> = load(PHONES_KEY).unwrap_or_default();
    let mut phones: Vec<Record> = known.into_values().map(|k| k.record).filter(|r| r.on && r.at + FORGET_DAYS >= today && Some(&r.h) != own.as_ref()).collect();
    phones.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.h.cmp(&b.h)));
    phones.truncate(desk::PHONES_MOST);
    phones
}

async fn fetch_phones() -> Result<(), String> {
    let client = nostr_client().ok_or("Not connected")?;
    let me = my_public_key().ok_or("Not logged in")?;
    let filter = Filter::new().author(me).kind(Kind::Custom(event_kind::APPLICATION_SPECIFIC)).hashtag(desk::RECORD_HASHTAG);
    for event in crate::fetch_answered(&client, filter, crate::relay_request_timeout(Duration::from_secs(10))).await? {
        ingest(&event).await;
    }
    // One long silent ages out here too.
    forget_cached(&session());
    Ok(())
}

/// A person at this device read `chat_id` up to `secs`.
pub fn read(chat_id: &str, secs: u64) {
    let d = session();
    if !chat_id.starts_with("npub1") || d.until.load(Ordering::Relaxed) <= now_secs() || !crate::rt::can_spawn() {
        return;
    }
    let chat_id = chat_id.to_string();
    let at_ms = now_ms();
    crate::db::spawn_bound(async move {
        let since = now_secs().saturating_sub(RECENT_SECS);
        let found: Vec<(String, u64)> = {
            let state = STATE.lock().await;
            let Some(chat) = state.get_chat(&chat_id) else { return };
            chat.messages
                .iter()
                .rev()
                .map(|m| (m, m.timestamp_ms() / 1000))
                .take_while(|(_, t)| *t >= since)
                .filter(|(m, t)| !m.is_mine() && *t <= secs)
                .map(|(m, t)| (m.id_hex(), t))
                .take(desk::READS_PER_LEASE)
                .collect()
        };
        let d = session();
        let mut reported = d.reported.lock().unwrap_or_else(|e| e.into_inner());
        if reported.len() > 4096 {
            reported.clear();
        }
        let mut queued = d.queued.lock().unwrap_or_else(|e| e.into_inner());
        queued.extend(
            found
                .into_iter()
                .filter(|(id, _)| reported.insert(id.clone()))
                .map(|(id, t)| Queued { npub: chat_id.clone(), i: desk::seen_tag(&id), t, at_ms }),
        );
        d.wake.notify_one();
    });
}

/// What to tell the pusher about the hold itself: a new time, letting go, or nothing yet.
fn lease_due(in_use: bool, until: u64, said: u64, now: u64) -> Option<u64> {
    match in_use {
        true if until <= now || now >= said + RENEW_SECS => Some(now + LEASE_SECS),
        false if until > now => Some(0),
        _ => None,
    }
}

/// The queued reads a person has been near enough to have made. What nobody was near stays, and
/// is dropped once it is too old to matter.
fn take_seen(queued: &mut Vec<Queued>, idle: Option<f64>, now_ms: u64) -> Vec<Queued> {
    queued.retain(|q| now_ms.saturating_sub(q.at_ms) <= READ_GIVEN_UP_MS);
    let Some(idle) = idle else { return Vec::new() };
    let touched = now_ms.saturating_sub((idle * 1000.) as u64);
    let (seen, waiting): (Vec<_>, Vec<_>) = std::mem::take(queued).into_iter().partition(|q| touched + INPUT_BEFORE_MS >= q.at_ms);
    *queued = waiting;
    seen
}

fn computer() -> Result<String, String> {
    if let Some(c) = load::<String>(COMPUTER_KEY).filter(|c| desk::is_hex(c, 16)) {
        return Ok(c);
    }
    let c = random_hex::<8>();
    save(COMPUTER_KEY, &c)?;
    Ok(c)
}

/// The messages saying `until` to every phone, with `reads` spread over as many as they need.
fn words(phones: &[Record], until: u64, reads: &[Queued], computer: &str, stamp: u64) -> Vec<Lease> {
    let each = (desk::READS_PER_LEASE / phones.len().max(1)).max(1);
    let chunks: Vec<&[Queued]> = if reads.is_empty() { vec![&[]] } else { reads.chunks(each).collect() };
    chunks
        .into_iter()
        .enumerate()
        .map(|(n, chunk)| {
            let desk = phones
                .iter()
                .map(|p| Phone {
                    h: p.h.clone(),
                    u: until,
                    r: chunk
                        .iter()
                        .filter_map(|q| desk::who(&p.k, &q.npub).ok().map(|w| Read { w, i: q.i.clone(), t: q.t }))
                        .collect(),
                })
                .collect();
            Lease { v: 1, desk, c: computer.into(), s: stamp + n as u64, p: String::new() }
        })
        .collect()
}

async fn say(phones: &[Record], until: u64, reads: &[Queued]) -> Result<(), String> {
    let (key, relays) = crate::push::pusher();
    let pusher = PublicKey::from_hex(key).map_err(|e| e.to_string())?;
    let client = nostr_client().ok_or("Not connected")?;
    for word in words(phones, until, reads, &computer()?, now_ms()) {
        let event = word.event(&pusher).map_err(|e| e.to_string())?;
        crate::push::publish(&client, &relays, &event).await?;
    }
    Ok(())
}

/// One look: renew or let go the hold, and pass on what has been read. False to back off.
async fn step() -> bool {
    let d = session();
    let phones = held_phones();
    if phones.is_empty() {
        d.queued.lock().unwrap_or_else(|e| e.into_inner()).clear();
        return true;
    }
    let now = now_secs();
    let until = d.until.load(Ordering::Relaxed);
    let due = lease_due(crate::presence::in_use(), until, d.said.load(Ordering::Relaxed), now);
    let reads = {
        let mut queued = d.queued.lock().unwrap_or_else(|e| e.into_inner());
        if queued.is_empty() {
            Vec::new()
        } else {
            take_seen(&mut queued, INPUT.get().and_then(|probe| probe()), now_ms())
        }
    };
    if due.is_none() && reads.is_empty() {
        return true;
    }
    let want = due.unwrap_or(until);
    match say(&phones, want, &reads).await {
        Ok(()) => {
            if due.is_some() {
                d.until.store(want, Ordering::Relaxed);
                d.said.store(now, Ordering::Relaxed);
            }
            true
        }
        Err(e) => {
            crate::log_net_fail!("[Push] holding phones: {}", e);
            d.queued.lock().unwrap_or_else(|e| e.into_inner()).extend(reads);
            false
        }
    }
}

struct Started;

/// Start for the live session: `at_desk` on a computer, whose use holds the account's phones.
/// Idempotent.
pub fn start(at_desk: bool) {
    let on = crate::db::current_session().scoped::<Started, std::sync::atomic::AtomicBool>();
    if on.swap(true, Ordering::Relaxed) {
        return;
    }
    crate::db::spawn_bound(async move {
        let mut check_at = 0;
        loop {
            if now_secs() >= check_at {
                let said = crate::signer::unprompted(announce()).await;
                let read = if at_desk { crate::signer::unprompted(fetch_phones()).await } else { Ok(()) };
                check_at = now_secs() + if said.is_ok() && read.is_ok() { CHECK_SECS } else { 60 };
            }
            let ok = !at_desk || step().await;
            let d = session();
            let wait = match (ok, at_desk) {
                (false, _) => Duration::from_secs(15),
                (true, true) if !d.queued.lock().unwrap_or_else(|e| e.into_inner()).is_empty() => Duration::from_secs(1),
                // Often enough to notice someone coming or going; a new phone or a read wakes it.
                (true, true) if !held_phones().is_empty() => Duration::from_secs(15),
                (true, _) => Duration::from_secs(600),
            };
            let _ = crate::rt::time::timeout(wait, d.wake.notified()).await;
            // A moment for the rest of a burst of reads.
            crate::rt::time::sleep(Duration::from_millis(300)).await;
            if crate::db::session_stopped() {
                break;
            }
        }
    });
}

/// This device is closing or changing account: its phones ring at once again.
pub(crate) async fn release() {
    let d = session();
    if d.until.load(Ordering::Relaxed) <= now_secs() {
        return;
    }
    let phones = held_phones();
    if crate::rt::time::timeout(Duration::from_secs(2), say(&phones, 0, &[])).await.is_ok_and(|r| r.is_ok()) {
        d.until.store(0, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queued(npub: &str, at_ms: u64) -> Queued {
        Queued { npub: npub.into(), i: "ab".repeat(16), t: at_ms / 1000, at_ms }
    }

    #[test]
    fn a_hold_is_renewed_before_it_lapses_and_let_go_once() {
        assert_eq!(lease_due(true, 0, 0, 10_000), Some(10_000 + LEASE_SECS));
        assert_eq!(lease_due(true, 10_300, 10_000, 10_020), None);
        assert_eq!(lease_due(true, 10_300, 10_000, 10_000 + RENEW_SECS), Some(10_000 + RENEW_SECS + LEASE_SECS));
        assert_eq!(lease_due(false, 10_300, 10_000, 10_020), Some(0), "stepped away");
        assert_eq!(lease_due(false, 0, 10_000, 10_020), None, "nothing held");
        assert_eq!(lease_due(true, 10_300, 0, 10_020), Some(10_020 + LEASE_SECS), "a phone just learnt of");
    }

    #[test]
    fn a_read_is_passed_on_only_with_someone_there() {
        let now = 1_000_000;
        let mut q = vec![queued("a", now - 5_000)];
        assert!(take_seen(&mut q, Some(60.), now).is_empty(), "nobody touched it since long before");
        assert_eq!(q.len(), 1, "kept, in case they come back in time");
        assert_eq!(take_seen(&mut q, Some(1.), now).len(), 1, "a touch after it arrived");

        let mut q = vec![queued("a", now)];
        assert_eq!(take_seen(&mut q, Some(10.), now).len(), 1, "read just after typing");
        let mut q = vec![queued("a", now)];
        assert!(take_seen(&mut q, None, now).is_empty(), "nothing can tell, so the phone rings");
        let mut q = vec![queued("a", now)];
        assert!(take_seen(&mut q, Some(0.), now + READ_GIVEN_UP_MS + 1).is_empty() && q.is_empty(), "too late to matter");
    }

    #[test]
    fn reads_are_spread_over_as_many_words_as_they_need() {
        let phone = |c: &str| Record { v: 1, h: c.repeat(16), k: "11".repeat(32), on: true, at: 1 };
        let reads: Vec<Queued> = (0..45).map(|i| queued("npub1x", i)).collect();
        let out = words(&[phone("0a"), phone("0b")], 99, &reads, &"c".repeat(16), 7);
        assert_eq!(out.len(), 3);
        assert!(out.iter().all(|l| l.desk.iter().map(|p| p.r.len()).sum::<usize>() <= desk::READS_PER_LEASE));
        assert_eq!(out.iter().map(|l| l.desk[1].r.len()).sum::<usize>(), 45);
        assert_eq!(out.iter().map(|l| l.s).collect::<Vec<_>>(), [7, 8, 9]);
        let held = words(&[phone("0a")], 99, &[], &"c".repeat(16), 7);
        assert_eq!((held.len(), held[0].desk[0].u), (1, 99));
    }
}

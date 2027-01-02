//! Read markers that follow you between your own devices.
//!
//! Every chat's marker is a pair of join-semilattices, so any two copies merge in any order to
//! the same result: `read` (the newest message read, unix seconds, max-wins) with the moment it
//! was read, and a "Mark as Unread" (the first unread message's second) that is live while it is
//! newer than the last read. A read here and one on a sibling never undo each other, and a stale
//! relay copy can only add.
//!
//! Two self-encrypted 30078 documents carry the map: `vector/read`, the whole map, and
//! `vector/read-recent`, only what `vector/read` lacks. A read republishes the small one, so a
//! busy channel costs every sibling a few hundred bytes per flush rather than the whole map; the
//! base is rewritten once the recent outgrows [`ROLLOVER_BYTES`]. Both are replaced whole, and
//! the replica holds the join of every copy seen, so a write that lost a race is repaired the
//! next time its device sees the winner.
//!
//! The wire form is binary (base64 inside NIP-44): an 8-byte hash of the chat id and varint
//! offsets from the newest stamp, about 14 bytes an entry against ~80 as JSON.

use std::collections::BTreeMap;

pub const READ_D_TAG: &str = "vector/read";
pub const READ_RECENT_D_TAG: &str = "vector/read-recent";

/// Past this many plaintext bytes the recent delta is folded into the base.
pub const ROLLOVER_BYTES: usize = 1536;

/// How far past now a stamp may run: a sibling with a fast clock would otherwise mark as read
/// everything sent until its clock.
pub const AHEAD_SECS: u32 = 60;

const VERSION: u8 = 1;

/// A chat's key on the wire: the first 8 bytes of SHA-256 over its id.
pub type Key = [u8; 8];

pub fn key_of(chat_id: &str) -> Key {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(chat_id.as_bytes());
    let mut k = [0u8; 8];
    k.copy_from_slice(&d[..8]);
    k
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    /// The newest message read, unix seconds.
    pub read: u32,
    /// When it was read.
    pub read_at: u32,
    /// Mark as Unread: the first unread message's second, 0 for none.
    pub unread_from: u32,
    /// When it was marked.
    pub unread_at: u32,
}

impl Mark {
    pub fn join(self, o: Mark) -> Mark {
        let (unread_from, unread_at) = if (o.unread_at, o.unread_from) > (self.unread_at, self.unread_from) {
            (o.unread_from, o.unread_at)
        } else {
            (self.unread_from, self.unread_at)
        };
        Mark { read: self.read.max(o.read), read_at: self.read_at.max(o.read_at), unread_from, unread_at }
    }

    /// The live Mark as Unread, if one is newer than the last read.
    pub fn unread(&self) -> Option<u32> {
        (self.unread_from != 0 && self.unread_at > self.read_at).then_some(self.unread_from)
    }

    /// Whether `self` already holds everything `o` says.
    pub fn covers(&self, o: &Mark) -> bool {
        self.join(*o) == *self
    }

    fn capped(self, ceiling: u32) -> Mark {
        Mark {
            read: self.read.min(ceiling),
            read_at: self.read_at.min(ceiling),
            unread_from: self.unread_from.min(ceiling),
            unread_at: self.unread_at.min(ceiling),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks(pub BTreeMap<Key, Mark>);

impl Marks {
    pub fn get(&self, k: &Key) -> Mark {
        self.0.get(k).copied().unwrap_or_default()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Join `mark` in; true when it changed anything.
    pub fn join_one(&mut self, k: Key, mark: Mark) -> bool {
        let cur = self.get(&k);
        let next = cur.join(mark);
        if next == cur {
            return false;
        }
        self.0.insert(k, next);
        true
    }

    /// Join every entry of `o`, stamps capped at `now + AHEAD_SECS`; the keys that changed.
    pub fn join_all(&mut self, o: &Marks, now: u32) -> Vec<Key> {
        let ceiling = now.saturating_add(AHEAD_SECS);
        o.0.iter().filter(|(k, m)| self.join_one(**k, m.capped(ceiling))).map(|(k, _)| *k).collect()
    }

    /// The entries `base` doesn't already cover.
    pub fn delta(&self, base: &Marks) -> Marks {
        Marks(self.0.iter().filter(|(k, m)| !base.get(k).covers(m)).map(|(k, m)| (*k, *m)).collect())
    }

    /// Whether every entry of `self` is covered by `o`.
    pub fn covered_by(&self, o: &Marks) -> bool {
        self.0.iter().all(|(k, m)| o.get(k).covers(m))
    }

    pub fn encode_bytes(&self) -> Vec<u8> {
        let newest = self
            .0
            .values()
            .map(|m| m.read.max(m.read_at).max(m.unread_from).max(m.unread_at))
            .max()
            .unwrap_or(0);
        let mut out = Vec::with_capacity(8 + self.0.len() * 16);
        out.push(VERSION);
        varint(&mut out, newest as u64);
        varint(&mut out, self.0.len() as u64);
        for (k, m) in &self.0 {
            out.extend_from_slice(k);
            varint(&mut out, (newest - m.read) as u64);
            let marked = m.unread_from != 0 || m.unread_at != 0;
            varint(&mut out, ((newest - m.read_at) as u64) << 1 | marked as u64);
            if marked {
                varint(&mut out, (newest - m.unread_from) as u64);
                varint(&mut out, (newest - m.unread_at) as u64);
            }
        }
        out
    }

    pub fn decode_bytes(b: &[u8]) -> Option<Marks> {
        let mut r = Reader { b, at: 0 };
        if r.byte()? != VERSION {
            return None;
        }
        let newest = u32::try_from(r.varint()?).ok()?;
        let n = usize::try_from(r.varint()?).ok()?;
        // Each entry takes at least 10 bytes: refuse a count the payload can't hold.
        if n > b.len() / 10 {
            return None;
        }
        let back = |v: u64| -> Option<u32> { newest.checked_sub(u32::try_from(v).ok()?) };
        let mut map = BTreeMap::new();
        for _ in 0..n {
            let k: Key = r.take(8)?.try_into().ok()?;
            let read = back(r.varint()?)?;
            let packed = r.varint()?;
            let read_at = back(packed >> 1)?;
            let (unread_from, unread_at) =
                if packed & 1 == 1 { (back(r.varint()?)?, back(r.varint()?)?) } else { (0, 0) };
            map.insert(k, Mark { read, read_at, unread_from, unread_at });
        }
        Some(Marks(map))
    }

    pub fn encode(&self) -> String {
        crate::simd::base64::STANDARD.encode_to_string(self.encode_bytes())
    }

    pub fn decode(s: &str) -> Option<Marks> {
        if s.is_empty() {
            return Some(Marks::default());
        }
        Marks::decode_bytes(&crate::simd::base64::STANDARD.decode_to_vec(s.trim()).ok()?)
    }

    /// The plaintext length [`Marks::encode`] gives.
    pub fn encoded_len(&self) -> usize {
        crate::simd::base64::STANDARD.encoded_len(self.encode_bytes().len())
    }

    /// Drop the entries read longest ago until the encoding fits `max` bytes.
    pub fn prune_to(&mut self, max: usize) {
        while self.encoded_len() > max && !self.0.is_empty() {
            let mut by_age: Vec<(u32, Key)> = self.0.iter().map(|(k, m)| (m.read_at.max(m.unread_at), *k)).collect();
            by_age.sort_unstable();
            let excess = self.encoded_len() - max;
            let drop = (excess / 12).clamp(1, by_age.len());
            for (_, k) in by_age.into_iter().take(drop) {
                self.0.remove(&k);
            }
        }
    }
}

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let v = *self.b.get(self.at)?;
        self.at += 1;
        Some(v)
    }
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }
    fn varint(&mut self) -> Option<u64> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            v |= ((b & 0x7f) as u64) << shift;
            if b & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }
}

/// What a flush must publish, given the replica and this device's copies of both documents.
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    None,
    /// Publish this as `vector/read-recent`.
    Recent(Marks),
    /// Publish the replica as `vector/read`, then an empty `vector/read-recent`.
    Rollover,
}

pub fn plan(replica: &Marks, base: &Marks, recent: &Marks) -> Plan {
    let delta = replica.delta(base);
    if delta.is_empty() || delta.covered_by(recent) {
        return Plan::None;
    }
    if delta.encoded_len() > ROLLOVER_BYTES {
        return Plan::Rollover;
    }
    Plan::Recent(delta)
}

// ============================================================================
// The account's replica
// ============================================================================

const REPLICA_KEY: &str = "read_sync_replica";

/// The replica in memory, loaded once a session; the database copy is written through.
struct Replica;

type Shared<T> = std::sync::Arc<std::sync::Mutex<T>>;

#[derive(Default)]
struct State {
    loaded: bool,
    marks: Marks,
    /// Keys changed by a sibling, for the client to apply.
    landed: Vec<Key>,
}

fn state() -> Shared<State> {
    crate::db::current_session().scoped::<Replica, _>()
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let s = state();
    let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
    if !g.loaded {
        g.marks = crate::db::settings::get_sql_setting(REPLICA_KEY.to_string())
            .ok()
            .flatten()
            .and_then(|s| Marks::decode(&s))
            .unwrap_or_default();
        g.loaded = true;
    }
    f(&mut g)
}

fn persist(marks: &Marks) {
    if let Err(e) = crate::db::settings::set_sql_setting(REPLICA_KEY.to_string(), marks.encode()) {
        crate::log_warn!("[ReadSync] saving the replica failed: {e}");
    }
}

fn now() -> u32 {
    crate::clock::timestamp().as_secs() as u32
}

/// This chat's marker as the account knows it.
pub fn mark(chat_id: &str) -> Mark {
    with(|s| s.marks.get(&key_of(chat_id)))
}

/// Whether a message sent at `secs` was already read on some device.
pub fn is_read(chat_id: &str, secs: u64) -> bool {
    let m = mark(chat_id);
    m.unread().is_none() && secs <= m.read as u64
}

fn record(chat_id: &str, m: Mark) {
    let changed = with(|s| {
        let changed = s.marks.join_one(key_of(chat_id), m.capped(now().saturating_add(AHEAD_SECS)));
        if changed {
            persist(&s.marks);
        }
        changed
    });
    if changed {
        schedule_flush();
    }
}

/// The user read `chat_id` up to the message sent at `secs`.
pub fn local_read(chat_id: &str, secs: u64) {
    crate::push_desk::read(chat_id, secs);
    let read = secs.min(u32::MAX as u64) as u32;
    let m = mark(chat_id);
    // A read that adds nothing (and ends no Mark as Unread) is not news to anyone.
    if read <= m.read && m.unread().is_none() {
        return;
    }
    record(chat_id, Mark { read, read_at: now().max(m.unread_at.saturating_add(1)), ..Mark::default() });
}

/// A Forum post's own marker, kept beside the chats' under the post's id.
pub fn post_mark(post_id: &str) -> Mark {
    mark(post_id)
}

/// The user read a Forum post's comments up to the one sent at `secs`.
pub fn local_post_read(post_id: &str, secs: u64) {
    local_read(post_id, secs)
}

/// The user marked `chat_id` unread from the message sent at `secs`.
pub fn local_unread(chat_id: &str, secs: u64) {
    let from = (secs.min(u32::MAX as u64) as u32).max(1);
    let m = mark(chat_id);
    record(chat_id, Mark { unread_from: from, unread_at: now().max(m.read_at.saturating_add(1)), ..Mark::default() });
}

const SEEDED_KEY: &str = "read_sync_seeded";

/// Fold the markers this device held before read sync into the replica, once. Each counts as read
/// when its message was sent, so a later Mark as Unread from a sibling still stands.
pub fn seed_once() {
    if crate::db::settings::get_sql_setting(SEEDED_KEY.to_string()).ok().flatten().as_deref() == Some("1") {
        return;
    }
    let Ok(rows) = crate::db::chats::read_markers() else { return };
    let ceiling = now().saturating_add(AHEAD_SECS);
    let changed = with(|s| {
        let mut changed = false;
        for (id, at) in rows {
            let at = at.min(ceiling as u64) as u32;
            changed |= s.marks.join_one(key_of(&id), Mark { read: at, read_at: at, ..Mark::default() });
        }
        if changed {
            persist(&s.marks);
        }
        changed
    });
    let _ = crate::db::settings::set_sql_setting(SEEDED_KEY.to_string(), "1".to_string());
    if changed {
        schedule_flush();
    }
}

/// Keys a sibling changed since the last call, with their marks.
pub fn take_landed() -> Vec<(Key, Mark)> {
    with(|s| {
        let keys = std::mem::take(&mut s.landed);
        keys.into_iter().map(|k| (k, s.marks.get(&k))).collect()
    })
}

/// Fold a relay copy of either document into the replica. `newer` replaces this device's copy
/// of that document. True when a sibling's read landed.
pub(crate) fn adopt(json: &str, newer: bool, save_copy: impl FnOnce() -> Result<(), String>) -> Result<bool, String> {
    let incoming = Marks::decode(json).ok_or_else(|| "unreadable read markers".to_string())?;
    if newer {
        save_copy()?;
    }
    let changed = with(|s| {
        let keys = s.marks.join_all(&incoming, now());
        if !keys.is_empty() {
            persist(&s.marks);
            s.landed.extend(keys.iter().copied());
        }
        !keys.is_empty()
    });
    // A copy that lacks what this device knows lost a race: put it back.
    if pending() {
        schedule_flush();
    }
    Ok(changed)
}

fn copies() -> (Marks, Marks) {
    use crate::synced_prefs::{Pref, load_local_raw};
    let load = |p| load_local_raw(p).and_then(|s| Marks::decode(&s)).unwrap_or_default();
    (load(Pref::Read), load(Pref::ReadRecent))
}

/// Whether the relays lack something this device knows.
pub fn pending() -> bool {
    let (base, recent) = copies();
    with(|s| plan(&s.marks, &base, &recent)) != Plan::None
}

/// The base as it goes out: the replica, oldest reads dropped if it would not fit one event.
fn base_doc() -> String {
    with(|s| {
        let mut m = s.marks.clone();
        m.prune_to(crate::event_size::MAX_LAYER_PLAINTEXT_BYTES);
        m.encode()
    })
}

/// Idle time before a read goes out, and the longest a run of reads waits.
const FLUSH_IDLE: std::time::Duration = std::time::Duration::from_millis(1200);
const FLUSH_MAX_WAIT: std::time::Duration = std::time::Duration::from_secs(4);
/// A remote signer answers each publish over relays: wait for a quieter moment.
const FLUSH_IDLE_REMOTE: std::time::Duration = std::time::Duration::from_secs(6);

#[derive(Default)]
struct Flush {
    generation: std::sync::atomic::AtomicU64,
    /// When the oldest unflushed read was recorded, ms since the epoch; 0 for none.
    first: std::sync::atomic::AtomicU64,
}

fn flush_state() -> std::sync::Arc<Flush> {
    crate::db::current_session().scoped::<Flush, Flush>()
}

pub(crate) fn schedule_flush() {
    use std::sync::atomic::Ordering::*;
    if !crate::rt::can_spawn() {
        return;
    }
    let f = flush_state();
    let generation = f.generation.fetch_add(1, SeqCst) + 1;
    let now_ms = crate::clock::now_ms();
    let _ = f.first.compare_exchange(0, now_ms, SeqCst, SeqCst);
    let idle = if crate::signer::is_bunker() { FLUSH_IDLE_REMOTE } else { FLUSH_IDLE };
    let waited = std::time::Duration::from_millis(now_ms.saturating_sub(f.first.load(SeqCst)));
    let delay = idle.min(FLUSH_MAX_WAIT.saturating_sub(waited).max(std::time::Duration::from_millis(50)));
    crate::db::spawn_bound(async move {
        crate::rt::time::sleep(delay).await;
        let f = flush_state();
        // A newer read rescheduled, unless this run has waited its longest.
        let starved = std::time::Duration::from_millis(crate::clock::now_ms().saturating_sub(f.first.load(SeqCst)))
            >= FLUSH_MAX_WAIT;
        if f.generation.load(SeqCst) != generation && !starved {
            return;
        }
        f.first.store(0, SeqCst);
        flush().await;
    });
}

/// Single-flight: two flushes racing would both roll over.
struct FlushLock;

/// Publish what the relays lack, once both documents have been read from them.
pub async fn flush() {
    use crate::synced_prefs::{Pref, is_hydrated, publish_read};
    if !is_hydrated(Pref::Read) || !is_hydrated(Pref::ReadRecent) {
        return;
    }
    let Some(client) = crate::state::nostr_client() else { return };
    let lock = crate::db::current_session().scoped::<FlushLock, tokio::sync::Mutex<()>>();
    let _g = lock.lock().await;
    let (base, recent) = copies();
    let next = with(|s| plan(&s.marks, &base, &recent));
    let sent = crate::signer::unprompted(async { match next {
        Plan::None => Ok(()),
        Plan::Recent(delta) => publish_read(&client, Pref::ReadRecent, &delta.encode()).await,
        // Base first: clearing the recent before the base lands would lose its entries.
        Plan::Rollover => match publish_read(&client, Pref::Read, &base_doc()).await {
            Ok(()) => publish_read(&client, Pref::ReadRecent, &Marks::default().encode()).await,
            e => e,
        },
    } })
    .await;
    if let Err(e) = sent {
        crate::log_warn!("[ReadSync] publish deferred: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(s: &str) -> Key {
        key_of(s)
    }

    fn read(r: u32, at: u32) -> Mark {
        Mark { read: r, read_at: at, ..Mark::default() }
    }

    #[test]
    fn join_is_a_semilattice() {
        let samples = [
            read(10, 5),
            read(8, 7),
            Mark { unread_from: 4, unread_at: 6, ..Mark::default() },
            Mark { read: 3, read_at: 9, unread_from: 2, unread_at: 8 },
            Mark::default(),
        ];
        for a in samples {
            assert_eq!(a.join(a), a);
            for b in samples {
                assert_eq!(a.join(b), b.join(a));
                for c in samples {
                    assert_eq!(a.join(b).join(c), a.join(b.join(c)));
                }
            }
        }
    }

    #[test]
    fn an_unread_mark_lives_until_a_later_read() {
        let marked = read(10, 5).join(Mark { unread_from: 9, unread_at: 6, ..Mark::default() });
        assert_eq!(marked.unread(), Some(9));
        assert_eq!(marked.join(read(10, 7)).unread(), None, "a later read ends it");
        assert_eq!(marked.join(read(12, 4)).unread(), Some(9), "an older read does not");
    }

    #[test]
    fn the_wire_round_trips_and_is_compact() {
        let mut m = Marks::default();
        let base = 1_800_000_000;
        for i in 0..300u32 {
            m.join_one(k(&format!("npub1chat{i}")), read(base - i * 977, base - i * 13));
        }
        m.join_one(k("c"), Mark { read: base, read_at: base, unread_from: base - 50, unread_at: base + 3 });
        let wire = m.encode();
        assert_eq!(Marks::decode(&wire), Some(m.clone()));
        assert!(wire.len() < 301 * 20, "{} bytes", wire.len());
        assert_eq!(Marks::decode(""), Some(Marks::default()));
        assert_eq!(Marks::decode(&Marks::default().encode()), Some(Marks::default()));
    }

    #[test]
    fn hostile_payloads_are_refused() {
        assert_eq!(Marks::decode("not base64!"), None);
        let b64 = |b: &[u8]| crate::simd::base64::STANDARD.encode_to_string(b);
        assert_eq!(Marks::decode(&b64(&[2, 0, 0])), None, "unknown version");
        assert_eq!(Marks::decode(&b64(&[1, 5, 0xff, 0xff, 0x03])), None, "a count the payload can't hold");
        let mut m = Marks::default();
        m.join_one(k("a"), read(100, 100));
        let mut bytes = m.encode_bytes();
        bytes.pop();
        assert_eq!(Marks::decode(&b64(&bytes)), None, "truncated");
        // An offset past the newest stamp would underflow.
        let mut bad = vec![1, 10, 1];
        bad.extend_from_slice(&[0; 8]);
        bad.extend_from_slice(&[11, 0]);
        assert_eq!(Marks::decode(&b64(&bad)), None);
    }

    #[test]
    fn stamps_from_a_fast_clock_are_capped() {
        let mut m = Marks::default();
        let mut far = Marks::default();
        far.join_one(k("a"), read(5_000, 5_000));
        m.join_all(&far, 1_000);
        assert_eq!(m.get(&k("a")), read(1_000 + AHEAD_SECS, 1_000 + AHEAD_SECS));
    }

    #[test]
    fn the_plan_sends_only_the_delta_and_rolls_over_when_it_grows() {
        let mut replica = Marks::default();
        for i in 0..50 {
            replica.join_one(k(&format!("c{i}")), read(1_000 + i, 1_000 + i));
        }
        let base = replica.clone();
        assert_eq!(plan(&replica, &base, &Marks::default()), Plan::None);
        replica.join_one(k("c3"), read(2_000, 2_000));
        let Plan::Recent(delta) = plan(&replica, &base, &Marks::default()) else { panic!() };
        assert_eq!(delta.len(), 1);
        assert_eq!(plan(&replica, &base, &delta), Plan::None, "the relays already hold it");
        for i in 0..200 {
            replica.join_one(k(&format!("n{i}")), read(3_000 + i, 3_000 + i));
        }
        assert_eq!(plan(&replica, &base, &delta), Plan::Rollover);
    }

    #[test]
    fn a_lost_race_is_repaired() {
        // Two devices publish a recent at once; the relay keeps B's.
        let mut a = Marks::default();
        a.join_one(k("x"), read(10, 10));
        let mut b = Marks::default();
        b.join_one(k("y"), read(20, 20));
        let kept = b.clone();
        a.join_all(&kept, 100);
        let Plan::Recent(repair) = plan(&a, &Marks::default(), &kept) else { panic!("A must republish") };
        assert!(repair.0.contains_key(&k("x")) && repair.0.contains_key(&k("y")));
    }

    #[test]
    fn pruning_keeps_the_newest_reads() {
        let mut m = Marks::default();
        for i in 0..400 {
            m.join_one(k(&format!("c{i}")), read(i, i));
        }
        m.prune_to(2_000);
        assert!(m.encoded_len() <= 2_000);
        assert!(m.0.contains_key(&k("c399")) && !m.0.contains_key(&k("c0")));
    }

    /// `cargo test -p vector-core read_sync::tests::sizes -- --ignored --nocapture`: bytes on the
    /// wire per design, for the numbers in the design notes.
    #[test]
    #[ignore]
    fn sizes() {
        use crate::event_size::nip44_encoded;
        // id, pubkey, sig, kind, created_at, the d tag and JSON framing.
        let envelope = |d: &str| 64 + 64 + 128 + 80 + d.len();
        let now = 1_800_000_000u32;
        for n in [50usize, 300, 1000, 2000] {
            let mut bin = Marks::default();
            let mut json = serde_json::Map::new();
            for i in 0..n {
                let id = format!("{:064x}", i * 7919);
                let r = now - (i as u32) * 600;
                bin.join_one(key_of(&id), read(r, r + 5));
                json.insert(format!("c2:{id}"), r.into());
            }
            let json_len = serde_json::to_string(&serde_json::json!({ "readState": json })).unwrap().len();
            let bin_len = bin.encoded_len();
            let mut one = Marks::default();
            one.join_one(key_of("x"), read(now, now));
            let one_json = r#"{"readState":{"c2:0000000000000000000000000000000000000000000000000000000000000000":1800000000}}"#.len();
            println!(
                "n={n:5}  json map {:6} B -> event {:6} B | binary map {:6} B -> event {:6} B | per-read delta: json {} B, binary {} B",
                json_len,
                nip44_encoded(json_len) + envelope("read-state"),
                bin_len,
                nip44_encoded(bin_len) + envelope(READ_D_TAG),
                nip44_encoded(one_json) + envelope("read-state-recent"),
                nip44_encoded(one.encoded_len()) + envelope(READ_RECENT_D_TAG),
            );
        }
        let mut m = Marks::default();
        for i in 0..1000u32 {
            m.join_one(key_of(&format!("c{i}")), read(now - i, now - i));
        }
        let t = std::time::Instant::now();
        for _ in 0..100 {
            std::hint::black_box(Marks::decode(&std::hint::black_box(m.encode())));
        }
        println!("1000-entry encode+decode: {:?} each", t.elapsed() / 100);
    }
}

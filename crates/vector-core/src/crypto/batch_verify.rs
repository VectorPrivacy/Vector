//! Event signatures checked many at a time.
//!
//! One BIP-340 batch equation (nostr-verify) accepts a whole slice of signatures for much
//! less than one libsecp256k1 verification each: 1.7x at 16 signatures, 2.2x at 64 on an
//! M4. Parsed keys are cached, so a sender seen before skips its square root.
//! A slice that fails is narrowed down and its signatures checked one at a time by
//! libsecp256k1, so every `false` is the individual verifier's verdict.
//!
//! Only signatures: callers check the event id first, as `Event::verify` does.

use nostr_sdk::prelude::Event;
use std::sync::Mutex;

/// Verifiers between uses, the most recently used last. Each holds a key cache of about a
/// megabyte: one per thread that ever verified added up to one per core, kept for good. Taken
/// for a use and handed back, the warmest is reused and few are ever made.
static IDLE: Mutex<Vec<nostr_verify::Verifier>> = Mutex::new(Vec::new());

/// Verifiers kept between uses; more made under contention are dropped when done.
const KEPT: usize = 2;

/// What every verifier has done, summed as each is handed back.
static TOTALS: Mutex<nostr_verify::Stats> = Mutex::new(nostr_verify::Stats {
    batches: 0, batches_passed: 0, batched: 0, one_at_a_time: 0, key_hits: 0, key_misses: 0,
});

fn with_verifier<R>(f: impl FnOnce(&mut nostr_verify::Verifier) -> R) -> R {
    let mut v = IDLE.lock().unwrap_or_else(|e| e.into_inner()).pop().unwrap_or_default();
    let before = v.stats();
    let out = f(&mut v);
    let after = v.stats();
    {
        let mut t = TOTALS.lock().unwrap_or_else(|e| e.into_inner());
        t.batches += after.batches - before.batches;
        t.batches_passed += after.batches_passed - before.batches_passed;
        t.batched += after.batched - before.batched;
        t.one_at_a_time += after.one_at_a_time - before.one_at_a_time;
        t.key_hits += after.key_hits - before.key_hits;
        t.key_misses += after.key_misses - before.key_misses;
    }
    let mut idle = IDLE.lock().unwrap_or_else(|e| e.into_inner());
    if idle.len() < KEPT {
        idle.push(v);
    }
    out
}

/// Whether each event's signature is valid for its id and author, in order.
pub fn signatures(events: &[&Event]) -> Vec<bool> {
    // Too few to batch (a live DM): rust-nostr's own check, exactly as before batching.
    if events.len() < nostr_verify::MIN_BATCH {
        return events.iter().map(|e| e.verify_signature()).collect();
    }
    let refs: Vec<nostr_verify::SigRef<'_>> = events
        .iter()
        .map(|e| nostr_verify::SigRef { pubkey: e.pubkey.as_bytes(), msg: e.id.as_bytes(), sig: e.sig.as_bytes() })
        .collect();
    let mut ok = Vec::with_capacity(refs.len());
    with_verifier(|v| v.verify_batch(&refs, &mut ok));
    ok
}

/// Whether one event's signature is valid for its id and author: `Event::verify_signature`,
/// with the author's parsed key from the cache.
pub fn signature(e: &Event) -> bool {
    let sig = nostr_verify::SigRef { pubkey: e.pubkey.as_bytes(), msg: e.id.as_bytes(), sig: e.sig.as_bytes() };
    with_verifier(|v| v.verify_one(&sig))
}

/// Every verifier's counters: batches and how many held, key-cache hits and misses.
pub fn stats() -> nostr_verify::Stats {
    *TOTALS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Verifiers held between uses.
#[cfg(test)]
fn idle() -> usize {
    IDLE.lock().unwrap().len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::*;

    fn note(keys: &Keys, i: usize) -> Event {
        EventBuilder::new(Kind::TextNote, format!("note {i}")).finalize(keys).unwrap()
    }

    #[test]
    fn verdicts_match_each_event_verified_alone() {
        let keys: Vec<Keys> = (0..3).map(|_| Keys::generate()).collect();
        let mut events: Vec<Event> = (0..40).map(|i| note(&keys[i % 3], i)).collect();
        // Signatures moved onto other events: valid signatures, wrong messages.
        for i in [5, 17, 33] {
            events[i].sig = events[i + 1].sig;
        }
        let refs: Vec<&Event> = events.iter().collect();
        let ours = signatures(&refs);
        let theirs: Vec<bool> = events.iter().map(Event::verify_signature).collect();
        assert_eq!(ours, theirs);
        assert_eq!(events.iter().map(signature).collect::<Vec<_>>(), theirs, "one at a time too");
        assert_eq!(ours.iter().filter(|ok| !**ok).count(), 3);
        assert!(signatures(&[]).is_empty());
    }

    #[test]
    fn verifiers_are_shared_and_few_are_kept() {
        let keys = Keys::generate();
        let events: Vec<Event> = (0..8).map(|i| note(&keys, i)).collect();
        let refs: Vec<&Event> = events.iter().collect();
        let threads: Vec<_> = (0..8).map(|_| { let events = events.clone(); std::thread::spawn(move || { let refs: Vec<&Event> = events.iter().collect(); signatures(&refs) }) }).collect();
        for t in threads {
            assert!(t.join().unwrap().iter().all(|ok| *ok));
        }
        assert!(idle() <= KEPT, "{} kept", idle());
        let before = stats();
        signatures(&refs);
        let after = stats();
        assert_eq!(after.batches, before.batches + 1, "one batch counted");
        assert!(after.key_hits > before.key_hits, "the warm verifier knew the key");
    }
}

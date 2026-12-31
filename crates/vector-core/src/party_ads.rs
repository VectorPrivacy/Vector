//! Where each member of a game's voice party can be dialled, as their realtime adverts say it.
//! Kept per account and never written to disk: an address is only good for one party.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Older than this, an advert is history replayed by a sync, not someone to answer.
const FRESH_SECS: u64 = 600;
const MAX_ADDR: usize = 1024;
/// Members' adverts are sender-claimed, so what they can fill is bounded.
const PER_TOPIC: usize = 64;
const PER_MEMBER: usize = 2;
const TOPICS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartyAd {
    pub npub: String,
    /// The chat it was heard in: a party takes adverts from its own chat only.
    pub chat_id: String,
    /// Relay-only, as `xdc::wire` encodes a node.
    pub addr: String,
}

#[derive(Default)]
struct Book {
    /// By topic, oldest topic first.
    heard: Vec<(String, Vec<PartyAd>)>,
    mine: HashMap<String, String>,
}

struct Ads;

fn book() -> Arc<Mutex<Book>> {
    crate::db::current_session().scoped::<Ads, Mutex<Book>>()
}

fn key(topic: &str) -> String {
    topic.to_ascii_uppercase()
}

type Hook = fn(topic: &str, npub: &str);
static HOOK: OnceLock<Hook> = OnceLock::new();

/// Told of each advert as it lands.
pub fn on_heard(hook: Hook) {
    let _ = HOOK.set(hook);
}

/// Take in `npub`'s voice address for `topic`, advertised at `at_secs`.
pub fn note(chat_id: &str, npub: &str, topic: &str, addr: &str, at_secs: u64) {
    if addr.is_empty() || addr.len() > MAX_ADDR || at_secs.saturating_add(FRESH_SECS) < crate::clock::now_secs() {
        return;
    }
    let topic = key(topic);
    let ad = PartyAd { npub: npub.to_string(), chat_id: chat_id.to_string(), addr: addr.to_string() };
    {
        let book = book();
        let mut book = book.lock().unwrap_or_else(|e| e.into_inner());
        let at = match book.heard.iter().position(|(t, _)| *t == topic) {
            Some(at) => at,
            None => {
                if book.heard.len() >= TOPICS {
                    // Never the topic of a party of ours.
                    let Some(old) = book.heard.iter().position(|(t, _)| !book.mine.contains_key(t)) else { return };
                    book.heard.remove(old);
                }
                book.heard.push((topic.clone(), Vec::new()));
                book.heard.len() - 1
            }
        };
        let ads = &mut book.heard[at].1;
        ads.retain(|a| !(a.chat_id == ad.chat_id && a.addr == ad.addr));
        let theirs = |a: &PartyAd| a.chat_id == ad.chat_id && a.npub == ad.npub;
        if ads.iter().filter(|a| theirs(a)).count() >= PER_MEMBER {
            if let Some(oldest) = ads.iter().position(theirs) {
                ads.remove(oldest);
            }
        }
        if ads.len() >= PER_TOPIC {
            ads.remove(0);
        }
        ads.push(ad);
    }
    if let Some(hook) = HOOK.get() {
        hook(&topic, npub);
    }
}

/// `npub` left the game in `chat_id`.
pub fn gone(chat_id: &str, npub: &str, topic: &str) {
    drop_where(topic, |a| a.chat_id == chat_id && a.npub == npub);
}

/// An address that turned out to be closed.
pub fn forget(topic: &str, addr: &str) {
    drop_where(topic, |a| a.addr == addr);
}

fn drop_where(topic: &str, which: impl Fn(&PartyAd) -> bool) {
    let topic = key(topic);
    let book = book();
    let mut book = book.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, ads)) = book.heard.iter_mut().find(|(t, _)| *t == topic) {
        ads.retain(|a| !which(a));
    }
}

/// Everyone heard on `topic` in `chat_id`, oldest first.
pub fn heard(chat_id: &str, topic: &str) -> Vec<PartyAd> {
    let topic = key(topic);
    let book = book();
    let book = book.lock().unwrap_or_else(|e| e.into_inner());
    book.heard.iter().find(|(t, _)| *t == topic).map(|(_, ads)| ads.iter().filter(|a| a.chat_id == chat_id).cloned().collect()).unwrap_or_default()
}

/// Our own voice address on `topic`, which every advert of ours there carries.
pub fn mine(topic: &str) -> Option<String> {
    book().lock().unwrap_or_else(|e| e.into_inner()).mine.get(&key(topic)).cloned()
}

pub fn set_mine(topic: &str, addr: Option<String>) {
    let book = book();
    let mut book = book.lock().unwrap_or_else(|e| e.into_inner());
    match addr {
        Some(a) => book.mine.insert(key(topic), a),
        None => book.mine.remove(&key(topic)),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_party_hears_only_its_own_chat_and_fresh_adverts() {
        let _db = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let topic = "PARTYADSA";
        let now = crate::clock::now_secs();
        note("chat", "npub1a", topic, "a1", now);
        note("dm", "npub1b", topic, "b1", now);
        note("chat", "npub1c", topic, "c-old", now - FRESH_SECS - 1);
        note("chat", "npub1c", topic, &"x".repeat(MAX_ADDR + 1), now);
        assert_eq!(heard("chat", &topic.to_lowercase()).iter().map(|a| a.addr.as_str()).collect::<Vec<_>>(), ["a1"]);

        // A member keeps two addresses at most, the newest.
        note("chat", "npub1a", topic, "a2", now);
        note("chat", "npub1a", topic, "a3", now);
        assert_eq!(heard("chat", topic).iter().map(|a| a.addr.as_str()).collect::<Vec<_>>(), ["a2", "a3"]);

        forget(topic, "a2");
        gone("dm", "npub1a", topic);
        assert_eq!(heard("chat", topic).len(), 1, "a departure elsewhere takes nothing here");
        gone("chat", "npub1a", topic);
        assert!(heard("chat", topic).is_empty());
    }

    #[test]
    fn filling_the_book_never_loses_our_own_party() {
        let _db = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let now = crate::clock::now_secs();
        set_mine("PARTYADSMINE", Some("me".into()));
        note("chat", "npub1a", "PARTYADSMINE", "a", now);
        for i in 0..TOPICS * 2 {
            note("spam", "npub1s", &format!("PARTYADSSPAM{i}"), "s", now);
        }
        assert_eq!(heard("chat", "PARTYADSMINE").len(), 1);
        assert_eq!(mine("partyadsmine").as_deref(), Some("me"));
        set_mine("PARTYADSMINE", None);
        assert_eq!(mine("PARTYADSMINE"), None);
    }
}

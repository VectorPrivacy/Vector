//! Favourite GIFs, synced between an account's devices as a last-writer-wins element set.
//!
//! Each GIF is keyed by its URL and carries the time of its latest add or remove, so two devices
//! editing apart merge to the same set whatever order the copies arrive in. A remove stays as a
//! tombstone until it is old enough that no device can still hold the add it overrides. Only the
//! URL, the size and a thumbhash are kept, never the bytes.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Live favourites one account can hold; keeps the document inside one event.
pub const MAX_FAVOURITES: usize = 200;
/// How long a removal is remembered.
const TOMBSTONE_MS: u64 = 180 * 24 * 3600 * 1000;
/// A URL longer than this is not a GIF link worth keeping.
const MAX_URL: usize = 512;

/// One favourite, or its removal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fav {
    /// Latest add or remove, unix ms.
    pub t: u64,
    /// Removed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub d: bool,
    #[serde(default)]
    pub w: u32,
    #[serde(default)]
    pub h: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub th: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Favs {
    #[serde(default = "one")]
    pub v: u32,
    #[serde(default)]
    pub items: BTreeMap<String, Fav>,
}

fn one() -> u32 {
    1
}

impl Default for Favs {
    fn default() -> Self {
        Self { v: 1, items: BTreeMap::new() }
    }
}

/// A live favourite, newest first in [`Favs::live`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub url: String,
    pub w: u32,
    pub h: u32,
    pub th: Option<String>,
    pub at: u64,
}

impl Favs {
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"v\":1,\"items\":{}}".to_string())
    }

    pub fn contains(&self, url: &str) -> bool {
        self.items.get(url).is_some_and(|f| !f.d)
    }

    pub fn live(&self) -> Vec<Entry> {
        let mut out: Vec<Entry> = self
            .items
            .iter()
            .filter(|(_, f)| !f.d)
            .map(|(u, f)| Entry { url: u.clone(), w: f.w, h: f.h, th: f.th.clone(), at: f.t })
            .collect();
        out.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.url.cmp(&b.url)));
        out
    }

    fn live_count(&self) -> usize {
        self.items.values().filter(|f| !f.d).count()
    }

    /// Merge `other` in: per URL the later stamp wins, a removal beating an add at the same stamp.
    /// Returns whether anything here changed.
    pub fn join(&mut self, other: &Favs) -> bool {
        let mut changed = false;
        for (url, theirs) in &other.items {
            if url.len() > MAX_URL {
                continue;
            }
            let wins = match self.items.get(url) {
                None => true,
                Some(mine) => theirs.t > mine.t || (theirs.t == mine.t && theirs.d && !mine.d),
            };
            if wins {
                self.items.insert(url.clone(), theirs.clone());
                changed = true;
            }
        }
        changed
    }

    /// Add or remove one GIF at `now_ms`. Returns whether the set changed.
    pub fn set(&mut self, url: &str, on: bool, size: (u32, u32), thumbhash: Option<String>, now_ms: u64) -> Result<bool, String> {
        if url.is_empty() || url.len() > MAX_URL {
            return Err("not a GIF link".to_string());
        }
        let was = self.contains(url);
        if was == on {
            return Ok(false);
        }
        if on && self.live_count() >= MAX_FAVOURITES {
            return Err(format!("favourites are full ({MAX_FAVOURITES} GIFs)"));
        }
        let t = now_ms.max(self.items.get(url).map_or(0, |f| f.t + 1));
        let kept = self.items.get(url);
        let fav = if on {
            Fav {
                t,
                d: false,
                w: size.0,
                h: size.1,
                th: thumbhash.or_else(|| kept.and_then(|f| f.th.clone())),
            }
        } else {
            Fav { t, d: true, w: 0, h: 0, th: None }
        };
        self.items.insert(url.to_string(), fav);
        self.prune(now_ms);
        Ok(true)
    }

    fn prune(&mut self, now_ms: u64) {
        self.items.retain(|_, f| !f.d || now_ms.saturating_sub(f.t) < TOMBSTONE_MS);
    }
}

pub fn load() -> Favs {
    crate::synced_prefs::load_local_raw(crate::synced_prefs::Pref::Gifs)
        .map(|s| Favs::from_json(&s))
        .unwrap_or_default()
}

/// Favourite or unfavourite one GIF on this device; the relays follow shortly after.
/// Returns whether the set changed.
pub fn set(url: &str, on: bool, size: (u32, u32), thumbhash: Option<String>) -> Result<bool, String> {
    crate::synced_prefs::edit_favs(|favs| favs.set(url, on, size, thumbhash, crate::clock::now_ms()))
}

/// Fold a relay copy into the local one. `save` writes the merged document; the answer is
/// `(changed, relays_lack_something)`.
pub(crate) fn merge_remote(local: &Favs, json: &str) -> (Favs, bool, bool) {
    let theirs = Favs::from_json(json);
    let mut merged = local.clone();
    let changed = merged.join(&theirs);
    let relays_lack = {
        let mut probe = theirs.clone();
        probe.join(&merged)
    };
    (merged, changed, relays_lack)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(f: &mut Favs, u: &str, t: u64) {
        f.set(u, true, (10, 10), None, t).unwrap();
    }

    #[test]
    fn concurrent_edits_merge_without_losing_items() {
        let mut a = Favs::default();
        let mut b = Favs::default();
        add(&mut a, "x", 1);
        add(&mut b, "y", 2);
        let mut ab = a.clone();
        ab.join(&b);
        let mut ba = b.clone();
        ba.join(&a);
        assert_eq!(ab, ba);
        assert!(ab.contains("x") && ab.contains("y"));
    }

    #[test]
    fn later_stamp_wins_and_removal_wins_a_tie() {
        let mut a = Favs::default();
        add(&mut a, "x", 5);
        let mut b = a.clone();
        b.set("x", false, (0, 0), None, 9).unwrap();
        a.join(&b);
        assert!(!a.contains("x"));
        // A re-add after the removal brings it back everywhere.
        let mut c = a.clone();
        c.set("x", true, (1, 1), None, 20).unwrap();
        a.join(&c);
        assert!(a.contains("x"));
        // Same stamp: the removal stands.
        let mut p = Favs::default();
        let mut q = Favs::default();
        add(&mut p, "z", 7);
        q.items.insert("z".into(), Fav { t: 7, d: true, w: 0, h: 0, th: None });
        let mut pq = p.clone();
        pq.join(&q);
        let mut qp = q.clone();
        qp.join(&p);
        assert_eq!(pq, qp);
        assert!(!pq.contains("z"));
    }

    #[test]
    fn join_is_idempotent() {
        let mut a = Favs::default();
        add(&mut a, "x", 1);
        let copy = a.clone();
        assert!(!a.join(&copy));
    }

    #[test]
    fn old_tombstones_are_dropped_and_the_cap_holds() {
        let mut a = Favs::default();
        add(&mut a, "gone", 1);
        a.set("gone", false, (0, 0), None, 2).unwrap();
        add(&mut a, "later", TOMBSTONE_MS + 10);
        assert!(!a.items.contains_key("gone"));
        let mut full = Favs::default();
        for i in 0..MAX_FAVOURITES {
            add(&mut full, &format!("u{i}"), 1);
        }
        assert!(full.set("one-more", true, (1, 1), None, 2).is_err());
    }

    #[test]
    fn newest_first() {
        let mut a = Favs::default();
        add(&mut a, "old", 1);
        add(&mut a, "new", 2);
        assert_eq!(a.live()[0].url, "new");
    }
}

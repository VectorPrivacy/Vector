//! DM pushes kept while their owner is at a computer. A phone is a hold id; it is rung unless a
//! computer says the message was read, and every way of being unsure rings it.
//!
//! What is kept is journalled, sealed with the same key as the bells, so a restart loses nothing.

use std::collections::{BTreeMap, HashMap};
use std::fs::{File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vector_push::bell::keys::{dec, enc, h, open, seal, K};
use vector_push::desk::{is_hex, Lease, Read};

/// The longest one word holds, whatever it asks.
const LEASE_MOST: u64 = 600;
/// Past these a push is sent at once instead.
const HELD_MOST: usize = 20_000;
const HELD_PER_PHONE: usize = 200;
const PHONES_MOST: usize = 100_000;
const COMPUTERS_PER_PHONE: usize = 8;
const SEEN_PER_PHONE: usize = 200;
/// A read is remembered this long for the push it beats here.
const SEEN_FOR_MS: u64 = 90_000;
/// A sender's app publishes its push this long after the message at most, when it names none.
const AFTER: std::ops::RangeInclusive<i64> = -2..=15;
/// A restart gives reads said meanwhile this long to arrive.
const SETTLE_MS: u64 = 3_000;
/// A journal past this, and past twice what it keeps, is written out afresh.
const COMPACT_AT: u64 = 4 << 20;

/// One push that may wait.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pending {
    pub endpoint: String,
    pub vapid: String,
    /// The ticket's capability id, for a mute made while it waits.
    pub cap: String,
    pub body: Vec<u8>,
    pub ttl: u32,
    pub h: String,
    pub w: String,
    /// The message's seen tag, empty from an app that sends none.
    pub i: String,
    /// When its sender published it, unix seconds on their clock.
    pub sent: u64,
    /// The message's own time, unix ms, or its sender's publish time where an app gives none.
    pub order: u64,
    /// When it got here, unix ms.
    pub arrived: u64,
}

#[derive(Debug)]
pub enum Offer {
    /// Push it now.
    Send(Box<Pending>),
    Kept,
    /// Already read: nothing to say.
    Read,
}

struct Held {
    push: Pending,
    due: u64,
    /// Handed out for delivery, and kept until it is done.
    out: bool,
}

struct Seen {
    read: Read,
    used: bool,
    at: u64,
}

#[derive(Default)]
struct Phone {
    /// Computer → (held until unix secs, the stamp of its word).
    leases: HashMap<String, (u64, u64)>,
    held: BTreeMap<u64, Held>,
    seen: Vec<Seen>,
}

impl Phone {
    fn leased(&self, now_ms: u64) -> bool {
        self.leases.values().any(|(until, _)| *until > now_ms / 1000)
    }

    fn waiting(&self, w: &str) -> Vec<u64> {
        self.held.iter().filter(|(_, x)| !x.out && x.push.w == w).map(|(id, _)| *id).collect()
    }
}

#[derive(Serialize, Deserialize)]
enum Entry {
    Add(u64, Pending),
    Remove(u64),
    Lease(String, String, u64, u64),
}

#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub kept: u64,
    pub read: u64,
    pub rung: u64,
}

pub struct Desk {
    phones: HashMap<String, Phone>,
    held: usize,
    next: u64,
    wait_ms: u64,
    journal: Option<Journal>,
    pub counts: Counts,
}

impl Desk {
    /// `at` is where pushes wait on disk. Without it, or a key, none are kept.
    pub fn open(at: Option<(&Path, K)>, wait_ms: u64, now_ms: u64) -> Desk {
        let mut desk = Desk { phones: HashMap::new(), held: 0, next: 0, wait_ms, journal: None, counts: Counts::default() };
        let Some((path, rest)) = at else { return desk };
        let key = h("vector-pusher/held", &[&rest]);
        match Journal::replay(path, &key) {
            Ok(entries) => entries.into_iter().for_each(|e| desk.replay(e, now_ms)),
            Err(e) => eprintln!("held pushes: can't read {}: {e}", path.display()),
        }
        let mut journal = Journal { path: path.into(), key, file: None, len: 0, live: 0, dirty: false };
        match journal.rewrite(desk.entries()) {
            Ok(()) => desk.journal = Some(journal),
            Err(e) => eprintln!("held pushes are off: can't write {}: {e}", path.display()),
        }
        desk
    }

    fn replay(&mut self, e: Entry, now_ms: u64) {
        match e {
            Entry::Add(id, push) => {
                self.next = self.next.max(id + 1);
                let due = (push.arrived + self.wait_ms).max(now_ms + SETTLE_MS);
                let phone = self.phones.entry(push.h.clone()).or_default();
                if phone.held.insert(id, Held { push, due, out: false }).is_none() {
                    self.held += 1;
                }
            }
            Entry::Remove(id) => {
                for phone in self.phones.values_mut() {
                    if phone.held.remove(&id).is_some() {
                        self.held -= 1;
                        break;
                    }
                }
            }
            Entry::Lease(h, c, until, s) => {
                self.phones.entry(h).or_default().leases.insert(c, (until, s));
            }
        }
    }

    fn entries(&self) -> Vec<Entry> {
        let mut out = Vec::new();
        for (h, phone) in &self.phones {
            out.extend(phone.leases.iter().map(|(c, (until, s))| Entry::Lease(h.clone(), c.clone(), *until, *s)));
            out.extend(phone.held.iter().map(|(id, x)| Entry::Add(*id, x.push.clone())));
        }
        out
    }

    fn note(&mut self, e: Entry) -> bool {
        let Some(journal) = &mut self.journal else { return false };
        match journal.append(&e) {
            Ok(()) => true,
            Err(err) => {
                eprintln!("held pushes: can't write: {err}");
                false
            }
        }
    }

    fn forget(&mut self, h: &str, id: u64) {
        if self.phones.get_mut(h).is_some_and(|p| p.held.remove(&id).is_some()) {
            self.held -= 1;
            self.note(Entry::Remove(id));
        }
    }

    pub fn offer(&mut self, push: Pending, now_ms: u64) -> Offer {
        let Some(phone) = self.phones.get_mut(&push.h) else { return Offer::Send(Box::new(push)) };
        phone.seen.retain(|s| s.at + SEEN_FOR_MS > now_ms);
        let seen = phone.seen.iter_mut().filter(|s| s.read.w == push.w);
        let read = if push.i.is_empty() {
            seen.filter(|s| !s.used && AFTER.contains(&(push.sent as i64 - s.read.t as i64))).min_by_key(|s| push.sent.abs_diff(s.read.t))
        } else {
            seen.filter(|s| s.read.i == push.i).next()
        };
        if let Some(s) = read {
            s.used = true;
            self.counts.read += 1;
            return Offer::Read;
        }
        if !phone.leased(now_ms) || phone.held.len() >= HELD_PER_PHONE || self.held >= HELD_MOST {
            return Offer::Send(Box::new(push));
        }
        let id = self.next;
        if !self.note(Entry::Add(id, push.clone())) {
            return Offer::Send(Box::new(push));
        }
        self.next += 1;
        let due = now_ms + self.wait_ms;
        self.phones.entry(push.h.clone()).or_default().held.insert(id, Held { push, due, out: false });
        self.held += 1;
        self.counts.kept += 1;
        Offer::Kept
    }

    /// A computer's word. What it releases is returned to be pushed.
    pub fn word(&mut self, lease: Lease, now_ms: u64) -> Vec<(u64, Pending)> {
        let mut out = Vec::new();
        if lease.c.len() > 32 {
            return out;
        }
        for word in lease.desk.into_iter().take(vector_push::desk::PHONES_MOST) {
            if !is_hex(&word.h, 32) || (!self.phones.contains_key(&word.h) && self.phones.len() >= PHONES_MOST) {
                continue;
            }
            for read in word.r.into_iter().take(vector_push::desk::READS_PER_LEASE) {
                self.read(&word.h, read, now_ms);
            }
            let until = word.u.min(now_ms / 1000 + LEASE_MOST);
            let phone = self.phones.entry(word.h.clone()).or_default();
            if phone.leases.get(&lease.c).is_none_or(|(_, s)| *s < lease.s) {
                if phone.leases.len() >= COMPUTERS_PER_PHONE && !phone.leases.contains_key(&lease.c) {
                    if let Some(c) = phone.leases.iter().min_by_key(|(_, (until, _))| *until).map(|(c, _)| c.clone()) {
                        phone.leases.remove(&c);
                    }
                }
                phone.leases.insert(lease.c.clone(), (until, lease.s));
                self.note(Entry::Lease(word.h.clone(), lease.c.clone(), until, lease.s));
            }
            if self.phones.get(&word.h).is_some_and(|p| !p.leased(now_ms)) {
                out.extend(self.release(&word.h, |_| true));
            }
        }
        out
    }

    fn read(&mut self, h: &str, read: Read, now_ms: u64) {
        if read.w.len() != 32 || read.i.len() != 32 {
            return;
        }
        let phone = self.phones.entry(h.to_string()).or_default();
        phone.seen.retain(|s| s.at + SEEN_FOR_MS > now_ms);
        if phone.seen.iter().any(|s| s.read.w == read.w && s.read.i == read.i) {
            return;
        }
        let waiting = phone.held.iter().filter(|(_, x)| !x.out && x.push.w == read.w);
        let mut gone: Vec<u64> = waiting.clone().filter(|(_, x)| x.push.i == read.i).map(|(id, _)| *id).collect();
        if gone.is_empty() {
            gone.extend(
                waiting
                    .filter(|(_, x)| x.push.i.is_empty() && AFTER.contains(&(x.push.sent as i64 - read.t as i64)))
                    .min_by_key(|(_, x)| x.push.sent.abs_diff(read.t))
                    .map(|(id, _)| *id),
            );
        }
        if phone.seen.len() >= SEEN_PER_PHONE {
            phone.seen.remove(0);
        }
        phone.seen.push(Seen { used: !gone.is_empty(), read, at: now_ms });
        self.counts.read += gone.len() as u64;
        for id in gone {
            self.forget(h, id);
        }
    }

    /// One push a chat: the newest of those waiting, for each chat `which` picks.
    fn release(&mut self, h: &str, which: impl Fn(&Held) -> bool) -> Vec<(u64, Pending)> {
        let Some(phone) = self.phones.get(h) else { return Vec::new() };
        let mut chats: Vec<String> = phone.held.values().filter(|x| !x.out && which(x)).map(|x| x.push.w.clone()).collect();
        chats.sort();
        chats.dedup();
        let mut out = Vec::new();
        for w in chats {
            let Some(phone) = self.phones.get_mut(h) else { break };
            let ids = phone.waiting(&w);
            let Some(newest) = ids.iter().copied().max_by_key(|id| (phone.held[id].push.order, *id)) else { continue };
            let held = phone.held.get_mut(&newest).expect("just listed");
            held.out = true;
            out.push((newest, held.push.clone()));
            self.counts.rung += 1;
            for id in ids.into_iter().filter(|id| *id != newest) {
                self.forget(h, id);
            }
        }
        out
    }

    /// What has waited long enough.
    pub fn due(&mut self, now_ms: u64) -> Vec<(u64, Pending)> {
        let ready: Vec<String> = self.phones.iter().filter(|(_, p)| p.held.values().any(|x| !x.out && x.due <= now_ms)).map(|(h, _)| h.clone()).collect();
        ready.iter().flat_map(|h| self.release(h, |x| x.due <= now_ms)).collect()
    }

    pub fn next_due(&self) -> Option<u64> {
        self.phones.values().flat_map(|p| p.held.values()).filter(|x| !x.out).map(|x| x.due).min()
    }

    /// Delivered, or given up on.
    pub fn done(&mut self, h: &str, id: u64) {
        self.forget(h, id);
    }

    /// Flush to the disk itself, drop what has run out, and rewrite a journal grown long.
    pub fn tidy(&mut self, now_ms: u64) {
        self.phones.retain(|_, p| {
            p.seen.retain(|s| s.at + SEEN_FOR_MS > now_ms);
            p.leases.retain(|_, (until, _)| *until + LEASE_MOST > now_ms / 1000);
            !p.held.is_empty() || !p.leases.is_empty() || !p.seen.is_empty()
        });
        if self.journal.as_ref().is_some_and(Journal::long) {
            let entries = self.entries();
            if let Some(journal) = &mut self.journal {
                if let Err(e) = journal.rewrite(entries) {
                    eprintln!("held pushes: can't rewrite: {e}");
                }
            }
        }
        if let Some(journal) = &mut self.journal {
            journal.sync();
        }
    }
}

struct Journal {
    path: PathBuf,
    key: K,
    file: Option<File>,
    len: u64,
    /// Its length when last written afresh.
    live: u64,
    dirty: bool,
}

impl Journal {
    fn replay(path: &Path, key: &K) -> io::Result<Vec<Entry>> {
        let mut bytes = Vec::new();
        match File::open(path) {
            Ok(mut f) => f.read_to_end(&mut bytes)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let (mut at, mut out) = (0, Vec::new());
        // A record a crash cut short ends it.
        while let Some(n) = bytes.get(at..at + 4).map(|n| u32::from_be_bytes(n.try_into().expect("four bytes")) as usize) {
            let Some(e) = bytes.get(at + 4..at + 4 + n).and_then(|r| open(key, r)).and_then(|b| dec::<Entry>(&b)) else { break };
            out.push(e);
            at += 4 + n;
        }
        if at < bytes.len() && out.is_empty() {
            let aside = path.with_extension(format!("unreadable-{}", crate::unix_now()));
            eprintln!("held pushes: {} doesn't open with this key; moved to {}", path.display(), aside.display());
            std::fs::rename(path, aside)?;
        }
        Ok(out)
    }

    fn record(&self, e: &Entry) -> Vec<u8> {
        let sealed = seal(&self.key, &enc(e));
        let mut out = (sealed.len() as u32).to_be_bytes().to_vec();
        out.extend(sealed);
        out
    }

    fn append(&mut self, e: &Entry) -> io::Result<()> {
        let record = self.record(e);
        let file = self.file.as_mut().ok_or_else(|| io::Error::other("closed after a failed write"))?;
        // One write: a crash of ours leaves it whole in the system's hands.
        if let Err(e) = file.write_all(&record) {
            // A half-written record would hide every one after it.
            self.file = None;
            return Err(e);
        }
        self.len += record.len() as u64;
        self.dirty = true;
        Ok(())
    }

    fn long(&self) -> bool {
        self.file.is_none() || self.len > COMPACT_AT.max(2 * self.live)
    }

    fn rewrite(&mut self, entries: Vec<Entry>) -> io::Result<()> {
        let tmp = self.path.with_extension("tmp");
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&tmp)?;
        let bytes: Vec<u8> = entries.iter().flat_map(|e| self.record(e)).collect();
        file.write_all(&bytes)?;
        file.sync_all()?;
        std::fs::rename(&tmp, &self.path)?;
        #[cfg(unix)]
        if let Some(dir) = self.path.parent() {
            File::open(if dir.as_os_str().is_empty() { Path::new(".") } else { dir })?.sync_all()?;
        }
        (self.file, self.len, self.live, self.dirty) = (Some(file), bytes.len() as u64, bytes.len() as u64, false);
        Ok(())
    }

    fn sync(&mut self) {
        if std::mem::take(&mut self.dirty) {
            if let Some(f) = &self.file {
                if let Err(e) = f.sync_data() {
                    eprintln!("held pushes: can't flush: {e}");
                    self.file = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector_push::desk::Phone as Word;

    const NOW: u64 = 1_900_000_000_000;
    const T: u64 = NOW / 1000;

    fn hex(c: char) -> String {
        std::iter::repeat_n(c, 32).collect()
    }

    fn push(w: char, i: Option<char>, sent: u64) -> Pending {
        Pending {
            endpoint: "https://web.push.apple.com/x".into(),
            vapid: "k".into(),
            cap: "c".into(),
            body: vec![w as u8; 8],
            ttl: 600,
            h: hex('a'),
            w: hex(w),
            i: i.map(hex).unwrap_or_default(),
            sent,
            order: sent * 1000,
            arrived: NOW,
        }
    }

    fn read(w: char, i: char, t: u64) -> Read {
        Read { w: hex(w), i: hex(i), t }
    }

    fn word(c: &str, s: u64, until: u64, r: Vec<Read>) -> Lease {
        Lease { v: 1, desk: vec![Word { h: hex('a'), u: until, r }], c: c.into(), s, p: String::new() }
    }

    fn dir() -> PathBuf {
        let d = std::env::temp_dir().join(format!("vector-desk-{}", nostr_sdk::prelude::Keys::generate().public_key().to_hex()));
        std::fs::create_dir_all(&d).unwrap();
        d.join("held")
    }

    fn desk(path: &Path) -> Desk {
        Desk::open(Some((path, [7; 32])), 30_000, NOW)
    }

    fn kept(d: &mut Desk, p: Pending) -> bool {
        matches!(d.offer(p, NOW), Offer::Kept)
    }

    fn sent(d: &mut Desk, p: Pending) -> bool {
        matches!(d.offer(p, NOW), Offer::Send(_))
    }

    #[test]
    fn nothing_waits_without_a_computer_holding_it() {
        let mut d = desk(&dir());
        assert!(sent(&mut d, push('b', Some('1'), T)));
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        assert!(kept(&mut d, push('b', Some('2'), T)));
        assert!(matches!(d.offer(push('b', Some('3'), T), NOW + 301_000), Offer::Send(_)), "a lapsed hold is no hold");
    }

    #[test]
    fn a_lease_is_never_longer_than_allowed() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, u64::MAX, vec![]), NOW);
        assert!(matches!(d.offer(push('b', None, T), NOW + (LEASE_MOST + 1) * 1000), Offer::Send(_)));
    }

    #[test]
    fn unread_rings_once_a_chat_with_the_newest() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        for (w, i, at) in [('b', '1', T), ('b', '2', T + 2), ('c', '3', T + 1)] {
            assert!(kept(&mut d, push(w, Some(i), at)));
        }
        assert!(d.due(NOW + 29_999).is_empty());
        let mut out = d.due(NOW + 30_000);
        out.sort_by_key(|(_, p)| p.w.clone());
        assert_eq!(out.iter().map(|(_, p)| (p.w.clone(), p.i.clone())).collect::<Vec<_>>(), [(hex('b'), hex('2')), (hex('c'), hex('3'))]);
        assert!(d.due(NOW + 60_000).is_empty(), "handed out once");
        for (id, p) in out {
            d.done(&p.h, id);
        }
        assert_eq!(d.held, 0);
    }

    #[test]
    fn the_newest_message_rings_however_the_pushes_arrive() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        // Each sender's jitter can publish a later message first.
        for (i, order, sent) in [('3', 30, T), ('1', 10, T + 4), ('2', 20, T + 2)] {
            kept(&mut d, Pending { order, ..push('b', Some(i), sent) });
        }
        let out = d.due(NOW + 30_000);
        assert_eq!((out.len(), out[0].1.i.clone()), (1, hex('3')));
    }

    #[test]
    fn reading_one_leaves_the_others_to_ring() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        kept(&mut d, push('b', Some('1'), T));
        kept(&mut d, push('b', Some('2'), T + 1));
        d.word(word("mac", 2, T + 300, vec![read('b', '1', T)]), NOW);
        let out = d.due(NOW + 30_000);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].1.i, hex('2'));
    }

    #[test]
    fn a_read_beating_its_push_here_still_drops_it() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, T + 300, vec![read('b', '1', T)]), NOW);
        assert!(matches!(d.offer(push('b', Some('1'), T + 3), NOW), Offer::Read));
        assert!(kept(&mut d, push('b', Some('2'), T + 3)), "and nothing else");
        // From another chat, the same message tag means nothing.
        assert!(kept(&mut d, push('c', Some('1'), T + 3)));
    }

    #[test]
    fn an_app_that_names_no_message_is_matched_one_for_one_by_time() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        kept(&mut d, push('b', None, T + 2));
        kept(&mut d, push('b', None, T + 9));
        d.word(word("mac", 2, T + 300, vec![read('b', '1', T)]), NOW);
        d.word(word("mac", 3, T + 300, vec![read('b', '1', T)]), NOW);
        assert_eq!(d.held, 1, "one read, said twice, drops one push");
        assert_eq!(d.due(NOW + 30_000)[0].1.sent, T + 9);

        d.word(word("mac", 4, T + 300, vec![read('c', '4', T)]), NOW);
        assert!(matches!(d.offer(push('c', None, T + 4), NOW), Offer::Read));
        assert!(kept(&mut d, push('c', None, T + 5)), "its one push was used up");
        d.word(word("mac", 5, T + 300, vec![read('e', '5', T)]), NOW);
        assert!(kept(&mut d, push('e', None, T + 16)), "sent too long after to be that message");
        assert!(kept(&mut d, push('e', None, T - 3)), "and one sent before it is another");
    }

    #[test]
    fn letting_go_releases_at_once_unless_another_computer_holds() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        d.word(word("pc", 1, T + 300, vec![]), NOW);
        kept(&mut d, push('b', Some('1'), T));
        assert!(d.word(word("mac", 2, 0, vec![]), NOW).is_empty(), "the PC still holds");
        assert_eq!(d.word(word("pc", 2, 0, vec![]), NOW).len(), 1);
    }

    #[test]
    fn a_late_older_word_changes_nothing() {
        let mut d = desk(&dir());
        d.word(word("mac", 5, 0, vec![]), NOW);
        d.word(word("mac", 4, T + 300, vec![]), NOW);
        assert!(sent(&mut d, push('b', None, T)));
    }

    #[test]
    fn a_restart_keeps_what_was_waiting_and_who_held_it() {
        let path = dir();
        let mut d = desk(&path);
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        kept(&mut d, push('b', Some('1'), T));
        kept(&mut d, push('c', Some('2'), T));
        d.word(word("mac", 2, T + 300, vec![read('c', '2', T)]), NOW);
        drop(d);
        let raw = std::fs::read(&path).unwrap();
        assert!(!raw.windows(3).any(|w| w == b"web"), "no push address in the clear");

        let mut d = Desk::open(Some((&path, [7; 32])), 30_000, NOW + 100_000);
        assert!(d.due(NOW + 100_000).is_empty(), "a moment for reads said meanwhile");
        let out = d.due(NOW + 103_000);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].1, push('b', Some('1'), T));
        assert!(matches!(d.offer(push('b', Some('3'), T), NOW + 100_000), Offer::Kept), "the hold came back");
        // Not done with: a restart mid-delivery sends it again rather than never.
        drop(d);
        assert_eq!(desk(&path).held, 2);
    }

    #[test]
    fn a_journal_cut_short_keeps_what_came_before() {
        let path = dir();
        let mut d = desk(&path);
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        kept(&mut d, push('b', Some('1'), T));
        kept(&mut d, push('c', Some('2'), T));
        drop(d);
        let raw = std::fs::read(&path).unwrap();
        std::fs::write(&path, &raw[..raw.len() - 5]).unwrap();
        assert_eq!(desk(&path).held, 1);
    }

    #[test]
    fn without_somewhere_to_keep_it_a_push_goes_straight_out() {
        let mut d = Desk::open(None, 30_000, NOW);
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        assert!(sent(&mut d, push('b', Some('1'), T)));
        let mut d = Desk::open(Some((Path::new("/proc/no/such/dir"), [0; 32])), 30_000, NOW);
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        assert!(sent(&mut d, push('b', Some('1'), T)));
    }

    #[test]
    fn a_phone_past_its_room_is_rung_at_once() {
        let mut d = desk(&dir());
        d.word(word("mac", 1, T + 300, vec![]), NOW);
        for i in 0..HELD_PER_PHONE {
            assert!(kept(&mut d, push('b', None, T + i as u64)));
        }
        assert!(sent(&mut d, push('b', None, T)));
    }
}

//! What bells keep on disk: a snapshot of the state, and a journal of what changed since. Both
//! are sealed with a key in a file of its own, which can live on another disk.
//!
//! `snap` names the journal that follows it (`log.<n>`), so a crash at any point leaves one pair
//! that agrees.

use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use vector_push::bell::disk;
use vector_push::bell::keys::{dec, enc, h, open, seal, K};
use vector_push::bell::matcher::{Entry, Matcher, BUDGET};

/// A journal past this, and past the snapshot's own size, is folded into a new snapshot.
const LOG_LIMIT: u64 = 64 << 20;

pub struct Store {
    dir: PathBuf,
    rest: K,
    gen: u64,
    seq: u64,
    log: File,
    log_len: u64,
    snap_len: u64,
    dirty: bool,
    noted: bool,
    /// A write failed: what is in memory is ahead of the disk until the next snapshot.
    pub broken: bool,
}

impl Store {
    /// The state as it was, and where it goes on being written.
    pub fn open(dir: &Path, rest: K, budget: Option<usize>) -> io::Result<(Store, Matcher)> {
        std::fs::create_dir_all(dir)?;
        private(dir, 0o700);
        let snap = dir.join("snap");
        let (mut gen, mut state, mut snap_len) = (0, Matcher::default(), 0);
        if let Some(f) = open_file(&snap)? {
            let len = f.metadata()?.len();
            match disk::read::<(u64, Matcher)>(&key(&rest, "snap", 0), BufReader::new(f))? {
                Some((g, mut m)) => {
                    m.reindex();
                    (gen, state, snap_len) = (g, m, len);
                }
                None => {
                    // Phones register again by themselves, so a fresh start beats no start. The
                    // old state stays beside it, in case the key file was the wrong one.
                    let aside = dir.join(format!("snap.unreadable-{}", crate::unix_now()));
                    eprintln!("bells: {} doesn't open with this key; moved to {}", snap.display(), aside.display());
                    std::fs::rename(&snap, aside)?;
                }
            }
        }
        // Before the journal: what gave way then gives way again.
        state.set_budget(budget.unwrap_or(BUDGET));
        let k = key(&rest, "log", gen);
        let (mut at, mut seq) = (0, 0u64);
        if let Some(mut log) = if snap_len > 0 { Records::open(&log_path(dir, gen))? } else { None } {
            while let Some(record) = log.next()? {
                let Some((n, e)) = open(&k, &record).and_then(|b| dec::<(u64, Entry)>(&b)) else { break };
                if n != seq {
                    break;
                }
                let _ = state.apply(e);
                seq += 1;
                log.at += 4 + record.len() as u64;
            }
            at = log.at;
            if at < log.len {
                eprintln!("bells: the last {} bytes of the journal were cut short by a crash", log.len - at);
            }
        }
        let mut store = Store { dir: dir.into(), rest, gen, seq, log: File::open(dir)?, log_len: at, snap_len, dirty: false, noted: false, broken: false };
        // Starting from a new snapshot drops a torn tail and an old journal in one step.
        store.snapshot(&state)?;
        Ok((store, state))
    }

    /// Write down a change. It is safe once [`sync`](Self::sync) returns.
    pub fn append(&mut self, e: &[u8]) {
        self.note(e);
        self.dirty |= !self.broken;
    }

    /// Written, but not worth a disk flush of its own: a ring already taken. A crash keeps it, and
    /// [`settle`](Self::settle) puts it past a power cut within a second.
    pub fn note(&mut self, e: &[u8]) {
        if self.broken {
            return;
        }
        // The same bytes as `enc(&(seq, entry))`, without encoding the entry twice.
        let mut plain = enc(&self.seq);
        plain.extend(e);
        let sealed = seal(&key(&self.rest, "log", self.gen), &plain);
        let mut out = (sealed.len() as u32).to_be_bytes().to_vec();
        out.extend(sealed);
        match self.log.write_all(&out) {
            Ok(()) => {
                self.seq += 1;
                self.log_len += out.len() as u64;
                self.noted = true;
            }
            Err(e) => self.fail(e),
        }
    }

    pub fn sync(&mut self) {
        if self.dirty {
            self.settle();
        }
    }

    /// Flush whatever was written, whether or not anything waits on it.
    pub fn settle(&mut self) {
        if self.noted && !self.broken {
            match self.log.sync_data() {
                Ok(()) => (self.noted, self.dirty) = (false, false),
                Err(e) => self.fail(e),
            }
        }
    }

    fn fail(&mut self, e: io::Error) {
        eprintln!("bells: can't write to {}: {e}", self.dir.display());
        self.broken = true;
    }

    pub fn wants_snapshot(&self) -> bool {
        self.broken || self.log_len > LOG_LIMIT.max(self.snap_len)
    }

    /// Fold everything into one file and start an empty journal after it.
    pub fn snapshot(&mut self, state: &Matcher) -> io::Result<()> {
        let gen = self.gen + 1;
        let log = create(&log_path(&self.dir, gen))?;
        log.sync_all()?;
        let tmp = self.dir.join("snap.tmp");
        let mut f = create(&tmp)?;
        let len = disk::write(&key(&self.rest, "snap", 0), &(gen, state), &mut f)?;
        f.sync_all()?;
        std::fs::rename(&tmp, self.dir.join("snap"))?;
        // The disk may name the new journal from here on: nothing more belongs in the old one.
        self.broken = true;
        #[cfg(unix)]
        File::open(&self.dir)?.sync_all()?;
        let old = log_path(&self.dir, self.gen);
        (self.gen, self.seq, self.log, self.log_len) = (gen, 0, log, 0);
        (self.snap_len, self.dirty, self.noted, self.broken) = (len, false, false, false);
        let _ = std::fs::remove_file(old);
        Ok(())
    }
}

fn key(rest: &K, what: &str, gen: u64) -> K {
    h(what, &[rest, &gen.to_be_bytes()])
}

fn log_path(dir: &Path, gen: u64) -> PathBuf {
    dir.join(format!("log.{gen}"))
}

/// Reads a journal one record at a time.
struct Records {
    from: BufReader<File>,
    at: u64,
    len: u64,
}

impl Records {
    fn open(path: &Path) -> io::Result<Option<Records>> {
        let Some(f) = open_file(path)? else { return Ok(None) };
        let len = f.metadata()?.len();
        Ok(Some(Records { from: BufReader::new(f), at: 0, len }))
    }

    /// `None` at the end, or where a crash cut the last one short.
    fn next(&mut self) -> io::Result<Option<Vec<u8>>> {
        let left = self.len - self.at;
        if left < 4 {
            return Ok(None);
        }
        let mut n = [0; 4];
        self.from.read_exact(&mut n)?;
        let n = u32::from_be_bytes(n);
        if u64::from(n) > left - 4 {
            return Ok(None);
        }
        let mut out = vec![0; n as usize];
        self.from.read_exact(&mut out)?;
        Ok(Some(out))
    }
}

fn open_file(path: &Path) -> io::Result<Option<File>> {
    match File::open(path) {
        Ok(f) => Ok(Some(f)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn create(path: &Path) -> io::Result<File> {
    let f = OpenOptions::new().write(true).create(true).truncate(true).open(path)?;
    private(path, 0o600);
    Ok(f)
}

pub fn private(path: &Path, mode: u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    let _ = (path, mode);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn a_crash_loses_nothing_that_was_synced() {
        let dir = tempdir("crash");
        let rest = [7; 32];
        let line = TestLine::new();
        let (mut s, mut m) = Store::open(&dir, rest, None).unwrap();
        for i in 0..5 {
            let e = Entry::Register(line.register(i), T);
            let bytes = enc(&e);
            assert!(m.apply(e).1);
            s.append(&bytes);
        }
        s.sync();
        drop(s);
        let (s, back) = Store::open(&dir, rest, None).unwrap();
        assert!(back == m);
        assert_eq!(back.counts(), (1, 5));
        drop(s);

        // A record cut short by the crash is dropped, and what came before it stands.
        let (mut s, mut m) = Store::open(&dir, rest, None).unwrap();
        for i in 5..7 {
            let e = Entry::Register(line.register(i), T);
            s.append(&enc(&e));
            let _ = m.apply(e);
        }
        s.sync();
        let log = log_path(&dir, s.gen);
        drop(s);
        let bytes = std::fs::read(&log).unwrap();
        std::fs::write(&log, &bytes[..bytes.len() - 9]).unwrap();
        let (s, back) = Store::open(&dir, rest, None).unwrap();
        assert_eq!(back.counts(), (1, 6));
        assert!(!log.exists(), "and the old journal is gone");
        drop(s);

        // Nothing on disk is in the clear, or opens with another key.
        for f in std::fs::read_dir(&dir).unwrap() {
            let bytes = std::fs::read(f.unwrap().path()).unwrap();
            assert!(!bytes.windows(32).any(|w| w == line.scope.addr));
        }
        let (_, fresh) = Store::open(&dir, [8; 32], None).unwrap();
        assert_eq!(fresh.counts(), (0, 0));
        assert!(std::fs::read_dir(&dir).unwrap().any(|f| f.unwrap().file_name().to_string_lossy().starts_with("snap.unreadable")));
    }

    #[test]
    fn a_journal_cannot_be_cut_and_pasted() {
        let dir = tempdir("splice");
        let line = TestLine::new();
        let (mut s, _) = Store::open(&dir, [7; 32], None).unwrap();
        for i in 0..3 {
            s.append(&enc(&Entry::Register(line.register(i), T)));
        }
        s.sync();
        let log = log_path(&dir, s.gen);
        drop(s);
        let bytes = std::fs::read(&log).unwrap();
        let first = 4 + Records::open(&log).unwrap().unwrap().next().unwrap().unwrap().len();
        std::fs::write(&log, &bytes[first..]).unwrap();
        assert_eq!(Store::open(&dir, [7; 32], None).unwrap().1.counts(), (0, 0));
    }
}

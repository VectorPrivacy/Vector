//! Models on disk: one folder per direction, each file checked against its pinned hash as it
//! arrives, and a `ready` mark written only once every file is in place.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};

use crate::catalog::{DIRECTIONS, Direction, File};

/// fastText's `lid.176.ftz`, CC BY-SA 3.0.
pub const LID: File = File {
    kind: crate::catalog::FileKind::Model,
    name: "lid.176.ftz",
    size: 938_013,
    sha256: "8f3472cfe8738a7b6099e8e999c3cbfae0dcd15696aac7d7738a8039db603e83",
    path: "",
};
pub const LID_URL: &str = "https://dl.fbaipublicfiles.com/fasttext/supervised-models/lid.176.ftz";

const READY: &str = "ready";

/// Where the folder lives: the filesystem natively, a client's own store where it has none.
pub trait Disk: Send + Sync + 'static {
    fn len(&self, path: &Path) -> Option<u64>;
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>>;
    fn write(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()>;
    fn remove_file(&self, path: &Path);
    /// Removes `dir` and everything under it; absent is fine.
    fn remove_dir(&self, dir: &Path) -> std::io::Result<()>;
    /// Names directly inside `dir`.
    fn list(&self, dir: &Path) -> Vec<String>;
    /// A file written as it arrives, in place only once committed.
    fn part(&self, path: &Path) -> std::io::Result<Box<dyn Part>>;
    /// Whether a model can be mapped from its path rather than read into memory.
    fn maps(&self) -> bool {
        false
    }
}

pub trait Part: Send {
    fn write(&mut self, chunk: &[u8]) -> std::io::Result<()>;
    fn commit(self: Box<Self>) -> std::io::Result<()>;
}

/// `std::fs`.
pub struct StdDisk;

struct StdPart {
    tmp: PathBuf,
    path: PathBuf,
    file: Option<std::io::BufWriter<std::fs::File>>,
}

impl Part for StdPart {
    fn write(&mut self, chunk: &[u8]) -> std::io::Result<()> {
        self.file.as_mut().map_or(Ok(()), |f| f.write_all(chunk))
    }

    fn commit(mut self: Box<Self>) -> std::io::Result<()> {
        if let Some(mut f) = self.file.take() {
            f.flush()?;
        }
        std::fs::rename(&self.tmp, &self.path)
    }
}

impl Drop for StdPart {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.tmp);
    }
}

impl Disk for StdDisk {
    fn len(&self, path: &Path) -> Option<u64> {
        std::fs::metadata(path).ok().map(|m| m.len())
    }

    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        std::fs::write(path, bytes)
    }

    fn remove_file(&self, path: &Path) {
        // Windows refuses to delete a file a model still maps, but not to rename it: the next
        // start clears it away as stale.
        if std::fs::remove_file(path).is_err() && path.exists() {
            let mut gone = path.as_os_str().to_owned();
            gone.push(".removed");
            let _ = std::fs::rename(path, gone);
        }
    }

    fn remove_dir(&self, dir: &Path) -> std::io::Result<()> {
        match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    fn list(&self, dir: &Path) -> Vec<String> {
        let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
        rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()
    }

    fn part(&self, path: &Path) -> std::io::Result<Box<dyn Part>> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = path.with_extension("part");
        let file = std::io::BufWriter::with_capacity(256 << 10, std::fs::File::create(&tmp)?);
        Ok(Box::new(StdPart { tmp, path: path.to_path_buf(), file: Some(file) }))
    }

    fn maps(&self) -> bool {
        true
    }
}

#[derive(Clone)]
pub struct Store {
    root: PathBuf,
    disk: Arc<dyn Disk>,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Store {
        Store::with_disk(root, Arc::new(StdDisk))
    }

    pub fn with_disk(root: impl Into<PathBuf>, disk: Arc<dyn Disk>) -> Store {
        Store { root: root.into(), disk }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn disk(&self) -> &dyn Disk {
        &*self.disk
    }

    pub fn dir(&self, d: &Direction) -> PathBuf {
        self.root.join("firefox").join(d.id())
    }

    pub fn path(&self, d: &Direction, f: &File) -> PathBuf {
        self.dir(d).join(f.name)
    }

    pub fn lid_path(&self) -> PathBuf {
        self.root.join(LID.name)
    }

    fn whole(&self, path: &Path, f: &File) -> bool {
        self.disk.len(path) == Some(f.size)
    }

    fn mark(&self, dir: &Path) -> Option<String> {
        self.disk.read(&dir.join(READY)).ok().map(|v| String::from_utf8_lossy(&v).trim().to_string())
    }

    pub fn has_lid(&self) -> bool {
        self.whole(&self.lid_path(), &LID)
    }

    /// Whether every file of `d` is here, at the version the catalogue pins.
    pub fn installed(&self, d: &Direction) -> bool {
        self.mark(&self.dir(d)).is_some_and(|v| v == d.version) && d.files.iter().all(|f| self.whole(&self.path(d, f), f))
    }

    /// Every direction installed here.
    pub fn installed_all(&self) -> Vec<&'static Direction> {
        DIRECTIONS.iter().filter(|d| self.disk.len(&self.dir(d).join(READY)).is_some() && self.installed(d)).collect()
    }

    /// The files of `d` still to fetch.
    pub fn missing(&self, d: &'static Direction) -> Vec<&'static File> {
        d.files.iter().filter(|f| !self.whole(&self.path(d, f), f)).collect()
    }

    /// Where to write one file of `d` as it arrives.
    pub fn sink(&self, d: &Direction, f: &'static File) -> std::io::Result<Sink> {
        Sink::create(&*self.disk, &self.path(d, f), f)
    }

    /// Where Hy's model lives: one file, its own folder.
    #[cfg(feature = "hy")]
    pub fn hy_path(&self) -> PathBuf {
        self.root.join("hy").join(crate::hy::FILE.name)
    }

    #[cfg(feature = "hy")]
    pub fn has_hy(&self) -> bool {
        self.whole(&self.hy_path(), &crate::hy::FILE)
    }

    #[cfg(feature = "hy")]
    pub fn hy_sink(&self) -> std::io::Result<Sink> {
        Sink::create(&*self.disk, &self.hy_path(), &crate::hy::FILE)
    }

    /// Where the Highest Quality model lives, beside [`Self::hy_path`].
    #[cfg(feature = "hy")]
    pub fn hy_best_path(&self) -> PathBuf {
        self.root.join("hy").join(crate::hy::BEST.name)
    }

    #[cfg(feature = "hy")]
    pub fn has_hy_best(&self) -> bool {
        self.whole(&self.hy_best_path(), &crate::hy::BEST)
    }

    #[cfg(feature = "hy")]
    pub fn hy_best_sink(&self) -> std::io::Result<Sink> {
        Sink::create(&*self.disk, &self.hy_best_path(), &crate::hy::BEST)
    }

    #[cfg(feature = "hy")]
    pub fn remove_hy_best(&self) {
        self.disk.remove_file(&self.hy_best_path());
    }

    /// Removes High Quality's model; the Highest Quality one beside it stays.
    #[cfg(feature = "hy")]
    pub fn remove_hy(&self) {
        self.disk.remove_file(&crate::hy::tiles_path(&self.hy_path()));
        self.disk.remove_file(&self.hy_path());
    }

    /// Hy files other than those pinned, left by an older build. Another Vector may be writing
    /// beside a pinned one: [`Self::sweep_hy`] is for those.
    #[cfg(feature = "hy")]
    pub fn stale_hy(&self) -> Vec<PathBuf> {
        let dir = self.root.join("hy");
        let tiles = crate::hy::kept_beside(&self.hy_path());
        let tiles = tiles.as_deref().and_then(|t| t.file_name()?.to_str());
        self.disk
            .list(&dir)
            .into_iter()
            .filter(|n| n != crate::hy::FILE.name && n != crate::hy::BEST.name && Some(n.as_str()) != tiles)
            .filter(|n| ![self.hy_path(), self.hy_best_path()].iter().any(|model| crate::hy::claimed(model, n)))
            .map(|n| dir.join(n))
            // Another Vector may be downloading it.
            .filter(|path| path.extension().is_none_or(|e| e != "part") || crate::hy::quiet(path))
            .collect()
    }

    /// Removes what a Vector that was killed left half written beside the Hy models.
    #[cfg(feature = "hy")]
    pub fn sweep_hy(&self) {
        crate::hy::sweep(&self.hy_path());
        crate::hy::sweep(&self.hy_best_path());
    }

    pub fn lid_sink(&self) -> std::io::Result<Sink> {
        Sink::create(&*self.disk, &self.lid_path(), &LID)
    }

    /// Marks `d` complete once all its files are in.
    pub fn seal(&self, d: &Direction) -> std::io::Result<()> {
        let mark = self.dir(d).join(READY);
        self.disk.remove_file(&mark);
        if d.files.iter().any(|f| !self.whole(&self.path(d, f), f)) {
            return Err(std::io::Error::other("incomplete"));
        }
        self.disk.write(&mark, d.version.as_bytes())
    }

    pub fn remove(&self, d: &Direction) -> std::io::Result<()> {
        self.disk.remove_dir(&self.dir(d))
    }

    /// Folders of directions the catalogue no longer pins, or at an old version.
    pub fn stale(&self) -> Vec<PathBuf> {
        let root = self.root.join("firefox");
        self.disk
            .list(&root)
            .into_iter()
            .map(|name| root.join(name))
            .filter(|dir| {
                let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                !DIRECTIONS.iter().any(|d| d.id() == name && self.mark(dir).is_none_or(|v| v == d.version))
            })
            .collect()
    }
}

/// One file being written: hashed as it goes, and moved into place only if it matches.
pub struct Sink {
    part: Option<Box<dyn Part>>,
    hash: Sha256,
    written: u64,
    want: &'static File,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SinkError {
    TooLong,
    Mismatch,
    Io(String),
}

impl std::fmt::Display for SinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SinkError::TooLong | SinkError::Mismatch => f.write_str("the file isn't the one expected"),
            SinkError::Io(e) => f.write_str(e),
        }
    }
}

impl Sink {
    fn create(disk: &dyn Disk, path: &Path, want: &'static File) -> std::io::Result<Sink> {
        Ok(Sink { part: Some(disk.part(path)?), hash: Sha256::new(), written: 0, want })
    }

    pub fn written(&self) -> u64 {
        self.written
    }

    pub fn write(&mut self, chunk: &[u8]) -> Result<(), SinkError> {
        self.written += chunk.len() as u64;
        if self.written > self.want.size {
            return Err(SinkError::TooLong);
        }
        self.hash.update(chunk);
        match self.part.as_mut() {
            Some(p) => p.write(chunk).map_err(|e| SinkError::Io(e.to_string())),
            None => Ok(()),
        }
    }

    pub fn finish(mut self) -> Result<(), SinkError> {
        let sum = std::mem::take(&mut self.hash).finalize();
        let hex: String = sum.iter().map(|b| format!("{b:02x}")).collect();
        if self.written != self.want.size || hex != self.want.sha256 {
            return Err(SinkError::Mismatch);
        }
        match self.part.take() {
            Some(p) => p.commit().map_err(|e| SinkError::Io(e.to_string())),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static FILE: File = File {
        kind: crate::catalog::FileKind::Model,
        name: "x.bin",
        size: 5,
        // sha256("hello")
        sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
        path: "",
    };

    fn tmp() -> PathBuf {
        let p = std::env::temp_dir().join(format!("vt-store-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    #[test]
    fn a_file_lands_only_when_its_hash_matches() {
        let root = tmp();
        let path = root.join("x.bin");
        let mut s = Sink::create(&StdDisk, &path, &FILE).unwrap();
        s.write(b"hel").unwrap();
        s.write(b"lo").unwrap();
        s.finish().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"hello");

        let other = root.join("y.bin");
        let mut s = Sink::create(&StdDisk, &other, &FILE).unwrap();
        s.write(b"jello").unwrap();
        assert_eq!(s.finish(), Err(SinkError::Mismatch));
        assert!(!other.exists() && !other.with_extension("part").exists());

        let mut s = Sink::create(&StdDisk, &other, &FILE).unwrap();
        assert_eq!(s.write(b"hello!"), Err(SinkError::TooLong));
        drop(s);
        assert!(!other.with_extension("part").exists(), "an abandoned download leaves nothing");
        let _ = std::fs::remove_dir_all(root);
    }
}

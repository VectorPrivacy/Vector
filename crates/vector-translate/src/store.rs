//! Models on disk: one folder per direction, each file checked against its pinned hash as it
//! arrives, and a `ready` mark written only once every file is in place.

use std::io::Write as _;
use std::path::{Path, PathBuf};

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

#[derive(Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Store {
        Store { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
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

    pub fn has_lid(&self) -> bool {
        std::fs::metadata(self.lid_path()).is_ok_and(|m| m.len() == LID.size)
    }

    /// Whether every file of `d` is here, at the version the catalogue pins.
    pub fn installed(&self, d: &Direction) -> bool {
        std::fs::read_to_string(self.dir(d).join(READY)).is_ok_and(|v| v.trim() == d.version)
            && d.files.iter().all(|f| std::fs::metadata(self.path(d, f)).is_ok_and(|m| m.len() == f.size))
    }

    /// Every direction installed here.
    pub fn installed_all(&self) -> Vec<&'static Direction> {
        DIRECTIONS.iter().filter(|d| self.dir(d).join(READY).exists() && self.installed(d)).collect()
    }

    /// The files of `d` still to fetch.
    pub fn missing(&self, d: &'static Direction) -> Vec<&'static File> {
        d.files.iter().filter(|f| !std::fs::metadata(self.path(d, f)).is_ok_and(|m| m.len() == f.size)).collect()
    }

    /// Where to write one file of `d` as it arrives.
    pub fn sink(&self, d: &Direction, f: &'static File) -> std::io::Result<Sink> {
        Sink::create(self.path(d, f), f)
    }

    /// Where Hy's model lives: one file, its own folder.
    #[cfg(feature = "hy")]
    pub fn hy_path(&self) -> PathBuf {
        self.root.join("hy").join(crate::hy::FILE.name)
    }

    #[cfg(feature = "hy")]
    pub fn has_hy(&self) -> bool {
        std::fs::metadata(self.hy_path()).is_ok_and(|m| m.len() == crate::hy::FILE.size)
    }

    #[cfg(feature = "hy")]
    pub fn hy_sink(&self) -> std::io::Result<Sink> {
        Sink::create(self.hy_path(), &crate::hy::FILE)
    }

    /// Removes Hy's folder, and any model a newer build no longer pins.
    #[cfg(feature = "hy")]
    pub fn remove_hy(&self) -> std::io::Result<()> {
        match std::fs::remove_dir_all(self.root.join("hy")) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Hy files other than the one pinned, left by an older build.
    #[cfg(feature = "hy")]
    pub fn stale_hy(&self) -> Vec<PathBuf> {
        let Ok(rd) = std::fs::read_dir(self.root.join("hy")) else { return vec![] };
        rd.flatten().filter(|e| e.file_name() != crate::hy::FILE.name).map(|e| e.path()).collect()
    }

    pub fn lid_sink(&self) -> std::io::Result<Sink> {
        Sink::create(self.lid_path(), &LID)
    }

    /// Marks `d` complete once all its files are in.
    pub fn seal(&self, d: &Direction) -> std::io::Result<()> {
        let _ = std::fs::remove_file(self.dir(d).join(READY));
        if d.files.iter().any(|f| !std::fs::metadata(self.path(d, f)).is_ok_and(|m| m.len() == f.size)) {
            return Err(std::io::Error::other("incomplete"));
        }
        std::fs::write(self.dir(d).join(READY), d.version)
    }

    pub fn remove(&self, d: &Direction) -> std::io::Result<()> {
        match std::fs::remove_dir_all(self.dir(d)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Folders of directions the catalogue no longer pins, or at an old version.
    pub fn stale(&self) -> Vec<PathBuf> {
        let Ok(rd) = std::fs::read_dir(self.root.join("firefox")) else { return vec![] };
        rd.flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                !DIRECTIONS.iter().any(|d| d.id() == name && std::fs::read_to_string(e.path().join(READY)).map_or(true, |v| v.trim() == d.version))
            })
            .map(|e| e.path())
            .collect()
    }
}

/// One file being written: hashed as it goes, and moved into place only if it matches.
pub struct Sink {
    tmp: PathBuf,
    path: PathBuf,
    file: std::io::BufWriter<std::fs::File>,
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
    fn create(path: PathBuf, want: &'static File) -> std::io::Result<Sink> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = path.with_extension("part");
        let file = std::io::BufWriter::with_capacity(256 << 10, std::fs::File::create(&tmp)?);
        Ok(Sink { tmp, path, file, hash: Sha256::new(), written: 0, want })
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
        self.file.write_all(chunk).map_err(|e| SinkError::Io(e.to_string()))
    }

    pub fn finish(mut self) -> Result<(), SinkError> {
        self.file.flush().map_err(|e| SinkError::Io(e.to_string()))?;
        let sum = std::mem::take(&mut self.hash).finalize();
        let hex: String = sum.iter().map(|b| format!("{b:02x}")).collect();
        if self.written != self.want.size || hex != self.want.sha256 {
            return Err(SinkError::Mismatch);
        }
        std::fs::rename(&self.tmp, &self.path).map_err(|e| SinkError::Io(e.to_string()))
    }
}

impl Drop for Sink {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.tmp);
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
        let mut s = Sink::create(path.clone(), &FILE).unwrap();
        s.write(b"hel").unwrap();
        s.write(b"lo").unwrap();
        s.finish().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"hello");

        let other = root.join("y.bin");
        let mut s = Sink::create(other.clone(), &FILE).unwrap();
        s.write(b"jello").unwrap();
        assert_eq!(s.finish(), Err(SinkError::Mismatch));
        assert!(!other.exists() && !other.with_extension("part").exists());

        let mut s = Sink::create(other.clone(), &FILE).unwrap();
        assert_eq!(s.write(b"hello!"), Err(SinkError::TooLong));
        drop(s);
        assert!(!other.with_extension("part").exists(), "an abandoned download leaves nothing");
        let _ = std::fs::remove_dir_all(root);
    }
}

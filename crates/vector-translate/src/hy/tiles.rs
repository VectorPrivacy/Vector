//! Hy's four-bit weights as the processor reads them, from a file's pages. The system can drop
//! those and read them again, where a copy in memory stays until the model goes.
//!
//! Our own order takes as much room as ggml's and turns back into it byte for byte, so the model
//! file itself is rewritten in it. ggml's layouts for a processor do neither, and are kept in a
//! file beside the model.

use std::fs::File;
use std::io::{self, Write as _};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use memmap2::Mmap;
use vector_ai::gguf::Gguf;
use vector_ai::q4::{self, Order};

/// Free space on the volume holding a path, as the client can tell. Without it a rewrite goes
/// ahead, and gives up where the disk fills.
pub static DISK_ROOM: OnceLock<fn(&Path) -> Option<u64>> = OnceLock::new();
/// Left free on the disk while a model is rewritten.
const SPARE: u64 = 512 << 20;

/// A matrix in our order, or to be: where it lies in the model file.
pub struct Want<'a> {
    pub name: &'a str,
    pub at: Range<usize>,
    pub cols: usize,
    pub rows: usize,
}

/// The order this processor's kernel reads, where it has one of ours.
pub fn own() -> Option<Order> {
    q4::supported().then(q4::order)
}

/// Whether a model file may be rewritten here. Not on Windows until its file lock is proven there.
const REWRITES: bool = !cfg!(windows) || cfg!(test);

/// A model file opens with this, `None` being as published. An older build takes the others for
/// damage rather than read the weights wrongly.
fn magic(order: Option<Order>) -> &'static [u8; 4] {
    match order {
        None => b"GGUF",
        Some(Order::Fours) => b"VQ4F",
        Some(Order::Columns) => b"VQ4C",
    }
}

/// Reads a model file, and the order its matrices are in.
pub fn read(map: &[u8]) -> Result<(Gguf<'_>, Option<Order>), &'static str> {
    let order = [Some(Order::Fours), Some(Order::Columns)].into_iter().find(|&o| map.starts_with(magic(o))).flatten();
    Ok((Gguf::read_as(map, magic(order))?, order))
}

/// The matrices our order is for, as they come in a file `len` bytes long.
pub fn matrices<'a>(gg: &Gguf<'a>, len: usize) -> Vec<Want<'a>> {
    let q4_0 = whisper_rs_sys::ggml_type_GGML_TYPE_Q4_0 as u32;
    let mut wants: Vec<Want> = gg
        .tensors
        .iter()
        .filter(|t| t.kind == q4_0 && t.n_dims == 2 && (t.name == "token_embd.weight" || t.name.starts_with("blk.")) && t.name.ends_with(".weight"))
        .filter_map(|t| {
            let (cols, rows) = (usize::try_from(t.dims[0]).ok()?, usize::try_from(t.dims[1]).ok()?);
            // Whole tiles only, which are the same size either way.
            let size = q4::Matrix::packed_len(cols, rows).filter(|_| rows.is_multiple_of(16))?;
            let at = gg.data_offset.checked_add(usize::try_from(t.offset).ok()?)?;
            Some(Want { name: t.name, at: at..at.checked_add(size).filter(|&end| end <= len)?, cols, rows })
        })
        .collect();
    wants.sort_by_key(|w| w.at.start);
    let mut end = 0;
    wants.retain(|w| w.at.start >= end && { end = w.at.end; true });
    wants
}

/// The model at `path` with its matrices in the order `to`. `keep` lets the file itself be
/// rewritten in it, so that the next load reads it as it lies.
pub fn open(path: &Path, to: Option<Order>, keep: bool) -> Result<Mmap, String> {
    let now = map(path).map_err(|e| e.to_string())?;
    let (gg, order) = read(&now)?;
    if order == to || matrices(&gg, now.len()).is_empty() {
        return Ok(now);
    }
    drop(gg);
    drop(now);
    if keep && REWRITES {
        // The model as it was still loads, only into memory.
        let _ = settle(path, to);
    }
    let map = map(path).map_err(|e| e.to_string())?;
    if read(&map)?.1 == to {
        return Ok(map);
    }
    let mut turned = memmap2::MmapMut::map_anon(map.len()).map_err(|e| e.to_string())?;
    let mut at = 0;
    turn(&map, to, &mut |chunk| {
        turned[at..at + chunk.len()].copy_from_slice(chunk);
        at += chunk.len();
        Ok(())
    })
    .and_then(|()| turned.make_read_only())
    .map_err(|e| e.to_string())
}

fn map(path: &Path) -> io::Result<Mmap> {
    // SAFETY: the file is only ever replaced by renaming a finished one over it, never written.
    unsafe { Mmap::map(&File::open(path)?) }
}

/// Rewrites the model file with its matrices in the order `to`, unless they are. The new file
/// is checked against the old before it takes its place, so there is a whole model there
/// whenever this stops.
fn settle(path: &Path, to: Option<Order>) -> io::Result<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let claim = Claim::on(path)?;
    let old = map(path)?;
    if read(&old).map_err(io::Error::other)?.1 == to {
        return Ok(());
    }
    has_room(path, old.len())?;
    claim.replace(path, move |part| {
        let from = read(&old).map_err(io::Error::other)?.1;
        let mut file = Steady::create(part)?;
        turn(&old, to, &mut |chunk| file.write(chunk))?;
        file.finish()?;
        let new = map(part)?;
        let mut at = 0;
        turn(&new, from, &mut |chunk| {
            let same = old.get(at..at + chunk.len()) == Some(chunk);
            at += chunk.len();
            same.then_some(()).ok_or_else(|| io::ErrorKind::InvalidData.into())
        })?;
        // Windows won't rename over a file while it is mapped, which `old` ends with here.
        if at == old.len() { Ok(()) } else { Err(io::ErrorKind::InvalidData.into()) }
    })
}

fn has_room(path: &Path, len: usize) -> io::Result<()> {
    let short = DISK_ROOM.get().and_then(|room| room(path)).is_some_and(|room| room < len as u64 + SPARE);
    if short { Err(io::ErrorKind::StorageFull.into()) } else { Ok(()) }
}

/// Hands `out` the model in `map` with its matrices in the order `to`, one at a time so only
/// that one is ever held in memory.
fn turn(map: &[u8], to: Option<Order>, out: &mut dyn FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
    let (gg, from) = read(map).map_err(io::Error::other)?;
    out(magic(to))?;
    let mut at = magic(to).len();
    let (mut plain, mut tiled) = (Vec::new(), Vec::new());
    for m in matrices(&gg, map.len()) {
        out(&map[at..m.at.start])?;
        at = m.at.end;
        let mut data = &map[m.at];
        if from != to && let Some(order) = from {
            plain.resize(data.len(), 0);
            q4::Matrix::unpack_into(order, data, m.cols, m.rows, &mut plain).ok_or(io::ErrorKind::InvalidData)?;
            data = &plain;
        }
        if from != to && let Some(order) = to {
            tiled.resize(data.len(), 0);
            q4::Matrix::pack_into(order, data, m.cols, m.rows, &mut tiled).ok_or(io::ErrorKind::InvalidData)?;
            data = &tiled;
        }
        out(data)?;
    }
    out(&map[at..])
}

const HEADER: usize = 64;
/// The file of ggml's own layouts, which a load checks against ggml before trusting.
const GGML: &[u8; 8] = b"vggml001";
/// ggml's kernels expect each weight this aligned.
const ALIGN: usize = 64;

/// Where ggml's layouts of a model are kept.
pub fn path(model: &Path) -> PathBuf {
    model.with_extension("tiles")
}

/// [`path`] where this processor has a use for the file; one there otherwise is an older build's.
pub fn beside(model: &Path) -> Option<PathBuf> {
    own().is_none().then(|| path(model))
}

/// Where each of `lens` bytes of ggml's lies in its file, and the file's length past the header.
fn places(lens: &[usize]) -> (Vec<Range<usize>>, usize) {
    let mut at = 0;
    let places = lens.iter().map(|&len| {
        let place = HEADER + at..HEADER + at + len;
        at += len.next_multiple_of(ALIGN);
        place
    });
    (places.collect(), at)
}

/// ggml's layouts of weights `lens` bytes long, where they were kept, and where each one lies.
pub fn packed(model: &Path, lens: &[usize]) -> Option<(Mmap, Vec<Range<usize>>)> {
    let (places, total) = places(lens);
    Some((held(&path(model), &header(model, total)?, total)?, places))
}

/// Keeps ggml's layouts of weights `lens` bytes long, for [`packed`] to read back. `weight` hands
/// over the one it is asked for, and none is asked for before the last is written.
pub fn keep_packed(model: &Path, lens: &[usize], mut weight: impl FnMut(usize, &mut dyn FnMut(&[u8]) -> io::Result<()>) -> io::Result<()>) -> io::Result<()> {
    let claim = Claim::on(model)?;
    let total = places(lens).1;
    has_room(model, total)?;
    let header = header(model, total).ok_or(io::ErrorKind::NotFound)?;
    claim.replace(&path(model), |part| {
        let mut file = Steady::create(part)?;
        file.write(&header)?;
        for (i, len) in lens.iter().enumerate() {
            weight(i, &mut |bytes| file.write(bytes))?;
            file.write(&[0; ALIGN][..len.next_multiple_of(ALIGN) - len])?;
        }
        file.finish()
    })
}

/// The right to write beside a model, which one process has at a time and loses when it ends,
/// however that is. Any part file there is then one that nobody will finish.
struct Claim {
    model: PathBuf,
    _lock: File,
}

impl Claim {
    fn on(model: &Path) -> io::Result<Claim> {
        // Never removed: another process could hold a lock on the file that was.
        let lock = File::options().create(true).truncate(false).write(true).open(lock_path(model))?;
        try_lock(&lock)?;
        for part in parts(model).iter().filter(|part| REWRITES || quiet(part)) {
            let _ = std::fs::remove_file(part);
        }
        Ok(Claim { model: model.to_path_buf(), _lock: lock })
    }

    /// Writes a file of the model's in a part file, and moves it over `path` once whole.
    fn replace(&self, path: &Path, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
        let part = self.model.with_extension(format!("{PART}{}", std::process::id()));
        let written = write(&part).and_then(|()| std::fs::rename(&part, path));
        if written.is_err() {
            let _ = std::fs::remove_file(&part);
        }
        written
    }
}

/// A file that reaches the disk as it is written. A process killed with a gigabyte still to flush
/// takes a phone's storage tens of seconds to end, and keeps its [`Claim`] until then.
struct Steady {
    file: File,
    waiting: usize,
}

impl Steady {
    const FLUSH: usize = 32 << 20;

    fn create(path: &Path) -> io::Result<Steady> {
        Ok(Steady { file: File::create(path)?, waiting: 0 })
    }

    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        for bytes in bytes.chunks(Self::FLUSH) {
            self.file.write_all(bytes)?;
            self.waiting += bytes.len();
            if self.waiting >= Self::FLUSH {
                self.file.sync_data()?;
                self.waiting = 0;
            }
        }
        Ok(())
    }

    /// A file torn by a power cut would have the right length and wrong weights.
    fn finish(self) -> io::Result<()> {
        self.file.sync_all()
    }
}

/// Followed by the process that writes it. A download's is plain `.part`.
const PART: &str = "part-";

fn lock_path(model: &Path) -> PathBuf {
    model.with_extension("lock")
}

/// Whether `name` is a model's lock or part file, which only a [`Claim`] may remove.
pub fn claimed(model: &Path, name: &str) -> bool {
    let is = |path: PathBuf| path.file_name().and_then(|n| n.to_str()).is_some_and(|n| if n.ends_with('-') { name.starts_with(n) } else { name == n });
    is(lock_path(model)) || is(model.with_extension(PART))
}

/// Whether a file was last written so long ago that nothing can still be writing it.
pub fn quiet(path: &Path) -> bool {
    let written = std::fs::metadata(path).and_then(|m| m.modified());
    written.is_ok_and(|at| at.elapsed().is_ok_and(|ago| ago.as_secs() > 24 * 3600))
}

fn parts(model: &Path) -> Vec<PathBuf> {
    let Some(files) = model.parent().and_then(|dir| std::fs::read_dir(dir).ok()) else { return Vec::new() };
    let lock = lock_path(model);
    files.flatten().map(|f| f.path()).filter(|p| *p != lock && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| claimed(model, n))).collect()
}

/// Removes what a process that was killed left half written beside `model`.
pub fn sweep(model: &Path) {
    if !parts(model).is_empty() {
        let _ = Claim::on(model);
    }
}

/// Locks `file` until it closes, or fails at once where it is locked. Android's std can't.
#[cfg(unix)]
fn try_lock(file: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd as _;
    // SAFETY: the descriptor is open for as long as `file` is borrowed.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(unix))]
fn try_lock(file: &File) -> io::Result<()> {
    file.try_lock().map_err(Into::into)
}

/// What ties a file to the model it was made from, which is only ever replaced whole.
fn header(model: &Path, total: usize) -> Option<[u8; HEADER]> {
    let meta = std::fs::metadata(model).ok()?;
    let modified = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    let mut h = [0; HEADER];
    h[..8].copy_from_slice(GGML);
    h[8..16].copy_from_slice(&meta.len().to_le_bytes());
    h[16..32].copy_from_slice(&modified.as_nanos().to_le_bytes());
    h[32..40].copy_from_slice(&(total as u64).to_le_bytes());
    Some(h)
}

fn held(path: &Path, header: &[u8; HEADER], total: usize) -> Option<Mmap> {
    let map = map(path).ok()?;
    if map.len() != HEADER + total || map[..HEADER] != header[..] {
        return None;
    }
    #[cfg(unix)]
    let _ = map.advise(memmap2::Advice::WillNeed);
    Some(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model of two Q4_0 matrices and one of floats between them.
    fn sample() -> Vec<u8> {
        let mut f = b"GGUF".to_vec();
        f.extend(3u32.to_le_bytes());
        f.extend(3u64.to_le_bytes());
        f.extend(0u64.to_le_bytes());
        let sizes = [48 * 2 * 18, 64 * 4, 16 * 2 * 18];
        let mut at = 0;
        for (name, kind, rows, size) in [("blk.0.a.weight", 2u32, 48u64, sizes[0]), ("blk.0.b.weight", 0, 1, sizes[1]), ("blk.0.c.weight", 2, 16, sizes[2])] {
            f.extend((name.len() as u64).to_le_bytes());
            f.extend(name.as_bytes());
            f.extend(2u32.to_le_bytes());
            f.extend(64u64.to_le_bytes());
            f.extend(rows.to_le_bytes());
            f.extend(kind.to_le_bytes());
            f.extend((at as u64).to_le_bytes());
            at += size;
        }
        f.resize(f.len().next_multiple_of(32), 0);
        f.extend((0..at).map(|i| (i * 7 + i / 251) as u8));
        f
    }

    #[test]
    fn a_model_is_turned_in_place_and_back() {
        let dir = std::env::temp_dir().join(format!("vector-tiles-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("m.gguf");
        let published = sample();
        std::fs::write(&model, &published).unwrap();
        for order in [Order::Fours, Order::Columns] {
            // Without leave to rewrite it, only in memory.
            let turned = open(&model, Some(order), false).unwrap();
            assert_eq!(std::fs::read(&model).unwrap(), published);
            assert_eq!(turned.len(), published.len());
            let (gg, laid) = read(&turned).unwrap();
            assert_eq!((laid, matrices(&gg, turned.len()).len()), (Some(order), 2));
            assert_eq!(open(&model, Some(order), true).unwrap()[..], turned[..]);
            assert_eq!(std::fs::read(&model).unwrap(), turned[..]);
            assert_eq!(open(&model, None, false).unwrap()[..], published[..]);
            // Already so, it is left alone.
            let written = std::fs::metadata(&model).unwrap().modified().unwrap();
            open(&model, Some(order), true).unwrap();
            assert_eq!(std::fs::metadata(&model).unwrap().modified().unwrap(), written);
            assert_eq!(open(&model, None, true).unwrap()[..], published[..]);
            assert_eq!(std::fs::read(&model).unwrap(), published);
        }
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|f| f.path()).filter(|p| *p != lock_path(&model)).collect();
        assert_eq!(left, [model]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_part_file_goes_only_once_nobody_writes_it() {
        let dir = std::env::temp_dir().join(format!("vector-parts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (model, best) = (dir.join("Hy-1.8B.gguf"), dir.join("Hy-1.8B-b.gguf"));
        std::fs::write(&model, sample()).unwrap();
        let part = model.with_extension("part-1");
        let others = [model.with_extension("part"), best.with_extension("part-1")];
        for file in others.iter().chain([&part]) {
            std::fs::write(file, b"half").unwrap();
        }
        let writer = Claim::on(&best).unwrap();
        assert!(!others[1].exists());
        std::fs::write(&others[1], b"half").unwrap();
        sweep(&best);
        assert!(others[1].exists() && part.exists());

        let other = Claim::on(&model).unwrap();
        std::fs::write(&part, b"half").unwrap();
        sweep(&model);
        // Another Vector is rewriting it: this one loads the model into memory.
        let turned = open(&model, Some(Order::Fours), true).unwrap();
        assert_eq!(read(&turned).unwrap().1, Some(Order::Fours));
        assert!(part.exists() && std::fs::read(&model).unwrap() == sample());
        drop(other);
        open(&model, Some(Order::Fours), true).unwrap();
        assert!(!part.exists() && std::fs::read(&model).unwrap() == turned[..]);
        std::fs::write(&part, b"half").unwrap();
        sweep(&model);
        assert!(!part.exists() && others.iter().all(|o| o.exists()));
        assert!(!quiet(&others[0]));
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(25 * 3600);
        File::options().write(true).open(&others[0]).unwrap().set_modified(old).unwrap();
        assert!(quiet(&others[0]));
        drop((writer, turned));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `HY_MODEL=<a copy of the 1.8B, in any order>`; leaves it as published.
    #[test]
    #[ignore = "needs a model"]
    fn the_real_model_turns_back_into_the_file_published() {
        use sha2::Digest as _;
        let path = PathBuf::from(std::env::var("HY_MODEL").unwrap());
        for order in [Some(Order::Columns), Some(Order::Fours), None] {
            settle(&path, order).unwrap();
        }
        let sha: String = sha2::Sha256::digest(std::fs::read(&path).unwrap()).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(sha, crate::hy::FILE.sha256);
    }

    #[test]
    fn ggml_layouts_are_kept_and_read_back() {
        let dir = std::env::temp_dir().join(format!("vector-packed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("m.gguf");
        std::fs::write(&model, [1; 10]).unwrap();
        let weights: [&[u8]; 3] = [&[2; 100], &[3; 64], &[4; 1]];
        assert!(packed(&model, &[100, 64, 1]).is_none());
        keep_packed(&model, &[100, 64, 1], |i, out| out(weights[i])).unwrap();
        let (file, places) = packed(&model, &[100, 64, 1]).unwrap();
        for (weight, place) in weights.iter().zip(places) {
            assert_eq!(&file[place.clone()], *weight);
            assert_eq!(place.start % ALIGN, 0);
        }
        // Other sizes are another processor's or another model's.
        assert!(packed(&model, &[100, 128, 1]).is_none());
        drop(file);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

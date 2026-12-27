//! Hy's four-bit weights as the processor reads them, ours or ggml's, rearranged once into a
//! file beside the model and read from its pages. The system can drop those and read them again,
//! where a copy in memory stays until the model goes.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write as _};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use vector_ai::q4;

/// A matrix to tile: where ggml's layout of it lies in the model file.
pub struct Want {
    pub name: String,
    pub at: Range<usize>,
    pub cols: usize,
    pub rows: usize,
}

const HEADER: usize = 64;
/// Changes with the tile layout, so an older file is written again.
const FOURS: &[u8; 8] = b"vtiles01";
/// Tiles ordered for Arm without the dot-product instructions.
const COLUMNS: &[u8; 8] = b"vtilec01";
/// The file of ggml's own layouts instead, which a load checks against ggml before trusting.
const GGML: &[u8; 8] = b"vggml001";
/// ggml's kernels expect each weight this aligned.
const ALIGN: usize = 64;

fn magic() -> &'static [u8; 8] {
    match q4::order() {
        q4::Order::Fours => FOURS,
        q4::Order::Columns => COLUMNS,
    }
}

/// Where a model's tiles are kept.
pub fn path(model: &Path) -> PathBuf {
    model.with_extension("tiles")
}

/// Every matrix in `wants`, from the file beside `model`, written first where `keep` allows it.
/// Without a file they are tiled into memory; `None` where a size is wrong.
pub fn matrices(model: &Path, map: &[u8], wants: &[Want], keep: bool) -> Option<HashMap<String, q4::Matrix>> {
    // A graphics card reads the model itself, and leaves the processor's file alone.
    if wants.is_empty() {
        return Some(HashMap::new());
    }
    held(model, map, wants, keep).or_else(|| wants.iter().map(|w| Some((w.name.clone(), q4::Matrix::pack(map.get(w.at.clone())?, w.cols, w.rows)?))).collect())
}

fn held(model: &Path, map: &[u8], wants: &[Want], keep: bool) -> Option<HashMap<String, q4::Matrix>> {
    let lens = wants.iter().map(|w| q4::Matrix::packed_len(w.cols, w.rows)).collect::<Option<Vec<_>>>()?;
    let total: usize = lens.iter().sum();
    let header = header(model, magic(), total)?;
    let path = path(model);
    let tiles = open(&path, &header, total).or_else(|| {
        if !keep {
            return None;
        }
        replace(&path, |part| write(part, &header, map, wants, &lens)).ok()?;
        open(&path, &header, total)
    })?;
    let store: q4::Store = Arc::new(tiles);
    let mut at = HEADER;
    let mut out = HashMap::new();
    for (want, len) in wants.iter().zip(lens) {
        out.insert(want.name.clone(), q4::Matrix::held(store.clone(), at..at + len, want.cols, want.rows)?);
        at += len;
    }
    Some(out)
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
pub fn packed(model: &Path, lens: &[usize]) -> Option<(memmap2::Mmap, Vec<Range<usize>>)> {
    let (places, total) = places(lens);
    Some((open(&path(model), &header(model, GGML, total)?, total)?, places))
}

/// Keeps ggml's layouts of the weights, for [`packed`] to read back.
pub fn keep_packed(model: &Path, weights: &[&[u8]]) -> io::Result<()> {
    let lens: Vec<usize> = weights.iter().map(|w| w.len()).collect();
    let header = header(model, GGML, places(&lens).1).ok_or(io::ErrorKind::NotFound)?;
    replace(&path(model), |part| {
        let mut file = File::create(part)?;
        file.write_all(&header)?;
        for weight in weights {
            file.write_all(weight)?;
            file.write_all(&[0; ALIGN][..weight.len().next_multiple_of(ALIGN) - weight.len()])?;
        }
        file.sync_all()
    })
}

/// Writes a file under a name of its own, so two loads at once never write into one, and moves
/// it over `path` once whole.
fn replace(path: &Path, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    static PARTS: AtomicUsize = AtomicUsize::new(0);
    let part = path.with_extension(format!("part{}-{}", std::process::id(), PARTS.fetch_add(1, Ordering::Relaxed)));
    let written = write(&part).and_then(|()| std::fs::rename(&part, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}

/// What ties a file to the model it was made from, which is only ever replaced whole.
fn header(model: &Path, magic: &[u8; 8], total: usize) -> Option<[u8; HEADER]> {
    let meta = std::fs::metadata(model).ok()?;
    let modified = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    let mut h = [0; HEADER];
    h[..8].copy_from_slice(magic);
    h[8..16].copy_from_slice(&meta.len().to_le_bytes());
    h[16..32].copy_from_slice(&modified.as_nanos().to_le_bytes());
    h[32..40].copy_from_slice(&(total as u64).to_le_bytes());
    Some(h)
}

fn open(path: &Path, header: &[u8; HEADER], total: usize) -> Option<memmap2::Mmap> {
    let file = File::open(path).ok()?;
    // SAFETY: the file is only ever replaced by renaming a finished one over it, never written.
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    if map.len() != HEADER + total || map[..HEADER] != header[..] {
        return None;
    }
    #[cfg(unix)]
    let _ = map.advise(memmap2::Advice::WillNeed);
    Some(map)
}

/// Writes one matrix at a time, so only that one is ever held in memory.
fn write(path: &Path, header: &[u8; HEADER], map: &[u8], wants: &[Want], lens: &[usize]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(header)?;
    let mut tiled = Vec::new();
    for (want, &len) in wants.iter().zip(lens) {
        tiled.clear();
        tiled.resize(len, 0);
        let q4 = map.get(want.at.clone()).ok_or(io::ErrorKind::InvalidData)?;
        q4::Matrix::pack_into(q4, want.cols, want.rows, &mut tiled).ok_or(io::ErrorKind::InvalidData)?;
        file.write_all(&tiled)?;
    }
    // A file torn by a power cut would have the right length and wrong weights.
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_are_written_once_and_read_back() {
        let dir = std::env::temp_dir().join(format!("vector-tiles-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("m.gguf");
        // Two matrices of Q4_0 blocks, the second with a short last tile.
        let map: Vec<u8> = (0..(48 + 18) * 2 * 18).map(|i| (i * 7 + i / 251) as u8).collect();
        std::fs::write(&model, &map).unwrap();
        let split = 48 * 2 * 18;
        let wants = [Want { name: "a".into(), at: 0..split, cols: 64, rows: 48 }, Want { name: "b".into(), at: split..map.len(), cols: 64, rows: 18 }];
        let kept = |keep| matrices(&model, &map, &wants, keep).unwrap();
        let rows = |m: &HashMap<String, q4::Matrix>| {
            ["a", "b"].iter().flat_map(|n| (0..m[*n].rows()).map(|r| {
                let mut row = vec![0.; 64];
                m[*n].row(r, &mut row);
                // Noise for scales gives NaNs, which only their bits compare.
                row.into_iter().map(f32::to_bits).collect::<Vec<_>>()
            })).collect::<Vec<_>>()
        };
        let own = rows(&kept(false));
        assert!(!path(&model).exists());
        assert_eq!(rows(&kept(true)), own);
        let written = std::fs::metadata(path(&model)).unwrap().modified().unwrap();
        assert_eq!(rows(&kept(true)), own);
        assert_eq!(std::fs::metadata(path(&model)).unwrap().modified().unwrap(), written);
        assert!(matrices(&model, &map, &[], true).unwrap().is_empty());
        assert_eq!(std::fs::metadata(path(&model)).unwrap().len(), (HEADER + (48 + 32) * 2 * 18) as u64);
        // A cut file is written again.
        let file = std::fs::OpenOptions::new().write(true).open(path(&model)).unwrap();
        file.set_len(100).unwrap();
        drop(file);
        assert_eq!(rows(&kept(true)), own);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn ggml_layouts_are_kept_and_read_back() {
        let dir = std::env::temp_dir().join(format!("vector-packed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("m.gguf");
        std::fs::write(&model, [1; 10]).unwrap();
        let weights: [&[u8]; 3] = [&[2; 100], &[3; 64], &[4; 1]];
        assert!(packed(&model, &[100, 64, 1]).is_none());
        keep_packed(&model, &weights).unwrap();
        let (file, places) = packed(&model, &[100, 64, 1]).unwrap();
        for (weight, place) in weights.iter().zip(places) {
            assert_eq!(&file[place.clone()], *weight);
            assert_eq!(place.start % ALIGN, 0);
        }
        // Other sizes, or our own tiles' header, are another processor's or another model's.
        assert!(packed(&model, &[100, 128, 1]).is_none());
        assert!(open(&path(&model), &header(&model, magic(), 256).unwrap(), 256).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

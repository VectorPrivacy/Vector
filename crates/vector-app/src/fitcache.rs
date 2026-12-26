//! Still pictures kept sealed at the size they are drawn ([`gpui::FitCache`]): an avatar, icon or
//! picture decoded once from a large source is read from a small bake afterwards, so a page that
//! holds its first frame for its pictures waits on a read rather than a whole decode.
//! Bakes are the signed-in account's (logout and account deletion take its folder), go with
//! Clear Cache, and are held to [`CAP`], least recently read first.
//! `VECTOR_FIT_BAKES=0` decodes every time, as before.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::bakes;

/// Sources this small decode in about the time a bake reads.
const WORTH_BYTES: usize = 96 * 1024;
const WORTH_DECODE: Duration = Duration::from_millis(4);

/// The most bakes may take on disk: about 2,000 avatars at 64 px. Past it, the least recently
/// read go until they take [`TRIM_TO`].
const CAP: u64 = 32 << 20;
const TRIM_TO: u64 = 24 << 20;

/// What the bakes in a folder take, once counted: kept as they are written, so the folder is
/// walked only when the cap is reached (or another account's folder is written).
static HELD: std::sync::Mutex<Option<(PathBuf, u64)>> = std::sync::Mutex::new(None);

struct Bakes;

pub fn install() {
    if std::env::var_os("VECTOR_FIT_BAKES").is_some_and(|v| v == "0") {
        return;
    }
    // Fixtures have no app folder, so no cache key to seal with: a bench names one.
    if let Some(d) = std::env::var_os("VECTOR_FIT_BAKES_DIR")
        && vector_core::db::get_app_data_dir().is_err()
    {
        let _ = std::fs::create_dir_all(&d);
        vector_core::db::set_app_data_dir(PathBuf::from(d));
    }
    gpui::set_fit_cache(Box::new(Bakes));
}

fn dir() -> Option<PathBuf> {
    if cfg!(test) || std::env::var_os("VECTOR_FIT_BAKES_DIR").is_some() {
        return vector_core::db::get_app_data_dir().ok().map(|d| d.join(".bakes").join("fitted"));
    }
    let npub = vector_core::db::get_current_account().ok()?;
    vector_core::db::account_dir(&npub).ok().map(|d| d.join(".bakes").join("fitted"))
}

/// Clear Cache: the signed-in account's bakes go with the pictures they were made from.
pub fn purge() {
    if let Some(dir) = dir() {
        let _ = std::fs::remove_dir_all(dir);
    }
    *HELD.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The bakes in `dir`, oldest read first, and what they take.
fn listed(dir: &Path) -> (Vec<(std::time::SystemTime, u64, PathBuf)>, u64) {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            meta.is_file().then(|| (meta.modified().unwrap_or(std::time::UNIX_EPOCH), meta.len(), e.path()))
        })
        .collect();
    files.sort_unstable_by_key(|f| f.0);
    let total = files.iter().map(|f| f.1).sum();
    (files, total)
}

/// After `added` bytes: past [`CAP`], the least recently read bakes go down to [`TRIM_TO`].
fn hold_to_cap(dir: &Path, added: u64) {
    trim(dir, added, CAP, TRIM_TO);
}

fn trim(dir: &Path, added: u64, cap: u64, trim_to: u64) {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let now = match &*held {
        Some((d, n)) if d == dir => n + added,
        _ => listed(dir).1,
    };
    if now <= cap {
        *held = Some((dir.to_path_buf(), now));
        return;
    }
    let (files, mut total) = listed(dir);
    for (_, len, path) in files {
        if total <= trim_to {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= len;
        }
    }
    *held = Some((dir.to_path_buf(), total));
}

/// The source file a bake is of, and whether it is of a still (an animation's first frame).
fn source(name: &str) -> Option<(&Path, bool)> {
    let (name, still) = match name.strip_suffix(gpui::STILL) {
        Some(name) => (name, true),
        None => (name, false),
    };
    let path = Path::new(name.strip_prefix(crate::pic::SEALED).unwrap_or(name));
    path.is_absolute().then_some((path, still))
}

/// Every bake of `path` starts with this.
fn stem(path: &Path) -> String {
    format!("{:016x}-", bakes::source_hash(path))
}

/// The source as it is now: a changed file names a different bake.
fn tag(path: &Path, fit: gpui::Fit, still: bool) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let at = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos() as u64;
    let stamp = (meta.len() ^ at.rotate_left(17)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
    Some(format!("{}{stamp:08x}-{}x{}{}{}-", stem(path), fit.w, fit.h, if fit.cut { 's' } else { 'f' }, if still { "1" } else { "" }))
}

/// Bakes of `path` other than `keep`'s: an older version of the source, or none at all.
fn drop_stale(dir: &Path, path: &Path, keep: Option<&str>) {
    let stem = stem(path);
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let Some(name) = e.file_name().to_str().map(str::to_string) else { continue };
        if name.starts_with(&stem) && !keep.is_some_and(|k| name.starts_with(k)) && !name.ends_with(".vtmp") {
            // A bake at another fit of the same version stays: only other versions go.
            let same_version = keep.is_some_and(|k| name.get(..stem.len() + 9) == k.get(..stem.len() + 9));
            if !same_version {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

impl gpui::FitCache for Bakes {
    fn get(&self, name: &str, fit: gpui::Fit) -> Option<image::RgbaImage> {
        let (dir, (path, still)) = (dir()?, source(name)?);
        let Some(tag) = tag(path, fit, still) else {
            // The source is gone: so is every bake of it.
            drop_stale(&dir, path, None);
            return None;
        };
        let (file, size) = bakes::newest(&dir, &tag)?;
        let image = bakes::load(&file, Some(size))?;
        // Read now: the last to go when the cap trims. A day's grain is plenty for the cap, and
        // spares an open its dozens of metadata writes.
        let stale = std::fs::metadata(&file).and_then(|m| m.modified()).is_ok_and(|at| at.elapsed().is_ok_and(|d| d > Duration::from_secs(86_400)));
        if stale {
            let _ = std::fs::File::options().append(true).open(&file).and_then(|f| f.set_modified(std::time::SystemTime::now()));
        }
        Some(image)
    }

    fn put(&self, name: &str, fit: gpui::Fit, source_bytes: usize, decode: Duration, image: &image::RgbaImage) {
        if source_bytes < WORTH_BYTES && decode < WORTH_DECODE {
            return;
        }
        let (Some(dir), Some((path, still))) = (dir(), source(name)) else { return };
        let Some(tag) = tag(path, fit, still) else { return };
        let (path, image) = (path.to_path_buf(), image.clone());
        // spawn-detached: seals and writes one small bake, no account state.
        let _ = crate::thread::Builder::new().name("fit-bake".into()).spawn(move || {
            let file = bakes::file(&dir, &tag, image.dimensions());
            bakes::store(&file, &image, &tag, 1);
            drop_stale(&dir, &path, Some(&tag));
            hold_to_cap(&dir, std::fs::metadata(&file).map_or(0, |m| m.len()));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::FitCache as _;

    #[test]
    fn a_bake_serves_its_source_until_the_source_changes_or_goes() {
        bakes::test_data_dir();
        let src = std::env::temp_dir().join(format!("fitcache-src-{}.png", std::process::id()));
        std::fs::write(&src, vec![7u8; 200_000]).unwrap();
        let name = src.to_string_lossy().into_owned();
        let img = image::RgbaImage::from_pixel(32, 24, image::Rgba([1, 2, 3, 255]));
        Bakes.put(&name, gpui::Fit::side(64, false), 200_000, Duration::from_millis(9), &img);
        let mut got = None;
        for _ in 0..100 {
            got = Bakes.get(&name, gpui::Fit::side(64, false));
            if got.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(got.as_ref().map(|i| i.dimensions()), Some((32, 24)));
        assert_eq!(got.unwrap().get_pixel(0, 0), &image::Rgba([1, 2, 3, 255]));
        // Another fit of the same source is a different bake.
        assert!(Bakes.get(&name, gpui::Fit::side(128, false)).is_none());
        // A changed source no longer reads the old bake.
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&src, vec![8u8; 200_001]).unwrap();
        assert!(Bakes.get(&name, gpui::Fit::side(64, false)).is_none());
        // A gone source takes its bakes with it.
        std::fs::remove_file(&src).unwrap();
        assert!(Bakes.get(&name, gpui::Fit::side(64, false)).is_none());
        let stem = stem(&src);
        let left = std::fs::read_dir(dir().unwrap()).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&stem)).count();
        assert_eq!(left, 0);
    }

    #[test]
    fn past_the_cap_the_least_recently_read_go_first() {
        let dir = std::env::temp_dir().join(format!("fitcache-cap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let base = std::time::SystemTime::now() - Duration::from_secs(100);
        for i in 0..10u64 {
            let f = dir.join(format!("b{i}"));
            std::fs::write(&f, vec![0u8; 1000]).unwrap();
            std::fs::File::options().append(true).open(&f).unwrap().set_modified(base + Duration::from_secs(i)).unwrap();
        }
        *HELD.lock().unwrap() = None;
        trim(&dir, 0, 10_000, 6_000);
        assert_eq!(listed(&dir).0.len(), 10, "at the cap nothing goes");
        trim(&dir, 1, 9_000, 6_000);
        let left: Vec<String> = listed(&dir).0.iter().map(|f| f.2.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(left, ["b4", "b5", "b6", "b7", "b8", "b9"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn small_quick_sources_are_not_baked() {
        bakes::test_data_dir();
        let src = std::env::temp_dir().join(format!("fitcache-small-{}.png", std::process::id()));
        std::fs::write(&src, vec![7u8; 1000]).unwrap();
        let name = src.to_string_lossy().into_owned();
        let img = image::RgbaImage::from_pixel(8, 8, image::Rgba([1, 2, 3, 255]));
        Bakes.put(&name, gpui::Fit::side(64, true), 1000, Duration::from_millis(1), &img);
        std::thread::sleep(Duration::from_millis(100));
        assert!(Bakes.get(&name, gpui::Fit::side(64, true)).is_none());
        let _ = std::fs::remove_file(&src);
    }
}

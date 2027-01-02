//! A pasted picture has no file of its own: it's held in memory under a path that is never
//! written, so the preview and the send read it without a plain copy touching disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct Pasted;
type Held = Mutex<HashMap<PathBuf, Arc<Vec<u8>>>>;

fn held() -> Arc<Held> {
    vector_core::db::current_session().scoped::<Pasted, _>()
}

/// `bytes` held under a fresh `pasted_image.<ext>` path.
pub fn hold(bytes: Vec<u8>, ext: &str) -> PathBuf {
    hold_named(bytes, &format!("pasted_image.{ext}"))
}

/// `bytes` held under a fresh path ending in `name`.
pub fn hold_named(bytes: Vec<u8>, name: &str) -> PathBuf {
    let path = slot().join(name);
    hold_at(path.clone(), bytes);
    path
}

struct Private;

fn private() -> Arc<Mutex<std::collections::HashSet<PathBuf>>> {
    vector_core::db::current_session().scoped::<Private, _>()
}

/// [`hold_named`] for a private paste: what's sent from it leaves no copy on disk.
pub fn hold_private(bytes: Vec<u8>, name: &str) -> PathBuf {
    let path = hold_named(bytes, name);
    private().lock().unwrap_or_else(|e| e.into_inner()).insert(path.clone());
    path
}

pub fn is_private(path: &Path) -> bool {
    private().lock().unwrap_or_else(|e| e.into_inner()).contains(path)
}

/// `bytes` held under `path`, which is never written.
pub fn hold_at(path: PathBuf, bytes: Vec<u8>) {
    held().lock().unwrap_or_else(|e| e.into_inner()).insert(path, Arc::new(bytes));
}

fn slot() -> PathBuf {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    #[cfg(target_family = "wasm")]
    return PathBuf::from("/picked").join(format!("pasted-{n}"));
    #[cfg(not(target_family = "wasm"))]
    super::archive::work_dir().join(format!("pasted-{n}"))
}

pub fn get(path: &Path) -> Option<Arc<Vec<u8>>> {
    held().lock().unwrap_or_else(|e| e.into_inner()).get(path).cloned()
}

/// [`get`], and on Vector Web the origin's own file there too: a send can't stat or open it.
pub async fn get_or_web_file(path: &Path) -> Result<Option<Arc<Vec<u8>>>, String> {
    if let Some(b) = get(path) {
        return Ok(Some(b));
    }
    #[cfg(target_family = "wasm")]
    return vector_core::files::read(path).await.map(|b| Some(Arc::new(b))).map_err(|e| crate::t::file_read_failed(e).to_string());
    #[cfg(not(target_family = "wasm"))]
    Ok(None)
}

pub fn forget(path: &Path) {
    held().lock().unwrap_or_else(|e| e.into_inner()).remove(path);
}

/// What a preview or send reads: the held bytes, else the file (sealed or plain).
pub fn read(path: &Path) -> std::io::Result<Arc<Vec<u8>>> {
    if let Some(b) = get(path) {
        return Ok(b);
    }
    vector_core::vcache::read(path).map(|mut b| Arc::new(std::mem::take(&mut *b))).map_err(std::io::Error::other)
}

pub fn len(path: &Path) -> Option<u64> {
    get(path).map(|b| b.len() as u64).or_else(|| std::fs::metadata(path).ok().map(|m| m.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_picture_is_read_from_memory_and_never_written() {
        let path = hold(vec![7; 12], "png");
        assert!(!path.exists() && !path.parent().unwrap().exists());
        assert_eq!(len(&path), Some(12));
        assert_eq!(*read(&path).unwrap(), vec![7; 12]);
        super::super::archive::forget(&path);
        assert!(get(&path).is_none() && read(&path).is_err());
    }
}

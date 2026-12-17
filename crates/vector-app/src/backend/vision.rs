//! Vector Vision: the on-device text reader's two model files. Public files pinned by hash,
//! fetched on the shared lane from Blossom by that hash first and from the project's Hugging Face
//! repository after, so a download names a file, never whose device asked.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use sha2::{Digest as _, Sha256};

struct File {
    name: &'static str,
    size: u64,
    sha256: &'static str,
}

const FILES: [File; 2] = [
    File { name: "vision-det-v2.tgnn", size: 2_307_316, sha256: "8ae14bcacb41abb6273d4738dc2dd22646870e5f6987bc3b9c875816c076bc84" },
    File { name: "vision-rec-v2.tgnn", size: 8_850_232, sha256: "6c4941a31e933f66c20cab7f19fa221a013375bb953641a67a32a45096a919cd" },
];

const HUGGING_FACE: &str = "https://huggingface.co/VectorPrivacy/Vector-Vision/resolve/main";

/// After a failed setup the next image waits this long before trying again.
const RETRY_AFTER: Duration = Duration::from_secs(30);

static DIR: OnceLock<PathBuf> = OnceLock::new();
/// 0 to 1000 across both files while a download runs.
static PROGRESS: AtomicU32 = AtomicU32::new(0);

enum Phase {
    Idle,
    Running,
    Failed(Instant),
}

static PHASE: Mutex<Phase> = Mutex::new(Phase::Idle);

pub fn init(data_dir: Option<PathBuf>) {
    if let Some(d) = data_dir {
        let _ = DIR.set(d.join("vision"));
    }
}

fn path(f: &File) -> Option<PathBuf> {
    Some(DIR.get()?.join(f.name))
}

pub fn ready() -> bool {
    FILES.iter().all(|f| path(f).is_some_and(|p| std::fs::metadata(p).is_ok_and(|m| m.len() == f.size)))
}

/// Whether a download is running, with how far along it is, 0 to 1000.
pub fn downloading() -> Option<u32> {
    matches!(*PHASE.lock().unwrap_or_else(|e| e.into_inner()), Phase::Running).then(|| PROGRESS.load(Ordering::Relaxed))
}

/// Whether setup failed and is waiting to be tried again.
pub fn failed() -> bool {
    matches!(*PHASE.lock().unwrap_or_else(|e| e.into_inner()), Phase::Failed(_))
}

/// Starts fetching the models unless they are here, already coming, or just failed.
pub fn ensure() {
    if DIR.get().is_none() || ready() {
        return;
    }
    {
        let mut phase = PHASE.lock().unwrap_or_else(|e| e.into_inner());
        match *phase {
            Phase::Running => return,
            Phase::Failed(at) if at.elapsed() < RETRY_AFTER => return,
            _ => *phase = Phase::Running,
        }
    }
    PROGRESS.store(0, Ordering::Relaxed);
    // On core's runtime: this is called from the UI thread, which has none.
    drop(crate::backend::run(async {
        let result = download().await;
        if let Err(e) = &result {
            vector_core::log_warn!("[Vision] setup failed: {e}");
        }
        *PHASE.lock().unwrap_or_else(|e| e.into_inner()) = match result {
            Ok(()) => Phase::Idle,
            Err(_) => Phase::Failed(Instant::now()),
        };
    }));
}

async fn download() -> Result<(), String> {
    let total: u64 = FILES.iter().map(|f| f.size).sum();
    let mut done = 0;
    for f in FILES.iter().filter(|f| !path(f).is_some_and(|p| std::fs::metadata(p).is_ok_and(|m| m.len() == f.size))) {
        fetch(f, done, total).await?;
        done += f.size;
    }
    PROGRESS.store(1000, Ordering::Relaxed);
    Ok(())
}

/// One file, from the first source that has it whole and matching its hash.
async fn fetch(f: &File, done: u64, total: u64) -> Result<(), String> {
    let dest = path(f).ok_or_else(|| std::io::ErrorKind::NotFound.to_string())?;
    std::fs::create_dir_all(dest.parent().unwrap_or(&dest)).map_err(|e| e.to_string())?;
    let mut sources: Vec<String> = vector_core::blossom_servers::DEFAULT_BLOSSOM_SERVERS
        .iter()
        .map(|s| format!("{}/{}", s.trim_end_matches('/'), f.sha256))
        .chain(std::iter::once(format!("{HUGGING_FACE}/{}", f.name)))
        .collect();
    // A dev build can fetch from a local folder server instead.
    if cfg!(feature = "devctl")
        && let Ok(base) = std::env::var("VECTOR_VISION_BASE")
    {
        sources = vec![format!("{}/{}", base.trim_end_matches('/'), f.name)];
    }
    let part = dest.with_extension("part");
    let mut last = String::new();
    for url in sources {
        match fetch_one(&url, f, &part, done, total).await {
            Ok(()) => {
                std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
                return Ok(());
            }
            Err(e) => {
                vector_core::log_warn!("[Vision] {url}: {e}");
                last = e;
            }
        }
    }
    let _ = std::fs::remove_file(&part);
    Err(last)
}

async fn fetch_one(url: &str, f: &File, part: &std::path::Path, done: u64, total: u64) -> Result<(), String> {
    use std::io::Write as _;
    let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?;
    let resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(resp.status().to_string());
    }
    let mut out = std::fs::File::create(part).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut written = 0u64;
    let mut body = resp.bytes_stream();
    while let Some(chunk) = futures::StreamExt::next(&mut body).await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        written += chunk.len() as u64;
        if written > f.size {
            return Err(std::io::ErrorKind::InvalidData.to_string());
        }
        hash.update(&chunk);
        out.write_all(&chunk).map_err(|e| e.to_string())?;
        PROGRESS.store(((done + written) * 1000 / total).min(999) as u32, Ordering::Relaxed);
    }
    out.flush().map_err(|e| e.to_string())?;
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if written != f.size || got != f.sha256 {
        return Err(std::io::ErrorKind::InvalidData.to_string());
    }
    Ok(())
}

/// The engine over the models on disk, read in place from memory maps; None until they are here.
pub fn load() -> Option<ocr::Engine> {
    let model = |f: &File| -> Option<ocr::Model> {
        let file = std::fs::File::open(path(f)?).ok()?;
        // SAFETY: the file is only ever replaced by renaming a verified download over it, never
        // written in place.
        let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
        match ocr::Model::new(map) {
            Ok(m) => Some(m),
            Err(e) => {
                vector_core::log_warn!("[Vision] {}: {e}", f.name);
                None
            }
        }
    };
    Some(ocr::Engine::new(model(&FILES[0])?, model(&FILES[1])?))
}

/// Deletes the models; the next image sets them up again.
#[allow(dead_code)]
pub fn remove() {
    for f in &FILES {
        if let Some(p) = path(f) {
            let _ = std::fs::remove_file(p);
        }
    }
}

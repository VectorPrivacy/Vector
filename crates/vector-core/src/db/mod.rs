//! Database layer — SQLite with per-account databases.
//!
//! Architecture:
//! - Read pool: multiple connections for parallel reads (WAL mode)
//! - Write pool: single Mutex-protected connection (serialized writes)
//! - RAII guards: auto-return connections to pools on drop
//!
//! All connection functions use static `DATA_DIR` — no Tauri AppHandle required.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, LazyLock, RwLock};
use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

pub mod settings;
pub mod at_rest;
pub mod miniapps;
pub mod schema;
pub mod profiles;
pub mod id_cache;
pub mod events;
pub mod threads;
pub mod attachments;
pub mod media_store;
pub mod chats;
pub mod wrappers;
pub mod parked;
pub mod nip17_keys;
pub mod wrap_outbox;
pub mod community;
pub mod v1_purge;
pub mod bots;
pub mod notify;
pub(crate) mod pack;
pub mod compact;
pub mod upgrade;
pub mod saved;
#[cfg(target_arch = "wasm32")]
pub mod webfs;
pub mod xdc_state;
#[cfg(target_arch = "wasm32")]
use webfs::{clear_active_account_file_in, list_account_npubs_in, read_active_account_file_in, write_active_account_file_in};

pub use settings::{
    get_sql_setting, set_sql_setting, advance_u64_setting, get_pkey, set_pkey, get_seed, set_seed, remove_setting,
    get_signer_type, set_signer_type,
    get_bunker_url, set_bunker_url,
    get_bunker_remote_pubkey, set_bunker_remote_pubkey,
    commit_bunker_account_setup,
    get_nip55_user_pubkey, set_nip55_user_pubkey,
    get_nip55_signer_package, set_nip55_signer_package,
    commit_nip55_account_setup, commit_external_signer_setup,
};

// ============================================================================
// App Data Directory
// ============================================================================

static APP_DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_app_data_dir(path: PathBuf) {
    let _ = APP_DATA_DIR.set(path);
}

/// The data dir every test must use — ONE per process, alive for its whole life.
///
/// `APP_DATA_DIR` is set-once, so in a test binary only the first
/// `set_app_data_dir` ever takes effect: every later helper silently kept using
/// the FIRST test's `TempDir`, which was deleted the moment that test returned,
/// leaving the rest to build account dirs under a path that no longer existed.
/// Which test drew the short straw depended on thread scheduling, so the failures
/// wandered. Tests already isolate by account subdirectory, so sharing the root is
/// safe; what they cannot share is a lifetime owned by one of them.
#[cfg(test)]
pub(crate) fn shared_test_data_dir() -> &'static std::path::Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    // Never dropped: process-lifetime by construction, so no test can pull it out
    // from under another. Named by process, so the next run can clear what it left.
    DIR.get_or_init(|| {
        sweep_dead_test_dirs();
        tempfile::Builder::new().prefix(&format!("vector-test-{}-", std::process::id())).tempdir().expect("test data dir")
    })
    .path()
}

/// Earlier runs' roots: every test process leaves one, and the OS is slow to reclaim them.
#[cfg(test)]
fn sweep_dead_test_dirs() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(pid) = name.strip_prefix("vector-test-").and_then(|r| r.split('-').next()).and_then(|p| p.parse::<i32>().ok()) else { continue };
        // SAFETY: signal 0 delivers nothing; it only asks whether the process exists.
        #[cfg(unix)]
        let gone = unsafe { libc::kill(pid, 0) } == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH);
        #[cfg(not(unix))]
        let gone = { let _ = pid; false };
        if gone {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

pub fn get_app_data_dir() -> Result<&'static PathBuf, String> {
    APP_DATA_DIR.get().ok_or_else(|| "App data directory not initialized".to_string())
}

/// Host app version, stamped into each account on open so a later downgrade can
/// name what wrote the schema. Optional: the downgrade guard keys off the
/// migration high-water mark, never this.
static APP_VERSION: OnceLock<String> = OnceLock::new();

pub fn set_app_version(version: impl Into<String>) {
    let _ = APP_VERSION.set(version.into());
}

/// Host-installed override for the download directory. Tauri sets this
/// at boot via `set_download_dir()` so platform conventions (XDG on
/// Linux, Known Folders on Windows) are honored. Headless callers
/// (vector-agent CLI, tests) fall through to the env-var path.
static DOWNLOAD_DIR_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

/// Install the host-resolved download directory. Must be called at
/// startup before any `get_download_dir()` consumer runs; callers that
/// run earlier hit the fallback.
pub fn set_download_dir(path: PathBuf) {
    let _ = DOWNLOAD_DIR_OVERRIDE.set(path);
}

/// Where the user's own copies go: Saves, and media kept unencrypted. Android's public
/// `Download/Vector`, which outlives the app; elsewhere the download directory.
static PUBLIC_DIR_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

pub fn set_public_dir(path: PathBuf) {
    let _ = PUBLIC_DIR_OVERRIDE.set(path);
}

pub fn get_public_dir() -> PathBuf {
    PUBLIC_DIR_OVERRIDE.get().cloned().unwrap_or_else(get_download_dir)
}

/// Every folder Vector writes plain files into: the download directory, then the public one.
pub fn download_roots() -> Vec<PathBuf> {
    let (download, public) = (get_download_dir(), get_public_dir());
    if public == download { vec![download] } else { vec![download, public] }
}

/// Platform-appropriate download directory for file attachments.
///
/// Prefers the host-installed override (honors `xdg-user-dirs`,
/// `FOLDERID_Downloads`, `NSDownloadsDirectory`, `NSDocumentDirectory`).
/// Falls back to `$HOME/Downloads/vector` on desktop, then
/// `<app_data>/vector_downloads` on mobile / pre-init.
pub fn get_download_dir() -> PathBuf {
    if let Some(installed) = DOWNLOAD_DIR_OVERRIDE.get() {
        return installed.clone();
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Downloads/vector");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            return PathBuf::from(profile).join("Downloads").join("vector");
        }
    }
    // Mobile / fallback: use data dir
    if let Ok(data_dir) = get_app_data_dir() {
        return data_dir.join("vector_downloads");
    }
    PathBuf::from("/tmp/vector_downloads")
}

// ============================================================================
// Current Account
// ============================================================================

static CURRENT_ACCOUNT: LazyLock<Arc<RwLock<Option<String>>>> = LazyLock::new(|| Arc::new(RwLock::new(None)));
// PENDING_ACCOUNT lives exclusively in src-tauri's account_manager —
// any "pending account" check must go through that crate, not here.

/// Filename for the persistent active-account marker. Plain text, just the npub.
const ACTIVE_ACCOUNT_FILE: &str = "active_account";

/// npub bech32 form: `npub1` + 58 chars from the bech32 alphabet (no `1`, `b`, `i`, `o`).
fn is_valid_npub(s: &str) -> bool {
    if s.len() != 63 || !s.starts_with("npub1") {
        return false;
    }
    s.bytes().skip(5).all(|c| matches!(c,
        b'q' | b'p' | b'z' | b'r' | b'y' | b'9' | b'x' | b'8' |
        b'g' | b'f' | b'2' | b't' | b'v' | b'd' | b'w' | b'0' |
        b's' | b'3' | b'j' | b'n' | b'5' | b'4' | b'k' | b'h' |
        b'c' | b'e' | b'6' | b'm' | b'u' | b'a' | b'7' | b'l'
    ))
}

pub fn get_current_account() -> Result<String, String> {
    CURRENT_ACCOUNT.read().unwrap()
        .as_ref().cloned()
        .ok_or_else(|| "No active account".to_string())
}

/// Set the currently-active npub for THIS process AND persist it to the
/// `<app_data>/active_account` marker so the next boot picks the same account.
///
/// Every call site asserts user intent ("this account is now active"); the
/// marker write is idempotent and gracefully no-ops when `APP_DATA_DIR` is
/// not yet configured (e.g. during in-process unit tests).
pub fn set_current_account(npub: String) -> Result<(), String> {
    *CURRENT_ACCOUNT.write().unwrap() = Some(npub.clone());
    let _ = write_active_account_file(&npub);
    Ok(())
}

/// Clear the in-memory active account WITHOUT touching the on-disk marker.
/// Used by `reset_session()` so the next-boot marker stays intact while
/// in-process state is torn down for an inline account swap.
pub fn clear_current_account_in_memory() {
    *CURRENT_ACCOUNT.write().unwrap() = None;
}

/// Read the active-account marker file. Returns the stored npub if it exists,
/// is well-formed, AND the corresponding account directory still exists.
/// Any failure path returns Ok(None) so boot falls back to single-account or picker.
pub fn read_active_account_file() -> Result<Option<String>, String> {
    let app_data = match get_app_data_dir() {
        Ok(p) => p,
        Err(_) => return Ok(None),
    };
    read_active_account_file_in(app_data)
}

/// Atomic write of the active-account marker (temp + rename).
pub fn write_active_account_file(npub: &str) -> Result<(), String> {
    let app_data = get_app_data_dir()?.clone();
    write_active_account_file_in(&app_data, npub)
}

/// Remove the active-account marker. Used after deleting the active account.
pub fn clear_active_account_file() -> Result<(), String> {
    let app_data = get_app_data_dir()?;
    clear_active_account_file_in(app_data)
}

/// Scan the app data directory for valid npub directories. Strict bech32 regex
/// rejects typos and stray subdirectories. Does NOT validate that each account
/// has a usable database — callers do that separately.
pub fn list_account_npubs() -> Result<Vec<String>, String> {
    let app_data = get_app_data_dir()?;
    Ok(list_account_npubs_in(app_data))
}

// ----- path-parameterized internals (kept private so tests can inject a temp dir) -----

/// Bound on bytes read from the active-account marker. A valid marker
/// is 63 bytes (canonical npub) plus optional trailing newline. The
/// marker lives in a user-writable dir, so accidental / malicious
/// multi-gigabyte writes are a realistic OOM vector if read unbounded.
#[cfg(not(target_arch = "wasm32"))]
const MARKER_MAX_BYTES: u64 = 256;

#[cfg(not(target_arch = "wasm32"))]
fn read_active_account_file_in(app_data: &std::path::Path) -> Result<Option<String>, String> {
    use std::io::Read;

    let path = app_data.join(ACTIVE_ACCOUNT_FILE);
    if !path.exists() {
        return Ok(None);
    }
    // Pre-check size, then belt-and-suspenders cap via `take()` to
    // cover the TOCTOU window between metadata and open. Metadata
    // failures fail-safe to "missing".
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > MARKER_MAX_BYTES {
            return Ok(None);
        }
    } else {
        return Ok(None);
    }
    let mut buf = String::new();
    let file = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(_) => return Ok(None),
    };
    if file.take(MARKER_MAX_BYTES).read_to_string(&mut buf).is_err() {
        return Ok(None);
    }
    let npub = buf.trim().to_string();
    if !is_valid_npub(&npub) {
        return Ok(None);
    }
    // `symlink_metadata` instead of `is_dir()` (which follows links): a
    // crafted symlink at `<app_data>/<valid-npub-name>` pointing at
    // `~/Documents` etc. would otherwise pass, and downstream
    // `remove_dir_all` in delete_account / logout would traverse it.
    // Bech32 validation alone is insufficient — the attacker controls
    // the filename, not the npub semantic.
    match std::fs::symlink_metadata(app_data.join(&npub)) {
        Ok(meta) if meta.file_type().is_dir() && !meta.file_type().is_symlink() => {}
        _ => return Ok(None),
    }
    Ok(Some(npub))
}

#[cfg(not(target_arch = "wasm32"))]
fn write_active_account_file_in(app_data: &std::path::Path, npub: &str) -> Result<(), String> {
    if !is_valid_npub(npub) {
        return Err(format!("Invalid npub format: {}", npub));
    }
    if !app_data.exists() {
        std::fs::create_dir_all(app_data)
            .map_err(|e| format!("Failed to create app data dir: {}", e))?;
    }
    // Refuse to point the marker at a directory that doesn't exist as a
    // real subfolder. Closes the race where a concurrent `delete_account`
    // for `npub` runs between the caller's existence check and this write.
    // `symlink_metadata` (matching the read path) so a crafted
    // `<app_data>/<valid-npub-name>` symlink can't satisfy the check.
    match std::fs::symlink_metadata(app_data.join(npub)) {
        Ok(meta) if meta.file_type().is_dir() && !meta.file_type().is_symlink() => {}
        _ => return Err(format!("Account directory missing or invalid: {}", npub)),
    }
    let tmp = app_data.join(format!("{}.tmp", ACTIVE_ACCOUNT_FILE));
    let final_path = app_data.join(ACTIVE_ACCOUNT_FILE);

    // Trailing newline so `cat` doesn't mangle the shell prompt and so editors
    // that auto-strip trailing newlines don't dirty-mark the file on save.
    let mut payload = String::with_capacity(npub.len() + 1);
    payload.push_str(npub);
    payload.push('\n');

    if let Err(e) = std::fs::write(&tmp, payload.as_bytes()) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to write active account temp file: {}", e));
    }

    // Retry the rename a few times. On Windows, transient antivirus or backup
    // scans can hold a brief sharing-violation lock on the destination file.
    let mut last_err = None;
    for attempt in 0..3 {
        match std::fs::rename(&tmp, &final_path) {
            Ok(_) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt < 2 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        }
    }

    // Don't leave the temp file behind if every attempt failed.
    let _ = std::fs::remove_file(&tmp);
    Err(format!(
        "Failed to rename active account file: {}",
        last_err.map(|e| e.to_string()).unwrap_or_default()
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn clear_active_account_file_in(app_data: &std::path::Path) -> Result<(), String> {
    let path = app_data.join(ACTIVE_ACCOUNT_FILE);
    if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|e| format!("Failed to remove active account file: {}", e))?;
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn list_account_npubs_in(app_data: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(app_data) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if is_valid_npub(&name) {
                    out.push(name);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod active_account_tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    /// Real npub from the project's own test fixtures (matches bech32 regex).
    const VALID_A: &str = "npub16ye7evyevwnl0fc9hujsxf9zym72e063awn0pvde0huvpyec5nyq4dg4wn";
    const VALID_B: &str = "npub12w73tzcqgpr2pcy4el5x60d2emeud4cyeeayynzqgg2fefzgytaqm4ktz3";

    fn touch_account_dir(base: &std::path::Path, npub: &str) {
        fs::create_dir_all(base.join(npub)).unwrap();
    }

    #[test]
    fn npub_validator_accepts_canonical_form() {
        assert!(is_valid_npub(VALID_A));
        assert!(is_valid_npub(VALID_B));
    }

    #[test]
    fn npub_validator_rejects_wrong_length() {
        assert!(!is_valid_npub("npub1abc"));
        assert!(!is_valid_npub(&format!("{}x", VALID_A)));
        assert!(!is_valid_npub(""));
    }

    #[test]
    fn npub_validator_rejects_missing_prefix() {
        let body = &VALID_A[5..];
        assert!(!is_valid_npub(&format!("nsec1{}", body)));
        assert!(!is_valid_npub(&format!("xxxx1{}", body)));
    }

    #[test]
    fn npub_validator_rejects_non_bech32_chars() {
        // Replace one char in the body with each disallowed bech32 letter.
        for bad in ['1', 'b', 'i', 'o', 'B', 'I', 'O', '!', '*', ' '] {
            let mut s = String::from(VALID_A);
            s.replace_range(10..11, &bad.to_string());
            assert!(!is_valid_npub(&s), "should reject character {:?}", bad);
        }
    }

    #[test]
    fn write_then_read_round_trips() {
        let tmp = TempDir::new().unwrap();
        touch_account_dir(tmp.path(), VALID_A);

        write_active_account_file_in(tmp.path(), VALID_A).unwrap();
        assert_eq!(
            read_active_account_file_in(tmp.path()).unwrap(),
            Some(VALID_A.to_string())
        );
    }

    #[test]
    fn write_rejects_invalid_npub() {
        let tmp = TempDir::new().unwrap();
        let err = write_active_account_file_in(tmp.path(), "npub1nope").unwrap_err();
        assert!(err.contains("Invalid"));
        // No file should have been created (neither final nor temp).
        assert!(!tmp.path().join(ACTIVE_ACCOUNT_FILE).exists());
        assert!(!tmp.path().join(format!("{}.tmp", ACTIVE_ACCOUNT_FILE)).exists());
    }

    #[test]
    fn write_rejects_missing_account_dir() {
        // A concurrent `delete_account` between the caller's existence check
        // and write_active_account_file would otherwise leave a stale marker
        // pointing at a now-deleted account.
        let tmp = TempDir::new().unwrap();
        let err = write_active_account_file_in(tmp.path(), VALID_A).unwrap_err();
        assert!(err.contains("missing or invalid"),
            "expected account-dir-missing error, got: {}", err);
        // Marker must not have been written.
        assert!(!tmp.path().join(ACTIVE_ACCOUNT_FILE).exists());
        assert!(!tmp.path().join(format!("{}.tmp", ACTIVE_ACCOUNT_FILE)).exists());
    }

    #[test]
    fn write_rejects_symlinked_account_dir() {
        // A crafted `<app_data>/<valid-npub-name>` symlink to ~/Documents
        // would otherwise pass `is_dir()` and let the marker point at an
        // attacker-controlled location, which downstream delete/logout paths
        // would then traverse.
        let tmp = TempDir::new().unwrap();
        let target = TempDir::new().unwrap();
        let link = tmp.path().join(VALID_A);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target.path(), &link).unwrap();
            let err = write_active_account_file_in(tmp.path(), VALID_A).unwrap_err();
            assert!(err.contains("missing or invalid"),
                "expected symlink rejection, got: {}", err);
        }
        // On Windows symlink creation may require elevated privileges; skip
        // the assertion there rather than gate the whole test on platform.
        #[cfg(not(unix))]
        let _ = (target, link);
    }

    #[test]
    fn read_returns_none_when_marker_missing() {
        let tmp = TempDir::new().unwrap();
        assert_eq!(read_active_account_file_in(tmp.path()).unwrap(), None);
    }

    #[test]
    fn read_returns_none_when_marker_is_garbage() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(ACTIVE_ACCOUNT_FILE), b"not-an-npub\n").unwrap();
        assert_eq!(read_active_account_file_in(tmp.path()).unwrap(), None);
    }

    #[test]
    fn read_returns_none_when_account_dir_missing() {
        // Marker exists, npub is well-formed, but the account directory was
        // deleted out from under us. Boot must fall through to picker, never crash.
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(ACTIVE_ACCOUNT_FILE), VALID_A).unwrap();
        assert_eq!(read_active_account_file_in(tmp.path()).unwrap(), None);
    }

    #[test]
    fn read_returns_none_when_marker_oversized() {
        // Marker lives in a user-writable directory — guard against a giant
        // file OOMing the app. Anything past MARKER_MAX_BYTES is treated as
        // corrupt.
        let tmp = TempDir::new().unwrap();
        let payload = vec![b'x'; (MARKER_MAX_BYTES + 1024) as usize];
        fs::write(tmp.path().join(ACTIVE_ACCOUNT_FILE), &payload).unwrap();
        assert_eq!(read_active_account_file_in(tmp.path()).unwrap(), None);
    }

    #[test]
    fn read_trims_whitespace() {
        let tmp = TempDir::new().unwrap();
        touch_account_dir(tmp.path(), VALID_A);
        fs::write(
            tmp.path().join(ACTIVE_ACCOUNT_FILE),
            format!("  {}\n", VALID_A),
        ).unwrap();
        assert_eq!(
            read_active_account_file_in(tmp.path()).unwrap(),
            Some(VALID_A.to_string())
        );
    }

    #[test]
    fn read_handles_crlf_line_endings() {
        let tmp = TempDir::new().unwrap();
        touch_account_dir(tmp.path(), VALID_A);
        fs::write(
            tmp.path().join(ACTIVE_ACCOUNT_FILE),
            format!("{}\r\n", VALID_A),
        ).unwrap();
        assert_eq!(
            read_active_account_file_in(tmp.path()).unwrap(),
            Some(VALID_A.to_string())
        );
    }

    #[test]
    fn npub_validator_rejects_uppercase_prefix() {
        let upper = format!("NPUB1{}", &VALID_A[5..]);
        assert!(!is_valid_npub(&upper));
    }

    #[test]
    fn write_then_read_round_trips_with_newline() {
        // Belt-and-braces check: confirms our own writer (which appends \n)
        // round-trips through our own reader (which trims) with no surprises.
        let tmp = TempDir::new().unwrap();
        touch_account_dir(tmp.path(), VALID_A);
        write_active_account_file_in(tmp.path(), VALID_A).unwrap();

        let raw = fs::read_to_string(tmp.path().join(ACTIVE_ACCOUNT_FILE)).unwrap();
        assert!(raw.ends_with('\n'));

        assert_eq!(
            read_active_account_file_in(tmp.path()).unwrap(),
            Some(VALID_A.to_string())
        );
    }

    #[test]
    fn write_overwrites_previous_marker_atomically() {
        let tmp = TempDir::new().unwrap();
        touch_account_dir(tmp.path(), VALID_A);
        touch_account_dir(tmp.path(), VALID_B);

        write_active_account_file_in(tmp.path(), VALID_A).unwrap();
        write_active_account_file_in(tmp.path(), VALID_B).unwrap();

        assert_eq!(
            read_active_account_file_in(tmp.path()).unwrap(),
            Some(VALID_B.to_string())
        );
        // The temp file used for atomic rename should not linger.
        assert!(!tmp.path().join(format!("{}.tmp", ACTIVE_ACCOUNT_FILE)).exists());
    }

    #[test]
    fn clear_removes_marker_and_is_idempotent() {
        let tmp = TempDir::new().unwrap();
        touch_account_dir(tmp.path(), VALID_A);
        write_active_account_file_in(tmp.path(), VALID_A).unwrap();
        assert!(tmp.path().join(ACTIVE_ACCOUNT_FILE).exists());

        clear_active_account_file_in(tmp.path()).unwrap();
        assert!(!tmp.path().join(ACTIVE_ACCOUNT_FILE).exists());

        // Calling clear again on an already-clean state must not error.
        clear_active_account_file_in(tmp.path()).unwrap();
    }

    #[test]
    fn list_npubs_finds_valid_dirs_only() {
        let tmp = TempDir::new().unwrap();
        touch_account_dir(tmp.path(), VALID_A);
        touch_account_dir(tmp.path(), VALID_B);
        // Decoys: stray dirs and files that must NOT be picked up.
        fs::create_dir_all(tmp.path().join("npub1tooshort")).unwrap();
        fs::create_dir_all(tmp.path().join("not-an-npub-dir")).unwrap();
        fs::create_dir_all(tmp.path().join("tor")).unwrap();
        fs::write(tmp.path().join(ACTIVE_ACCOUNT_FILE), VALID_A).unwrap();

        let mut found = list_account_npubs_in(tmp.path());
        found.sort();
        let mut expected = vec![VALID_A.to_string(), VALID_B.to_string()];
        expected.sort();
        assert_eq!(found, expected);
    }

    #[test]
    fn list_npubs_skips_dirs_containing_invalid_chars() {
        let tmp = TempDir::new().unwrap();
        // Insert a 'b', 'i', 'o', or '1' into the body — invalid bech32 chars.
        let mut bogus = String::from(VALID_A);
        bogus.replace_range(10..11, "b");
        fs::create_dir_all(tmp.path().join(&bogus)).unwrap();

        let found = list_account_npubs_in(tmp.path());
        assert!(found.is_empty(), "found unexpected entries: {:?}", found);
    }

    #[test]
    fn write_creates_app_data_dir_if_missing() {
        let tmp = TempDir::new().unwrap();
        let nested = tmp.path().join("does/not/exist/yet");
        // Parent app_data is auto-created by mkdir_all; the account dir must
        // also exist by the time we write, so the marker can't end up
        // pointing at a non-existent account.
        std::fs::create_dir_all(&nested).unwrap();
        touch_account_dir(&nested, VALID_A);
        write_active_account_file_in(&nested, VALID_A).unwrap();
        assert!(nested.join(ACTIVE_ACCOUNT_FILE).exists());
    }
}

// pending-account accessors removed — see comment above the static decl.
// All callers use `src-tauri::account_manager::{get,set,clear}_pending_account`.

// ============================================================================
// Connection Pools
// ============================================================================

/// One account's database resources, held behind an `Arc`.
///
/// The connections an account uses are reachable ONLY through its own
/// `Session`, so a task that captured one keeps talking to the account it
/// started with even after a swap — it cannot be handed the next account's
/// database, because it never asks "who is current?" again.
///
/// That makes teardown structural: swapping installs a new `Session` and drops
/// the reference to the old one, whose pool closes when the last in-flight
/// guard finishes with it. Nothing to clear, nothing to remember to clear.
pub struct Session {
    /// Identity for "is this the account on screen?".
    ///
    /// Not the `Arc` address: binding a session to a database builds a new one
    /// holding the same state (see `rebound`), and a task bound to the session
    /// it grew from is still that account's. Comparing addresses would make
    /// those tasks silently stop painting after a re-initialise.
    id: u64,
    /// The database this session opens, resolved ONCE when it is built.
    /// `None` only before an account is bound, where there is nothing better
    /// than the ambient lookup to fall back to.
    db_path: Option<PathBuf>,
    read_pool: Mutex<Vec<rusqlite::Connection>>,
    /// Signalled when a reader comes home, for a read waiting on one.
    reader_free: std::sync::Condvar,
    /// Pooled readers out right now; with the idle ones, never past [`MAX_READERS`].
    readers_out: std::sync::atomic::AtomicUsize,
    passing_readers: std::sync::atomic::AtomicUsize,
    write_conn: Mutex<Option<rusqlite::Connection>>,
    /// Signalled when the writer comes home, for a write waiting on it.
    writer_free: std::sync::Condvar,
    /// Writer guards out right now: none out and none home means nothing to wait for.
    writers_out: std::sync::atomic::AtomicUsize,
    retired: std::sync::atomic::AtomicBool,
    /// This account's chats and profiles in memory — the DB's read-through
    /// cache, and so bound to the same account for the same reason.
    chat_state: Arc<tokio::sync::Mutex<crate::state::ChatState>>,
    /// Everything else the account owns, keyed by type. See [`Session::scoped`].
    scoped: RwLock<std::collections::HashMap<std::any::TypeId, Arc<dyn std::any::Any + Send + Sync>>>,
    /// Raised when this account stops being the one on screen.
    stopped: SessionStop,
}

/// "This account is no longer current" — a flag long work polls, and a signal
/// it can await.
#[derive(Default)]
struct SessionStop {
    flag: std::sync::atomic::AtomicBool,
    wake: tokio::sync::Notify,
}

impl Session {
    pub(crate) fn empty() -> Arc<Self> {
        let s = Arc::new(Session {
            id: next_session_id(),
            db_path: None,
            read_pool: Mutex::new(Vec::new()),
            reader_free: std::sync::Condvar::new(),
            readers_out: std::sync::atomic::AtomicUsize::new(0),
            passing_readers: std::sync::atomic::AtomicUsize::new(0),
            write_conn: Mutex::new(None),
            writer_free: std::sync::Condvar::new(),
            writers_out: std::sync::atomic::AtomicUsize::new(0),
            retired: std::sync::atomic::AtomicBool::new(false),
            chat_state: Arc::new(tokio::sync::Mutex::new(crate::state::ChatState::new())),
            scoped: RwLock::new(std::collections::HashMap::new()),
            stopped: SessionStop::default(),
        });
        crate::transport::prefs::attach(&s);
        crate::media::ram::attach(&s);
        crate::media::store::attach(&s);
        crate::media::pending::attach(&s);
        s
    }

    /// A session bound to one account's database file, with a fresh in-memory
    /// state — the caller loads it from that database.
    fn bound(db_path: PathBuf) -> Arc<Self> {
        let s = Arc::new(Session {
            id: next_session_id(),
            db_path: Some(db_path),
            read_pool: Mutex::new(Vec::new()),
            reader_free: std::sync::Condvar::new(),
            readers_out: std::sync::atomic::AtomicUsize::new(0),
            passing_readers: std::sync::atomic::AtomicUsize::new(0),
            write_conn: Mutex::new(None),
            writer_free: std::sync::Condvar::new(),
            writers_out: std::sync::atomic::AtomicUsize::new(0),
            retired: std::sync::atomic::AtomicBool::new(false),
            chat_state: Arc::new(tokio::sync::Mutex::new(crate::state::ChatState::new())),
            scoped: RwLock::new(std::collections::HashMap::new()),
            stopped: SessionStop::default(),
        });
        crate::transport::prefs::attach(&s);
        crate::media::ram::attach(&s);
        crate::media::store::attach(&s);
        crate::media::pending::attach(&s);
        track_database_session(s)
    }

    /// The same account's session, pointed at its database, keeping everything
    /// it already holds.
    ///
    /// Two callers need this. Re-initialising an account that is already open —
    /// `init_database` is documented idempotent, and the schema check and
    /// Android's background sync both re-run it — must not empty the chat list
    /// under a running app. And a login legitimately fills a session before the
    /// account's database exists: creating an account installs its keys and
    /// client first, and only reaches `init_database` once the user has chosen
    /// a PIN. Binding the session it was filling is a promotion, not a swap.
    fn rebound(&self, db_path: PathBuf) -> Arc<Self> {
        track_database_session(Arc::new(Session {
            id: self.id,
            db_path: Some(db_path),
            read_pool: Mutex::new(Vec::new()),
            reader_free: std::sync::Condvar::new(),
            readers_out: std::sync::atomic::AtomicUsize::new(0),
            passing_readers: std::sync::atomic::AtomicUsize::new(0),
            write_conn: Mutex::new(None),
            writer_free: std::sync::Condvar::new(),
            writers_out: std::sync::atomic::AtomicUsize::new(0),
            retired: std::sync::atomic::AtomicBool::new(false),
            chat_state: self.chat_state.clone(),
            scoped: RwLock::new(self.scoped.read().unwrap_or_else(|e| e.into_inner()).clone()),
            stopped: SessionStop::default(),
        }))
    }

    /// Whether this session has the database at `path` open for reading and writing.
    fn is_open_at(&self, path: &std::path::Path) -> bool {
        // The browser's files aren't on a filesystem to look at.
        let there = cfg!(target_arch = "wasm32") || path.exists();
        there
            && self.db_path.as_deref() == Some(path)
            && (self.write_conn.lock().unwrap_or_else(|e| e.into_inner()).is_some()
                || self.writers_out.load(std::sync::atomic::Ordering::Relaxed) > 0)
    }

    /// This account's instance of `T`, built on first touch.
    ///
    /// The home for anything an account owns beyond its database: caches keyed
    /// by its row ids, queues holding its work, routing tables holding its
    /// keys. Previously these were process globals with a hand-written clear in
    /// two teardown paths, which is how they drifted — one path cleared fields
    /// the other did not, and a cache added without a clear leaked into the
    /// next account. Here there is nothing to clear: the account's instances go
    /// when its session does.
    ///
    /// Keyed by a marker type the owning module declares, so the session never
    /// has to know what any of this is, and two modules storing the same SHAPE
    /// (say a `Mutex<HashMap<PublicKey, _>>`) can't collide on one slot.
    ///
    /// ```ignore
    /// struct InboxRelayCache;               // the key, private to this module
    /// fn cache() -> Arc<Mutex<HashMap<PublicKey, CachedRelays>>> {
    ///     db::current_session().scoped::<InboxRelayCache, _>()
    /// }
    /// ```
    pub fn scoped<K: 'static, T: Default + Send + Sync + 'static>(self: &Arc<Self>) -> Arc<T> {
        let key = std::any::TypeId::of::<(K, T)>();
        if let Some(existing) = self.scoped.read().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return existing.clone().downcast::<T>().expect("keyed by its own TypeId");
        }
        let mut map = self.scoped.write().unwrap_or_else(|e| e.into_inner());
        // Another thread may have inserted while the read lock was released.
        map.entry(key)
            .or_insert_with(|| Arc::new(T::default()) as Arc<dyn std::any::Any + Send + Sync>)
            .clone()
            .downcast::<T>()
            .expect("keyed by its own TypeId")
    }

    /// This session's identity. Stable across a re-initialise of the same
    /// account, distinct for every other. Callers that key a cache by "which
    /// account is this" use it in place of the old generation counter.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// The database this session opens, once it is bound to one.
    pub fn db_path(&self) -> Option<PathBuf> {
        self.db_path.clone()
    }

    /// Whether this account has been switched away from.
    ///
    /// Purely an efficiency signal. Work that continues past it is still
    /// CORRECT — it writes to this account's own storage and paints nothing —
    /// it is just no longer work anyone is waiting for. Long syncs poll this at
    /// their loop heads so a swap stops the relay traffic and the decryption
    /// rather than grinding on for a screen nobody is looking at.
    ///
    /// Never use it to decide whether a write is SAFE. That is structural now.
    pub fn stopped(&self) -> bool {
        self.stopped.flag.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Resolves once this account is switched away from — for `select!` against
    /// a fetch, so an in-flight request is dropped instead of awaited out.
    pub async fn on_stop(&self) {
        loop {
            let waiting = self.stopped.wake.notified();
            if self.stopped() {
                return;
            }
            waiting.await;
            if self.stopped() {
                return;
            }
        }
    }

    fn stop(&self) {
        self.stopped.flag.store(true, std::sync::atomic::Ordering::Release);
        self.stopped.wake.notify_waiters();
    }

    /// Whether this session is the account currently on screen.
    ///
    /// For code holding a session it captured earlier — a drop handler, a
    /// callback fired by a relay OK — where there is no await to be bound
    /// across and the question is "is what I captured still current?".
    pub fn is_live(&self) -> bool {
        self.id == CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner()).id
    }

    /// This account's in-memory chats and profiles.
    ///
    /// Reached through the session, so a task bound to account A keeps reading
    /// and writing A's chats after a swap. Its state is then an orphan nothing
    /// displays, rather than corruption in the account now on screen.
    pub fn chat_state(&self) -> Arc<tokio::sync::Mutex<crate::state::ChatState>> {
        self.chat_state.clone()
    }

    /// Where THIS session opens connections. A bound session never consults the
    /// ambient account, so a pool miss after a swap still opens the file this
    /// session belongs to rather than the incoming account's.
    fn path(&self) -> Result<PathBuf, String> {
        match &self.db_path {
            Some(p) => Ok(p.clone()),
            None => get_current_db_path(),
        }
    }

    /// Take a READ connection from this session, opening one against this
    /// session's own database if the pool is empty.
    ///
    /// The pool grows to `MAX_READERS` and stays: a reader closed later would free its
    /// schema and caches into pages shared with long-lived data, holes the system never
    /// takes back. Past the cap a read waits for one to come home (queries take micro- to
    /// milliseconds); a nested read on this thread, or a wait past `READER_WAIT`, opens a
    /// passing connection that closes on return.
    #[track_caller]
    pub fn acquire_read(self: &Arc<Self>) -> Result<ConnectionGuard, String> {
        use std::sync::atomic::Ordering;
        let nested = READERS_HERE.with(|n| n.get() > 0) || NEVER_WAIT.with(std::cell::Cell::get);
        let deadline = web_time::Instant::now() + READER_WAIT;
        let mut pool = self.read_pool.lock().unwrap_or_else(|e| e.into_inner());
        let pooled = loop {
            if self.retired.load(Ordering::Acquire) {
                return Err("account database has been removed".into());
            }
            // The most recently used: the rest stay cold.
            if let Some(conn) = pool.pop() {
                self.readers_out.fetch_add(1, Ordering::Relaxed);
                return Ok(ConnectionGuard::new(conn, self.clone(), true));
            }
            if self.readers_out.load(Ordering::Relaxed) < MAX_READERS {
                break true;
            }
            if nested {
                break false;
            }
            // One thread on the web: nothing else could bring a reader back.
            #[cfg(target_arch = "wasm32")]
            break false;
            #[cfg(not(target_arch = "wasm32"))]
            {
                let left = deadline.saturating_duration_since(web_time::Instant::now());
                if left.is_zero() {
                    break false;
                }
                pool = self.reader_free.wait_timeout(pool, left).unwrap_or_else(|e| e.into_inner()).0;
            }
        };
        #[cfg(target_arch = "wasm32")]
        let _ = deadline;
        // Counted before the lock goes, so the cap holds against a read arriving meanwhile.
        let path = self.path()?;
        if pooled {
            self.readers_out.fetch_add(1, Ordering::Relaxed);
        } else {
            self.passing_readers.fetch_add(1, Ordering::Relaxed);
        }
        drop(pool);
        if !pooled {
            crate::boot_probe::note(&crate::boot_probe::DB_PASSING_READS);
        }
        match create_connection(&path) {
            Ok(conn) => Ok(ConnectionGuard::new(conn, self.clone(), pooled)),
            Err(e) => {
                {
                    let _held = self.read_pool.lock().unwrap_or_else(|e| e.into_inner());
                    if pooled {
                        self.readers_out.fetch_sub(1, Ordering::Relaxed);
                    } else {
                        self.passing_readers.fetch_sub(1, Ordering::Relaxed);
                    }
                    self.reader_free.notify_all();
                }
                Err(e)
            }
        }
    }

    /// Take THE write connection from this session, opening one against this
    /// session's own database if the slot is empty.
    ///
    /// SQLite takes one writer at a time, so a second connection gains nothing: it parses
    /// the schema, then sleeps in SQLite's busy poll. Waiting here wakes the moment the
    /// writer returns. A nested write on this thread, or a holder past `WRITER_WAIT`,
    /// opens its own.
    #[track_caller]
    pub fn acquire_write(self: &Arc<Self>) -> Result<WriteConnectionGuard, String> {
        use std::sync::atomic::Ordering;
        let nested = WRITERS_HERE.with(|n| n.get() > 0) || NEVER_WAIT.with(std::cell::Cell::get);
        let deadline = web_time::Instant::now() + WRITER_WAIT;
        let mut slot = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if self.retired.load(Ordering::Acquire) {
                return Err("account database has been removed".into());
            }
            if let Some(conn) = slot.take() {
                self.writers_out.fetch_add(1, Ordering::Relaxed);
                return Ok(WriteConnectionGuard::new(conn, self.clone()));
            }
            if nested || self.writers_out.load(Ordering::Relaxed) == 0 {
                break;
            }
            // One thread on the web: nothing else could bring the writer back.
            #[cfg(target_arch = "wasm32")]
            break;
            #[cfg(not(target_arch = "wasm32"))]
            {
                let left = deadline.saturating_duration_since(web_time::Instant::now());
                if left.is_zero() {
                    break;
                }
                slot = self.writer_free.wait_timeout(slot, left).unwrap_or_else(|e| e.into_inner()).0;
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = deadline;
        // Counted before the lock goes, so a write arriving meanwhile waits for this one.
        let path = self.path()?;
        self.writers_out.fetch_add(1, Ordering::Relaxed);
        drop(slot);
        crate::boot_probe::note(&crate::boot_probe::DB_OWN_WRITES);
        match create_connection(&path) {
            Ok(conn) => Ok(WriteConnectionGuard::new(conn, self.clone())),
            Err(e) => {
                let _held = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
                self.writers_out.fetch_sub(1, Ordering::Relaxed);
                self.writer_free.notify_all();
                Err(e)
            }
        }
    }
}

/// The account whose resources new work binds to. Read once at the START of a
/// unit of work; hold the `Arc` for its duration.
static CURRENT_SESSION: LazyLock<RwLock<Arc<Session>>> = LazyLock::new(|| RwLock::new(Session::empty()));

static DATABASE_SESSIONS: LazyLock<Mutex<Vec<(PathBuf, std::sync::Weak<Session>)>>> = LazyLock::new(|| Mutex::new(Vec::new()));

fn track_database_session(session: Arc<Session>) -> Arc<Session> {
    if let Some(path) = &session.db_path {
        track_session_at(&session, path);
    }
    session
}

fn track_session_at(session: &Arc<Session>, path: &std::path::Path) {
    let mut sessions = DATABASE_SESSIONS.lock().unwrap_or_else(|e| e.into_inner());
    sessions.retain(|(_, s)| s.strong_count() != 0);
    sessions.push((path.to_owned(), Arc::downgrade(session)));
}

/// Close all sessions for an account before removing its directory.
pub async fn retire_account_databases(path: &std::path::Path) -> Result<(), String> {
    use std::sync::atomic::Ordering;
    if CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner()).db_path.as_deref() == Some(path) {
        return Err("cannot remove the active account database".into());
    }
    let sessions: Vec<_> = DATABASE_SESSIONS
        .lock().unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|(p, _)| p == path)
        .filter_map(|(_, s)| s.upgrade())
        .collect();
    for session in &sessions {
        let mut readers = session.read_pool.lock().unwrap_or_else(|e| e.into_inner());
        let mut writer = session.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        session.retired.store(true, Ordering::Release);
        readers.clear();
        *writer = None;
        session.reader_free.notify_all();
        session.writer_free.notify_all();
    }
    let deadline = web_time::Instant::now() + std::time::Duration::from_secs(5);
    while sessions.iter().any(|s| {
        s.readers_out.load(Ordering::Acquire) != 0
            || s.passing_readers.load(Ordering::Acquire) != 0
            || s.writers_out.load(Ordering::Acquire) != 0
    }) {
        if web_time::Instant::now() >= deadline {
            return Err("account database is still in use".into());
        }
        crate::rt::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    Ok(())
}

tokio::task_local! {
    /// The session this task is bound to, installed by [`spawn_bound`].
    ///
    /// Readable from any code running on the task, including the synchronous
    /// `db::` helpers an async body calls — which is what lets every existing
    /// call site become account-correct without growing a parameter.
    static TASK_SESSION: Arc<Session>;
}

/// The session THIS work belongs to.
///
/// A task bound by [`spawn_bound`] gets the account it started under, for its
/// whole life, however many awaits it spans and whoever logs in meanwhile. That
/// is the property the std::sync::Arc<crate::db::Session> checks were approximating by hand.
///
/// Unbound callers (startup, the UI command that performs the swap itself) get
/// the live account, which for them is the correct and only meaningful answer.
pub fn current_session() -> Arc<Session> {
    TASK_SESSION
        .try_with(Arc::clone)
        .unwrap_or_else(|_| CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner()).clone())
}

/// Run `fut` pinned to the CURRENT account, without spawning.
///
/// The counterpart to [`spawn_bound`] for work that is NOT a task we started:
/// a Tauri command, an SDK call, a JNI entry point. Nothing installs a session
/// for those, so every `db::` call inside them re-resolves the live account and
/// a swap mid-operation silently moves the rest of their writes. Wrapping the
/// body fixes the account for its whole duration — a swap then leaves the
/// operation completing against the account that asked for it, which is both
/// the correct outcome and the one the user intended.
///
/// This is what makes the hand-written "did the account change?" checks
/// unnecessary rather than merely redundant.
/// NOT an `async fn`, and that is load-bearing. An `async fn` stores its
/// parameters in the state machine it returns, so `scoped` would be sized to
/// hold the body it binds — and nesting would multiply, exactly as passing the
/// future to `scope` unboxed does. A plain fn returning `impl Future` hands
/// back a wrapper around a `Pin<Box<_>>`: a pointer, whatever the body.
///
/// This is not hypothetical. Boot crashed with a stack overflow on BOTH Android
/// and macOS, several layers into the community sync, on stacks every test here
/// runs on happily. `binding_a_future_does_not_embed_it` is the guard.
pub fn scoped<F: std::future::Future>(fut: F) -> impl std::future::Future<Output = F::Output> {
    TASK_SESSION.scope(current_session(), Box::pin(fut))
}

/// [`scoped`], but the RESULT is refused if the account changed while it ran.
///
/// For an operation whose value goes back to the UI. The work itself completed
/// correctly against its own account; what must not happen is that value being
/// painted into, or acted on by, the account now on screen. One wrapper in
/// place of a check before every write.
pub fn scoped_result<T, E, F>(fut: F) -> impl std::future::Future<Output = Result<T, E>>
where
    F: std::future::Future<Output = Result<T, E>>,
    E: From<String>,
{
    let session = current_session();
    let id = session.id;
    // Bind first, so the async block below holds only the (pointer-sized)
    // bound future rather than the body. See `scoped`.
    let bound = TASK_SESSION.scope(session, Box::pin(fut));
    async move {
        let out = bound.await;
        if id != CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner()).id {
            return Err(E::from("account changed during the operation".to_string()));
        }
        out
    }
}

/// Run `fut` pinned to a session you already hold.
///
/// For code that captured a session earlier and wants to finish that account's
/// work through it — and for tests, which need to read an account's storage
/// after the live session has moved on.
pub fn with_session<F: std::future::Future>(
    session: Arc<Session>,
    fut: F,
) -> impl std::future::Future<Output = F::Output> {
    TASK_SESSION.scope(session, Box::pin(fut))
}

/// Run blocking `f` on the blocking pool as the CURRENT account's work: a pool thread carries
/// no task binding of its own.
#[cfg(not(target_arch = "wasm32"))]
pub async fn blocking_bound<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let session = current_session();
    tokio::task::spawn_blocking(move || TASK_SESSION.sync_scope(session, f)).await.map_err(|e| e.to_string())
}

/// Spawn a task pinned to the CURRENT account.
///
/// Everything it does through `db::` resolves to that account for as long as it
/// runs, so an account switch mid-flight can no longer redirect its writes. Use
/// this for any task that touches per-account state; a bare `tokio::spawn`
/// leaves the task reading whoever is live at the moment it asks.
pub fn spawn_bound<F>(fut: F) -> crate::rt::JoinHandle<F::Output>
where
    F: std::future::Future + crate::rt::MaybeSend + 'static,
    F::Output: crate::rt::MaybeSend + 'static,
{
    let session = current_session();
    // spawn-detached: this IS the binding — it installs the session it just read.
    crate::rt::spawn(TASK_SESSION.scope(session, fut))
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").field("id", &self.id).field("db", &self.db_path).finish()
    }
}

/// Has the account this work belongs to been switched away from?
///
/// Check it at the head of a long loop — a sync page, a relay in a fan-out, a
/// channel in a sweep — and stop. Continuing is safe, just wasteful.
pub fn session_stopped() -> bool {
    current_session().stopped()
}

/// The live account's session id — for caches keyed by "which account is this".
pub fn current_session_id() -> u64 {
    current_session().id
}

/// The session on screen, ignoring the task binding: what unbound network code acts for.
pub fn live_session() -> Arc<Session> {
    CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// [`live_session`]'s id.
pub fn live_session_id() -> u64 {
    CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner()).id
}

/// Whether the work running here belongs to the account currently on screen.
///
/// There is exactly one UI, showing one account. A task bound to a previous
/// account keeps working correctly — its database, its chats, its client — but
/// what it produces must not be painted into the account the user is now
/// looking at. Every emission asks this, which is why almost none of them has
/// to ask it by hand.
pub fn session_is_live() -> bool {
    current_session().id == CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner()).id
}

/// Whether THIS work writes to the account on screen. The at-rest vault and the encryption flag
/// describe that account only, so sealing for any other is refused. A rebind of the same account
/// keeps its database, so it still counts.
pub fn writes_to_live_account() -> bool {
    let mine = current_session();
    let live = CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner());
    mine.id == live.id || (mine.db_path.is_some() && mine.db_path == live.db_path)
}

fn next_session_id() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Install a fresh session, dropping the reference to the previous one. Any
/// guard still outstanding against the old session returns its connection
/// there, and that pool closes with it.
fn replace_session() {
    install(Session::empty());
}

/// Install `next` and tell the outgoing account's work to stop.
fn install(next: Arc<Session>) {
    let (prev, next_id) = {
        // Sealed writes check the live account under a ticket; waiting them out here means none
        // straddles the switch.
        let _switch = crate::crypto::gate::switching();
        crate::crypto::forget_previous_key();
        let mut current = CURRENT_SESSION.write().unwrap_or_else(|e| e.into_inner());
        if current.id != next.id {
            current.stop();
            crate::media::ram::clear_for(&current);
        }
        let prev = current.id;
        let next_id = next.id;
        *current = next;
        (prev, next_id)
    };
    // After the write lock: the epoch bump reads the live id.
    crate::transport::on_session_installed(prev, next_id);
    crate::profile::sync::wake_processor();
}

/// RAII guard for READ connections — auto-returns to its OWN session's pool.
///
/// Holding the `Arc` is what makes the return safe: the connection goes back
/// where it came from, so a guard outstanding across an account swap can never
/// hand account A's connection to account B. When that older session has no
/// references left, its pool closes with it.
/// Not `Send`, like the writer's: a reader stays on its thread, so a nested read on that
/// thread is always seen as one.
pub struct ConnectionGuard {
    conn: Option<rusqlite::Connection>,
    session: Arc<Session>,
    /// A pool member, rather than a passing connection that closes on return.
    pooled: bool,
    _not_send: std::marker::PhantomData<*const ()>,
    /// When and where it was taken, to name a holder that keeps other reads waiting.
    taken: (web_time::Instant, &'static std::panic::Location<'static>),
}

impl ConnectionGuard {
    #[track_caller]
    fn new(conn: rusqlite::Connection, session: Arc<Session>, pooled: bool) -> Self {
        READERS_HERE.with(|n| n.set(n.get() + 1));
        Self {
            conn: Some(conn),
            session,
            pooled,
            _not_send: std::marker::PhantomData,
            taken: (web_time::Instant::now(), std::panic::Location::caller()),
        }
    }
}

impl Deref for ConnectionGuard {
    type Target = rusqlite::Connection;
    fn deref(&self) -> &Self::Target { self.conn.as_ref().expect("Connection already taken") }
}

impl DerefMut for ConnectionGuard {
    fn deref_mut(&mut self) -> &mut Self::Target { self.conn.as_mut().expect("Connection already taken") }
}

/// Readers a session pools. The boot burst asks for more at once; they wait their turn.
const MAX_READERS: usize = 8;
/// How long a read waits for a pooled reader before opening a passing one. A passing connection
/// on a large database reads the schema and maps the file anew, so a busy pool is waited out.
const READER_WAIT: std::time::Duration = std::time::Duration::from_secs(2);
/// A connection held this long keeps others waiting: the startup census names where.
const SLOW_HOLD: std::time::Duration = std::time::Duration::from_millis(100);
/// How long a write waits for the writer before opening a connection of its own.
const WRITER_WAIT: std::time::Duration = std::time::Duration::from_millis(250);

thread_local! {
    /// Writer guards this thread holds: a nested write must not wait on itself.
    static WRITERS_HERE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// Reader guards this thread holds: a nested read must not wait on its own pool.
    static READERS_HERE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// A thread that must never block on the pools (the UI's): it opens a passing
    /// connection rather than wait.
    static NEVER_WAIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Marks the calling thread as one that never waits on a pool. A host calls it from its UI
/// thread, where synchronous commands run: a wait there freezes the window.
pub fn never_wait_on_this_thread() {
    NEVER_WAIT.with(|f| f.set(true));
}

/// Homes a session's writer. A write may already be waiting on it (the session goes live
/// before its writer does), and one already returned is kept.
fn install_writer(session: &Session, conn: rusqlite::Connection) {
    let mut slot = session.write_conn.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        *slot = Some(conn);
        session.writer_free.notify_all();
    }
}

/// Page cache a connection keeps once it goes idle. A burst (an archival sync, a re-encryption
/// sweep) has the full `cache_size` while it runs; what it leaves behind goes on return. The
/// bundled build's page cache is one pool per process, so a trim hands back every idle page.
const IDLE_CACHE_BYTES: i32 = 2 << 20;

fn page_cache_bytes(conn: &rusqlite::Connection) -> i32 {
    db_status(conn, rusqlite::ffi::SQLITE_DBSTATUS_CACHE_USED)
}

/// Pages this connection has written since it opened (to the WAL; a checkpoint writes them again).
fn pages_written(conn: &rusqlite::Connection) -> i32 {
    db_status(conn, rusqlite::ffi::SQLITE_DBSTATUS_CACHE_WRITE)
}

fn db_status(conn: &rusqlite::Connection, what: std::os::raw::c_int) -> i32 {
    let (mut now, mut peak) = (0, 0);
    // SAFETY: the handle lives as long as the borrow, and this only reads pager stats.
    unsafe {
        rusqlite::ffi::sqlite3_db_status(conn.handle(), what, &mut now, &mut peak, 0);
    }
    now
}

fn trim_for_idle(conn: &rusqlite::Connection) {
    if page_cache_bytes(conn) > IDLE_CACHE_BYTES {
        crate::boot_probe::note(&crate::boot_probe::DB_TRIMS);
        let _ = conn.release_memory();
    }
}

impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        READERS_HERE.with(|n| n.set(n.get().saturating_sub(1)));
        let held = self.taken.0.elapsed();
        if held >= SLOW_HOLD {
            crate::boot_probe::note_slow_hold(false, self.taken.1, held);
            #[cfg(debug_assertions)]
            crate::log_warn!("[DB] reader held {} ms from {}", held.as_millis(), self.taken.1);
        }
        let Some(conn) = self.conn.take() else { return };
        if !self.pooled {
            drop(conn);
            self.session.passing_readers.fetch_sub(1, std::sync::atomic::Ordering::Release);
            return;
        }
        // Only the last reader home trims: amid a burst, a released cache is read back at once.
        if self.session.readers_out.load(std::sync::atomic::Ordering::Relaxed) <= 1 {
            trim_for_idle(&conn);
        }
        let mut pool = self.session.read_pool.lock().unwrap_or_else(|e| e.into_inner());
        if self.session.retired.load(std::sync::atomic::Ordering::Acquire) {
            drop(conn);
        } else {
            pool.push(conn);
        }
        // fetch_update: its rename, try_update, is newer than the toolchains Vector builds with.
        #[allow(deprecated)]
        let _ = self.session.readers_out.fetch_update(
            std::sync::atomic::Ordering::Release,
            std::sync::atomic::Ordering::Relaxed,
            |n| n.checked_sub(1),
        );
        self.session.reader_free.notify_all();
    }
}

/// RAII guard for the WRITE connection — auto-returns on drop.
/// Not `Send`: a writer stays on its thread, so it is never held across an `.await` and a
/// nested write on that thread is always seen as one.
pub struct WriteConnectionGuard {
    conn: Option<rusqlite::Connection>,
    session: Arc<Session>,
    _not_send: std::marker::PhantomData<*const ()>,
    /// When and where it was taken, to name a holder that makes other writes wait.
    taken: (web_time::Instant, &'static std::panic::Location<'static>),
    /// [`pages_written`] as it was taken, to name the writers that cost the disk most.
    pages: i32,
}

impl WriteConnectionGuard {
    #[track_caller]
    fn new(conn: rusqlite::Connection, session: Arc<Session>) -> Self {
        WRITERS_HERE.with(|n| n.set(n.get() + 1));
        Self {
            pages: pages_written(&conn),
            conn: Some(conn),
            session,
            _not_send: std::marker::PhantomData,
            taken: (web_time::Instant::now(), std::panic::Location::caller()),
        }
    }
}

impl Deref for WriteConnectionGuard {
    type Target = rusqlite::Connection;
    fn deref(&self) -> &Self::Target { self.conn.as_ref().expect("Write connection already taken") }
}

impl DerefMut for WriteConnectionGuard {
    fn deref_mut(&mut self) -> &mut Self::Target { self.conn.as_mut().expect("Write connection already taken") }
}

impl Drop for WriteConnectionGuard {
    fn drop(&mut self) {
        WRITERS_HERE.with(|n| n.set(n.get().saturating_sub(1)));
        let held = self.taken.0.elapsed();
        if held >= SLOW_HOLD {
            crate::boot_probe::note_slow_hold(true, self.taken.1, held);
            #[cfg(debug_assertions)]
            crate::log_warn!("[DB] writer held {} ms from {}", held.as_millis(), self.taken.1);
        }
        if let Some(conn) = self.conn.take() {
            crate::boot_probe::note_pages(self.taken.1, pages_written(&conn).wrapping_sub(self.pages));
            if self.session.readers_out.load(std::sync::atomic::Ordering::Relaxed) == 0 {
                trim_for_idle(&conn);
            }
            {
                let mut slot = self.session.write_conn.lock().unwrap_or_else(|e| e.into_inner());
                if self.session.retired.load(std::sync::atomic::Ordering::Acquire) {
                    drop(conn);
                } else if slot.is_none() {
                    *slot = Some(conn);
                } else {
                    drop(conn);
                }
                #[allow(deprecated)]
                let _ = self.session.writers_out.fetch_update(
                    std::sync::atomic::Ordering::Release,
                    std::sync::atomic::Ordering::Relaxed,
                    |n| n.checked_sub(1),
                );
                self.session.writer_free.notify_all();
            }
        }
    }
}

// ============================================================================
// Connection Factory
// ============================================================================

/// Single source of truth for per-account directories. Every per-account
/// subsystem (DB, Tor state) resolves its path through this;
/// compose further subpaths with `.join(...)` — never insert layers
/// between `<app_data>` and `<npub>`.
///
/// Validates npub format before joining as defence-in-depth against
/// path traversal: a crafted IPC input like `"../../etc"` would
/// otherwise yield `<app_data>/../../etc` and downstream
/// `remove_dir_all` (delete_account, logout) would walk arbitrary dirs.
pub fn account_dir(npub: &str) -> Result<PathBuf, String> {
    if !is_valid_npub(npub) {
        return Err(format!("Invalid npub format: {}", npub));
    }
    Ok(get_app_data_dir()?.join(npub))
}

/// Make every commit so far durable: the write-ahead log synced to disk. Commits are only
/// written, not synced, until a checkpoint; this is for a step that can't be undone after them.
#[cfg(not(target_arch = "wasm32"))]
pub fn sync_wal() -> Result<(), String> {
    let db = current_account_dir()?.join("vector.db");
    for path in [db.with_file_name("vector.db-wal"), db] {
        // Windows flushes only a handle opened for writing.
        match std::fs::OpenOptions::new().read(true).write(true).open(&path) {
            Ok(file) => file.sync_all().map_err(|e| format!("sync {}: {e}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("sync {}: {e}", path.display())),
        }
    }
    Ok(())
}

/// The directory of the account this task belongs to, for files that are that
/// account's alone. Resolved through the session, never the account on screen.
pub fn current_account_dir() -> Result<PathBuf, String> {
    let db = current_session().path()?;
    db.parent().map(PathBuf::from).ok_or_else(|| "account directory unknown".to_string())
}

fn get_current_db_path() -> Result<PathBuf, String> {
    let npub = get_current_account()?;
    Ok(account_dir(&npub)?.join("vector.db"))
}

/// Open a connection, riding out a TRANSIENT lock on the file.
///
/// `busy_timeout` governs waits inside a connection that already exists; it
/// cannot help the open itself, and `journal_mode=WAL` needs the lock briefly.
/// A task started under the previous account can still be holding this file for
/// a moment — it resolves the CURRENT account when it takes a connection, so a
/// swap points it here — and failing outright turns that into a failed login or
/// a failed account switch. Bounded: a genuinely stuck holder still surfaces.
fn create_connection(path: &PathBuf) -> Result<rusqlite::Connection, String> {
    const OPEN_RETRIES: u32 = 4;
    let mut last_err = String::new();
    for attempt in 0..OPEN_RETRIES {
        match open_connection(path) {
            Ok(conn) => return Ok(conn),
            Err(e) if e.contains("locked") || e.contains("busy") => {
                last_err = e;
                // One thread on the web: nothing else can release the lock while we wait.
                #[cfg(not(target_arch = "wasm32"))]
                std::thread::sleep(std::time::Duration::from_millis(50 * u64::from(attempt + 1)));
                #[cfg(target_arch = "wasm32")]
                let _ = attempt;
            }
            Err(e) => return Err(e),
        }
    }
    Err(last_err)
}

/// A fresh connection to `path`, for reads that must not go through a session's pool.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn connect_at(path: &std::path::Path) -> Result<rusqlite::Connection, String> {
    create_connection(&path.to_path_buf())
}

/// Set by a web build whose storage never syncs to disk itself (IndexedDB
/// mirroring, memory): SQLite must not ask it to, which IndexedDB refuses, and
/// with no shared memory there is no WAL, only a journal best kept in memory.
#[cfg(target_arch = "wasm32")]
static RELAXED_DURABILITY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(target_arch = "wasm32")]
pub fn set_relaxed_durability(on: bool) {
    RELAXED_DURABILITY.store(on, std::sync::atomic::Ordering::Relaxed);
}

fn durability_pragmas() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    if RELAXED_DURABILITY.load(std::sync::atomic::Ordering::Relaxed) {
        return "PRAGMA journal_mode=MEMORY; PRAGMA synchronous=OFF;";
    }
    "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;"
}

fn open_connection(path: &PathBuf) -> Result<rusqlite::Connection, String> {
    let mut conn = rusqlite::Connection::open(path)
        .map_err(|e| format!("Failed to open database: {}", e))?;

    // busy_timeout FIRST, alone: `journal_mode=WAL` takes a brief exclusive lock,
    // and until the timeout is set it is still 0 — so a connection opened while
    // another is active failed outright ("database is locked") instead of waiting
    // the moment or two the other needed. Every pragma below now waits too.
    conn.execute_batch("PRAGMA busy_timeout=5000;")
        .map_err(|e| format!("Failed to set busy_timeout: {}", e))?;

    // WAL for concurrent reads. cache_size negative = KiB: 16 MiB is a burst's ceiling, so a
    // big transaction never spills mid-write (an idle connection is trimmed, see
    // IDLE_CACHE_BYTES); temp_store=MEMORY keeps GROUP BY / sort scratch off disk.
    conn.execute_batch(&format!(
        "{} PRAGMA foreign_keys=ON; PRAGMA cache_size=-16000; PRAGMA temp_store=MEMORY;",
        durability_pragmas()
    ))
        .map_err(|e| format!("Failed to set pragmas: {}", e))?;
    pack::install(&conn).map_err(|e| format!("Failed to add pack functions: {}", e))?;
    // Room for every hot statement: page loads, unread counts and the persist path together
    // outgrow rusqlite's default of 16, and an evicted statement re-prepares on its next use.
    conn.set_prepared_statement_cache_capacity(64);
    conn.trace_v2(rusqlite::trace::TraceEventCodes::SQLITE_TRACE_PROFILE, Some(|e: rusqlite::trace::TraceEvent<'_>| {
        if let rusqlite::trace::TraceEvent::Profile(stmt, took) = e {
            crate::boot_probe::note_sql(&stmt.sql(), took);
        }
    }))
    .map_err(|e| format!("Failed to trace statements: {e}"))?;
    // A write moves its table's count at once and again as it commits, so a read that copied the
    // rows meanwhile, before the commit showed them, is not kept either.
    let touched = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
    let seen = touched.clone();
    conn.update_hook(Some(move |_: rusqlite::hooks::Action, _: &str, table: &str, _: i64| {
        seen.fetch_or(changes::note(table), std::sync::atomic::Ordering::Relaxed);
    }))
    .map_err(|e| format!("Failed to watch writes: {e}"))?;
    conn.commit_hook(Some(move || {
        changes::committed(touched.swap(0, std::sync::atomic::Ordering::Relaxed));
        false
    }))
    .map_err(|e| format!("Failed to watch commits: {e}"))?;

    // No memory-mapped reads: each pooled connection maps the file on its own, and the system
    // counts the pages every mapping touched once per mapping (nine connections over a 460 MB
    // database: 1.2 GB resident, against 180 MB read through the page cache), for 0.06 ms a page.

    Ok(conn)
}

/// Writes seen to the tables a cache of the session copies, counted as SQLite makes them on any
/// connection, so a copy knows it went stale without each write path telling it.
pub(crate) mod changes {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    pub static SETTINGS: AtomicU64 = AtomicU64::new(0);
    pub static CONTROL_WRAPS: AtomicU64 = AtomicU64::new(0);
    /// A Community's own row, its channels or its writer ledgers.
    pub static COMMUNITY: AtomicU64 = AtomicU64::new(0);
    pub static EPOCH_KEYS: AtomicU64 = AtomicU64::new(0);
    pub static BANS: AtomicU64 = AtomicU64::new(0);

    thread_local! {
        /// The settings row (or Community, for its Control wraps) this thread's write names while
        /// a helper writes it, and those written by this thread since its last commit.
        static NAMED: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
        static PENDING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// Each settings row's own count, for writes that name their row.
    static KEY_GENS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, u64>>> = std::sync::LazyLock::new(Default::default);

    pub fn key_gen(key: &str) -> u64 {
        KEY_GENS.lock().unwrap_or_else(|e| e.into_inner()).get(key).copied().unwrap_or(0)
    }

    fn bump_key(key: &str) {
        *KEY_GENS.lock().unwrap_or_else(|e| e.into_inner()).entry(key.to_string()).or_default() += 1;
    }

    /// `write` changes the settings row `key` alone: only that row's copy is dropped. Counted as
    /// it writes and again as it commits, so a read meanwhile isn't kept.
    pub fn writing_setting<T>(key: &str, write: impl FnOnce() -> T) -> T {
        NAMED.with(|n| *n.borrow_mut() = Some(key.to_string()));
        let out = write();
        NAMED.with(|n| *n.borrow_mut() = None);
        out
    }

    /// `write` changes the Control wraps of this Community alone.
    pub fn writing_control_wraps<T>(community_id: &str, write: impl FnOnce() -> T) -> T {
        writing_setting(&control_wraps_of(community_id), write)
    }

    /// What [`KEY_GENS`] counts a Community's Control wraps under: no settings key starts so.
    pub fn control_wraps_of(community_id: &str) -> String {
        format!("\0wraps:{community_id}")
    }

    /// Counts a write to `table`; the bit it names, for the commit to count again.
    pub(super) fn note(table: &str) -> u8 {
        if matches!(table, "settings" | "community_control_wraps") {
            if let Some(key) = NAMED.with(|n| n.borrow().clone()).filter(|k| k.starts_with('\0') != (table == "settings")) {
                bump_key(&key);
                PENDING.with(|p| p.borrow_mut().push(key));
                return 0;
            }
        }
        match table {
            "settings" => {
                SETTINGS.fetch_add(1, Relaxed);
                1
            }
            "community_control_wraps" => {
                CONTROL_WRAPS.fetch_add(1, Relaxed);
                2
            }
            "communities" | "community_channels" | "community_writers" => {
                COMMUNITY.fetch_add(1, Relaxed);
                4
            }
            "community_epoch_keys" => {
                EPOCH_KEYS.fetch_add(1, Relaxed);
                8
            }
            "community_bans" => {
                BANS.fetch_add(1, Relaxed);
                16
            }
            _ => 0,
        }
    }

    pub(super) fn committed(tables: u8) {
        for key in PENDING.with(|p| std::mem::take(&mut *p.borrow_mut())) {
            bump_key(&key);
        }
        if tables & 1 != 0 {
            SETTINGS.fetch_add(1, Relaxed);
        }
        if tables & 2 != 0 {
            CONTROL_WRAPS.fetch_add(1, Relaxed);
        }
        if tables & 4 != 0 {
            COMMUNITY.fetch_add(1, Relaxed);
        }
        if tables & 8 != 0 {
            EPOCH_KEYS.fetch_add(1, Relaxed);
        }
        if tables & 16 != 0 {
            BANS.fetch_add(1, Relaxed);
        }
    }

    /// A copy of reads from one table, kept while nothing has written to it.
    pub struct Copy<K, V> {
        inner: std::sync::Mutex<(u64, std::collections::HashMap<K, (u64, V)>)>,
    }

    impl<K, V> Default for Copy<K, V> {
        fn default() -> Self {
            Self { inner: std::sync::Mutex::new((u64::MAX, std::collections::HashMap::new())) }
        }
    }

    impl<K: std::hash::Hash + Eq, V: Clone> Copy<K, V> {
        /// The value for `key`, read once and kept until `counter` moves.
        pub fn get(&self, counter: &AtomicU64, key: K, read: impl FnOnce() -> Result<V, String>) -> Result<V, String> {
            self.get_until(counter, || 0, key, read)
        }

        /// [`Self::get`], dropping this one value when `own` moves as well.
        pub fn get_until(&self, counter: &AtomicU64, own: impl Fn() -> u64, key: K, read: impl FnOnce() -> Result<V, String>) -> Result<V, String> {
            self.fetch(counter, own, key, read, |_| true)
        }

        /// [`Self::get`], keeping only a value `keep` allows.
        pub fn get_if(&self, counter: &AtomicU64, key: K, read: impl FnOnce() -> Result<V, String>, keep: impl FnOnce(&V) -> bool) -> Result<V, String> {
            self.fetch(counter, || 0, key, read, keep)
        }

        fn fetch(&self, counter: &AtomicU64, own: impl Fn() -> u64, key: K, read: impl FnOnce() -> Result<V, String>, keep: impl FnOnce(&V) -> bool) -> Result<V, String> {
            let (at, mine) = (counter.load(Relaxed), own());
            {
                let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                if g.0 != at {
                    *g = (at, std::collections::HashMap::new());
                }
                if let Some((_, v)) = g.1.get(&key).filter(|(then, _)| *then == mine) {
                    return Ok(v.clone());
                }
            }
            let v = read()?;
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            // A write that landed while it was read leaves it uncopied.
            if g.0 == at && counter.load(Relaxed) == at && own() == mine && keep(&v) {
                g.1.insert(key, (mine, v.clone()));
            }
            Ok(v)
        }
    }
}

/// Get a READ connection (headless-safe — no AppHandle).
#[track_caller]
pub fn get_db_connection_guard_static() -> Result<ConnectionGuard, String> {
    let asked = web_time::Instant::now();
    let conn = current_session().acquire_read();
    crate::boot_probe::note_db(&crate::boot_probe::DB_READS, asked);
    conn
}

/// Process-wide serialization lock for tests that install into the global DB pool.
/// Any test calling `init_database` must hold this for its whole body — otherwise
/// concurrent inits race on the shared account/data-dir state and clobber each other.
/// One shared guard across every module (community, ...) so cross-module test
/// parallelism can't collide.
#[cfg(test)]
pub(crate) static DB_TEST_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Get the WRITE connection (headless-safe — no AppHandle).
#[track_caller]
pub fn get_write_connection_guard_static() -> Result<WriteConnectionGuard, String> {
    let asked = web_time::Instant::now();
    let conn = current_session().acquire_write();
    crate::boot_probe::note_db(&crate::boot_probe::DB_WRITES, asked);
    conn
}

// ============================================================================
// Downgrade guard
// ============================================================================

/// Where each build stamps its version after successfully opening an account.
const LAST_APP_VERSION_KEY: &str = "last_app_version";

/// A newer Vector already opened this account's database.
///
/// Vector has no downgrade path: older builds neither recognise nor preserve
/// newer schema, and the corruption that follows is silent until the user opens
/// the wrong chat.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DowngradeBlock {
    /// Migration high-water mark found in the account's DB.
    pub db_schema: u32,
    /// Highest migration this build can apply.
    pub supported_schema: u32,
    /// App version that last opened it, when one was stamped.
    pub last_app_version: Option<String>,
}

impl std::fmt::Display for DowngradeBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "This account was last opened by a newer version of Vector")?;
        if let Some(version) = &self.last_app_version {
            write!(f, " ({version})")?;
        }
        write!(
            f,
            ". Its database is at schema {} and this build only understands {}. \
             Opening it would corrupt your messages, so Vector has stopped. \
             Reinstall the newer version to continue.",
            self.db_schema, self.supported_schema
        )
    }
}

/// The check itself, against an already-open connection.
fn downgrade_block(conn: &rusqlite::Connection) -> Option<DowngradeBlock> {
    let db_schema = schema::applied_migration_high_water(conn);
    if db_schema <= schema::HIGHEST_MIGRATION_ID {
        return None;
    }
    Some(DowngradeBlock {
        db_schema,
        supported_schema: schema::HIGHEST_MIGRATION_ID,
        last_app_version: conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                rusqlite::params![LAST_APP_VERSION_KEY],
                |row| row.get::<_, String>(0),
            )
            .ok(),
    })
}

/// Whether this account's DB was written by a newer Vector.
///
/// Read-only and side-effect free, so a host can call it before
/// [`init_database`] and put a real dialog in front of the user rather than
/// surfacing a failed boot.
pub fn inspect_downgrade(npub: &str) -> Result<Option<DowngradeBlock>, String> {
    let db_path = account_dir(npub)?.join("vector.db");
    // Never create the file just to inspect it.
    #[cfg(target_arch = "wasm32")]
    let exists = webfs::db_exists(&db_path);
    #[cfg(not(target_arch = "wasm32"))]
    let exists = db_path.exists();
    if !exists {
        return Ok(None);
    }
    let conn = create_connection(&db_path)?;
    Ok(downgrade_block(&conn))
}

// ============================================================================
// Database Initialization
// ============================================================================

/// Initialize the database for a given account (creates tables if needed).
pub fn init_database(npub: &str) -> Result<(), String> {
    let profile_dir = account_dir(npub)?;

    #[cfg(not(target_arch = "wasm32"))]
    if !profile_dir.exists() {
        std::fs::create_dir_all(&profile_dir)
            .map_err(|e| format!("Failed to create profile directory: {}", e))?;
    }
    #[cfg(target_arch = "wasm32")]
    webfs::register_account(get_app_data_dir()?, npub)?;

    let db_path = profile_dir.join("vector.db");
    // Opening the live account again (a login does) would only close its connections for new ones.
    // Its network settings are still read again: a stricter saved one must take hold.
    let live = current_session();
    if live.is_open_at(&db_path) {
        crate::transport::prefs::hydrate(&live, &db_path);
        return Ok(());
    }
    drop(live);
    let mut conn = create_connection(&db_path)?;

    // Migrations are boot-time, one-shot work: if another connection holds the
    // write lock (a straggling task from the previous session, a slow host),
    // waiting longer is strictly better than failing account init. The 5s
    // default is tuned for steady-state queries, not this.
    conn.execute_batch("PRAGMA busy_timeout=30000;")
        .map_err(|e| format!("Failed to set migration busy_timeout: {}", e))?;

    // Before ANY write. SQL_SCHEMA is all CREATE TABLE IF NOT EXISTS, so an
    // older build would resurrect tables newer migrations dropped and then
    // start writing rows against a schema it cannot see.
    if let Some(block) = downgrade_block(&conn) {
        return Err(block.to_string());
    }

    // No tables yet is a new account. One from before Keep Media was a choice kept every
    // download, so it goes on keeping media and its old downloads move in.
    let fresh = conn
        .query_row("SELECT 1 FROM sqlite_master WHERE type='table' AND name='settings'", [], |_| Ok(()))
        .is_err();

    // Until the statistics below are in too.
    let upgrading = (!fresh && schema::applied_migration_high_water(&conn) < schema::HIGHEST_MIGRATION_ID).then(upgrade::begin);

    conn.execute_batch(schema::SQL_SCHEMA)
        .map_err(|e| format!("Failed to create schema: {}", e))?;

    // Run migrations
    schema::run_migrations(&mut conn)?;

    let _ = conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('keep_media', ?1)",
        [if fresh { "false" } else { "true" }],
    );

    // Stamped after migrations, so it names the build whose schema is now on
    // disk. A blocked build never reaches here, so this only ever records a
    // version that could actually read what it wrote.
    if let Some(version) = APP_VERSION.get() {
        let _ = conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            rusqlite::params![LAST_APP_VERSION_KEY, version],
        );
    }

    // SQLite's prescribed open-time step for long-lived connections: analyze every table that needs
    // it (missing stats, or grown/shrunk 10x), bounded by a temporary analysis_limit so it stays
    // fast. The 0x10000 bit forces checking all tables since a fresh connection has no query history;
    // this also satisfies the "run optimize after CREATE INDEX" guidance for the migrations above.
    let _ = conn.execute_batch("PRAGMA optimize=0x10002;");
    drop(upgrading);

    // Seed the in-session delete-tombstone set from this account's durable rows,
    // so ingest keeps refusing deleted messages across restarts (the swap's
    // session bump cleared the set; a fresh boot starts empty).
    {
        let mut stmt = conn.prepare("SELECT unpack(event_id) FROM deleted_messages")
            .map_err(|e| format!("tombstone seed prepare: {}", e))?;
        let ids = stmt.query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| format!("tombstone seed query: {}", e))?
            .filter_map(|r| r.ok());
        crate::state::seed_message_tombstones(ids);
    }

    // MLS is fully removed. Migration 41 drops the relational tables, but the OpenMLS/MDK
    // crypto store lived in a SEPARATE per-account file (`<account>/mls/`) that no migration
    // can reach. Purge it here: it's dead weight (can run to hundreds of MB) and, worse,
    // stale MLS private key material lingering for a feature that no longer exists. Best-effort
    // and idempotent — a cleanup failure must never block account init.
    let mls_dir = profile_dir.join("mls");
    if mls_dir.exists() {
        match std::fs::remove_dir_all(&mls_dir) {
            Ok(()) => crate::log_info!("[db] purged orphaned MLS store for account"),
            Err(e) => crate::log_warn!("[db] could not purge orphaned MLS store: {}", e),
        }
    }

    // Install a NEW session before opening anything: guards still outstanding
    // against the previous one return their connections there, and that pool
    // closes with it. Nothing from the old account can reach the new pool.
    //
    // A session already pointed at this database, or not yet pointed at one at
    // all, is THIS account's — bind it and keep what it holds (see `rebound`).
    // Only a session belonging to a different account starts over.
    let session = {
        let next = {
            let current = CURRENT_SESSION.read().unwrap_or_else(|e| e.into_inner());
            match current.db_path.as_deref() {
                Some(p) if p != db_path => Session::bound(db_path.clone()),
                _ => {
                    if current.db_path.is_none() {
                        track_session_at(&current, &db_path);
                    }
                    current.rebound(db_path.clone())
                }
            }
        };
        install(next.clone());
        next
    };

    // Pre-warm readers, opened outside the pool's lock and only up to its cap: the session
    // is live already, and a read may have opened one meanwhile.
    let warm: Vec<_> = (0..4).filter_map(|_| create_connection(&db_path).ok()).collect();
    {
        let mut pool = session.read_pool.lock().unwrap_or_else(|e| e.into_inner());
        for c in warm {
            if pool.len() + session.readers_out.load(std::sync::atomic::Ordering::Relaxed) < MAX_READERS {
                pool.push(c);
            }
        }
        session.reader_free.notify_all();
    }

    // Set write connection
    let writer = create_connection(&db_path)?;
    #[cfg(test)]
    pack::guard(&writer).map_err(|e| format!("pack guard: {e}"))?;
    install_writer(&session, writer);

    // Straight from `db_path` into `session`: switch_account opens the database before it
    // marks the account current, and the task may be bound to the previous session.
    crate::transport::prefs::hydrate(&session, &db_path);
    if let Ok(conn) = create_connection(&db_path) {
        crate::media::store::load_index(&session, &conn);
    }

    // Read the notification preferences now: every badge recount resolves every
    // chat against them, so a lazy first read would land a SQLite round trip on
    // that path with the chat state lock held.
    crate::notify::warm();

    crate::profile::sync::wake_processor();
    Ok(())
}

/// Drop this account's database resources.
///
/// Installing a fresh session IS the teardown: the previous one is released,
/// and its connections close once the last outstanding guard returns. A guard
/// still in flight keeps serving the account it began under.
pub fn close_database() {
    replace_session();
}

/// Run plain `PRAGMA optimize` on the live write connection — the periodic top-up SQLite recommends
/// for long-lived connections (the heavy lifting is the `optimize=0x10002` at connection open).
/// Best-effort and cheap: re-analyzes only tables whose stats the planner used and that changed
/// materially since the last run.
pub fn optimize_database() {
    let session = current_session();
    let guard = session.write_conn.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(conn) = guard.as_ref() {
        let _ = conn.execute_batch("PRAGMA optimize;");
    }
}

/// Get all available accounts (npub directories in app data).
pub fn get_accounts() -> Result<Vec<String>, String> {
    let app_data = get_app_data_dir()?;
    #[cfg(target_arch = "wasm32")]
    return Ok(list_account_npubs_in(app_data)
        .into_iter()
        .filter(|npub| webfs::db_exists(&app_data.join(npub).join("vector.db")))
        .collect());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut accounts = Vec::new();

        if let Ok(entries) = std::fs::read_dir(app_data) {
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("npub1") {
                        // Check if vector.db exists
                        if entry.path().join("vector.db").exists() {
                            accounts.push(name);
                        }
                    }
                }
            }
        }

        Ok(accounts)
    }
}

/// Get the profile directory path for a given npub.
pub fn get_profile_directory(npub: &str) -> Result<PathBuf, String> {
    if !npub.starts_with("npub1") {
        return Err(format!("Invalid npub format: {}", npub));
    }
    let dir = account_dir(npub)?;
    #[cfg(not(target_arch = "wasm32"))]
    if !dir.exists() {
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create profile directory: {}", e))?;
    }
    Ok(dir)
}

/// Get database path for a given npub.
pub fn get_database_path(npub: &str) -> Result<PathBuf, String> {
    Ok(get_profile_directory(npub)?.join("vector.db"))
}

// ============================================================================
// ID Caches
// ============================================================================

/// Clear every id cache on account switch. Row ids are PER-ACCOUNT (each account
/// has its own DB + id sequence), so a stale entry after a swap points into the
/// wrong DB: writes FK-fail silently and reads hit the wrong row. The caches live
/// in `id_cache`; this is the public entry the swap path + callers already use.
pub fn clear_id_caches() {
    id_cache::clear_id_caches();
    community::clear_banlist_cache();
    community::clear_channel_community_cache();
}

// ============================================================================
// System Event Types
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SystemEventType {
    MemberLeft = 0,
    MemberJoined = 1,
    MemberRemoved = 2,
    WallpaperChanged = 3,
}

impl SystemEventType {
    pub fn display_message(&self, display_name: &str) -> String {
        match self {
            SystemEventType::MemberLeft => format!("{} has left", display_name),
            SystemEventType::MemberJoined => format!("{} has joined", display_name),
            SystemEventType::MemberRemoved => format!("{} was removed", display_name),
            SystemEventType::WallpaperChanged => format!("{} changed the wallpaper", display_name),
        }
    }

    pub fn as_u8(&self) -> u8 { *self as u8 }
}

#[cfg(test)]
mod pool_generation_tests {
    use super::*;

    /// Build a minimal in-memory SQLite connection — just enough to drop
    /// a connection through the guard machinery. We don't run schema or
    /// migrations because we only care about the guard's Drop pathway.
    fn fake_conn() -> rusqlite::Connection {
        rusqlite::Connection::open_in_memory().unwrap()
    }

    #[test]
    fn a_new_session_wakes_the_idle_profile_processor() {
        let _guard = DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let wakes = || crate::profile::sync::SESSION_WAKES.load(std::sync::atomic::Ordering::SeqCst);
        let before = wakes();
        close_database();
        assert!(
            wakes() > before,
            "a session going live must wake the processor, or queued profiles wait for its next timer"
        );
    }

    #[test]
    fn close_database_installs_a_fresh_session() {
        // The guard is the POINT here, not boilerplate: `close_database`
        // replaces the process-global session, so running unguarded yanks the
        // database out from under whichever test is mid-query.
        let _guard = DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let before = current_session();
        close_database();
        let after = current_session();
        assert!(
            !Arc::ptr_eq(&before, &after),
            "close_database must install a NEW session — the old one is what in-flight guards return to"
        );
    }

    #[test]
    fn a_guard_returns_its_connection_to_its_own_session() {
        let session = Session::empty();
        drop(ConnectionGuard::new(fake_conn(), session.clone(), true));
        assert_eq!(session.read_pool.lock().unwrap().len(), 1, "the connection goes home");
    }

    #[test]
    fn the_burst_reuses_the_reader_it_just_returned() {
        let session = Session::empty();
        let a = ConnectionGuard::new(fake_conn(), session.clone(), true);
        let b = ConnectionGuard::new(fake_conn(), session.clone(), true);
        // SAFETY: only compared, never dereferenced.
        let b_handle = unsafe { b.handle() } as usize;
        drop(a);
        drop(b);
        let next = session.acquire_read().unwrap();
        assert_eq!(unsafe { next.handle() } as usize, b_handle, "most recently used first, so the oldest can age out");
    }

    fn writer_session(dir: &tempfile::TempDir) -> Arc<Session> {
        let path = dir.path().join("vector.db");
        drop(open_connection(&path).unwrap());
        Session::bound(path)
    }

    #[tokio::test]
    async fn retiring_an_account_closes_every_session_and_waits_for_guards() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let older = Session::bound(dir.path().join("vector.db"));
        let before_binding = Session::empty();
        track_session_at(&before_binding, &dir.path().join("vector.db"));
        drop(older.acquire_read().unwrap());
        drop(older.acquire_write().unwrap());
        let readers: Vec<_> = (0..=MAX_READERS).map(|_| session.acquire_read().unwrap()).collect();
        let writer = session.acquire_write().unwrap();

        let path = dir.path().join("vector.db");
        let retire = retire_account_databases(&path);
        let release = async {
            tokio::task::yield_now().await;
            assert!(session.acquire_read().is_err());
            assert!(session.acquire_write().is_err());
            assert!(older.acquire_read().is_err());
            assert!(before_binding.acquire_read().is_err());
            assert!(older.read_pool.lock().unwrap().is_empty());
            assert!(older.write_conn.lock().unwrap().is_none());
            drop(readers);
            drop(writer);
        };
        let (result, ()) = tokio::join!(retire, release);
        result.unwrap();
        assert!(session.read_pool.lock().unwrap().is_empty());
        assert!(session.write_conn.lock().unwrap().is_none());
        std::fs::remove_dir_all(dir.path()).unwrap();
        assert!(session.acquire_read().is_err());
    }

    fn handle_of(w: &WriteConnectionGuard) -> usize {
        // SAFETY: only compared, never dereferenced.
        unsafe { w.handle() as usize }
    }

    #[test]
    fn a_write_waits_for_the_writer_instead_of_opening_another() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let first = session.acquire_write().unwrap();
        let held = handle_of(&first);
        let s2 = session.clone();
        let waiter = std::thread::spawn(move || {
            let t = web_time::Instant::now();
            let w = s2.acquire_write().unwrap();
            (handle_of(&w), t.elapsed())
        });
        std::thread::sleep(std::time::Duration::from_millis(60));
        drop(first);
        let (got, waited) = waiter.join().unwrap();
        assert_eq!(got, held, "the same writer, handed over");
        assert!(waited < WRITER_WAIT, "woken by the return, not the timeout: {waited:?}");
    }

    #[test]
    fn a_first_write_with_nothing_out_opens_at_once() {
        let dir = tempfile::tempdir().unwrap();
        // Creating the database syncs a new file, which a busy disk can stretch past the bound.
        let session = writer_session(&dir);
        let t = web_time::Instant::now();
        let _w = session.acquire_write().unwrap();
        assert!(t.elapsed() < WRITER_WAIT / 2, "{:?}", t.elapsed());
    }

    #[test]
    fn a_write_waiting_at_login_wakes_when_the_writer_is_installed() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let early = session.acquire_write().unwrap();
        let s2 = session.clone();
        let waiter = std::thread::spawn(move || {
            let t = web_time::Instant::now();
            let w = s2.acquire_write().unwrap();
            (handle_of(&w), t.elapsed())
        });
        std::thread::sleep(std::time::Duration::from_millis(40));
        let installed = open_connection(&dir.path().join("vector.db")).unwrap();
        // SAFETY: only compared, never dereferenced.
        let installed_handle = unsafe { installed.handle() } as usize;
        install_writer(&session, installed);
        let (got, waited) = waiter.join().unwrap();
        assert_eq!(got, installed_handle);
        assert!(waited < WRITER_WAIT, "woken by the install: {waited:?}");
        drop(early);
    }

    #[test]
    fn the_pool_stops_at_its_cap_and_a_read_waits_for_one_back() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let s2 = session.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            let held: Vec<_> = (0..MAX_READERS).map(|_| s2.acquire_read().unwrap()).collect();
            // SAFETY: only compared, never dereferenced.
            tx.send(held.iter().map(|g| unsafe { g.handle() } as usize).collect::<Vec<_>>()).unwrap();
            wait.recv().unwrap();
            drop(held);
        });
        let held = rx.recv().unwrap();
        let s3 = session.clone();
        let reader = std::thread::spawn(move || {
            let t = web_time::Instant::now();
            let r = s3.acquire_read().unwrap();
            (unsafe { r.handle() } as usize, t.elapsed())
        });
        std::thread::sleep(std::time::Duration::from_millis(5));
        go.send(()).unwrap();
        holder.join().unwrap();
        let (got, waited) = reader.join().unwrap();
        assert!(held.contains(&got), "one of the pool's own, not a new connection");
        assert!(waited < READER_WAIT, "woken by the return: {waited:?}");
        assert_eq!(session.read_pool.lock().unwrap().len(), MAX_READERS, "the pool never grew past its cap");
        assert_eq!(session.readers_out.load(std::sync::atomic::Ordering::Relaxed), 0, "every reader counted home");
    }

    /// Not a check: many threads reading a large database at once, as a catch-up does.
    /// `cargo nextest run -p vector-core read_storm --run-ignored only --no-capture`
    #[test]
    #[ignore]
    #[cfg(unix)]
    fn read_storm() {
        use std::sync::atomic::Ordering::Relaxed;
        let dir = tempfile::tempdir().unwrap();
        let session = Session::bound(dir.path().join("storm.db"));
        {
            let w = session.acquire_write().unwrap();
            w.execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY, chat INTEGER, body BLOB); CREATE INDEX t_chat ON t(chat);").unwrap();
            w.execute_batch("BEGIN").unwrap();
            let body = vec![7u8; 2048];
            for i in 0..120_000i64 {
                w.execute("INSERT INTO t(chat, body) VALUES (?1, ?2)", rusqlite::params![i % 1000, body]).unwrap();
            }
            w.execute_batch("COMMIT").unwrap();
        }
        fn usage() -> (f64, f64, i64, i64) {
            let mut u: libc::rusage = unsafe { std::mem::zeroed() };
            unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
            let t = |v: libc::timeval| v.tv_sec as f64 + v.tv_usec as f64 / 1e6;
            (t(u.ru_utime), t(u.ru_stime), u.ru_minflt as i64, (u.ru_nvcsw + u.ru_nivcsw) as i64)
        }
        let (p0, t0) = (crate::boot_probe::DB_PASSING_READS.load(Relaxed), crate::boot_probe::DB_TRIMS.load(Relaxed));
        let (u0, s0, f0, c0) = usage();
        let started = std::time::Instant::now();
        let threads: Vec<_> = (0..32)
            .map(|k| {
                let s = session.clone();
                std::thread::spawn(move || {
                    for i in 0..400i64 {
                        let r = s.acquire_read().unwrap();
                        let _: i64 = r.query_row("SELECT sum(length(body)) FROM t WHERE chat = ?1", [(i * 37 + k) % 1000], |row| row.get(0)).unwrap();
                        if i % 8 == 0 {
                            let w = s.acquire_write().unwrap();
                            w.execute("UPDATE t SET chat = chat WHERE id = ?1", [i * 32 + k]).unwrap();
                        }
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let (u1, s1, f1, c1) = usage();
        println!(
            "storm: {:?} user {:.2}s sys {:.2}s faults {} switches {} passing reads {} trims {}",
            started.elapsed(), u1 - u0, s1 - s0, f1 - f0, c1 - c0,
            crate::boot_probe::DB_PASSING_READS.load(Relaxed) - p0,
            crate::boot_probe::DB_TRIMS.load(Relaxed) - t0,
        );
    }

    #[test]
    fn a_nested_read_never_waits_and_its_passing_connection_closes() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let held: Vec<_> = (0..MAX_READERS).map(|_| session.acquire_read().unwrap()).collect();
        let t = web_time::Instant::now();
        let passing = session.acquire_read().unwrap();
        assert!(t.elapsed() < READER_WAIT / 2, "{:?}", t.elapsed());
        drop(passing);
        drop(held);
        assert_eq!(session.read_pool.lock().unwrap().len(), MAX_READERS, "the passing one closed instead of joining");
        assert_eq!(session.readers_out.load(std::sync::atomic::Ordering::Relaxed), 0, "every reader counted home");
    }

    #[test]
    fn a_read_kept_waiting_past_the_bound_opens_a_passing_connection() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let s2 = session.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            let held: Vec<_> = (0..MAX_READERS).map(|_| s2.acquire_read().unwrap()).collect();
            tx.send(()).unwrap();
            wait.recv().unwrap();
            drop(held);
        });
        rx.recv().unwrap();
        let t = web_time::Instant::now();
        let r = session.acquire_read().unwrap();
        assert!(t.elapsed() >= READER_WAIT, "{:?}", t.elapsed());
        drop(r);
        go.send(()).unwrap();
        holder.join().unwrap();
        assert_eq!(session.read_pool.lock().unwrap().len(), MAX_READERS);
    }

    #[test]
    fn the_ui_thread_never_waits_on_a_full_pool() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let s2 = session.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            let r: Vec<_> = (0..MAX_READERS).map(|_| s2.acquire_read().unwrap()).collect();
            let w = s2.acquire_write().unwrap();
            tx.send(()).unwrap();
            wait.recv().unwrap();
            drop((r, w));
        });
        rx.recv().unwrap();
        let ui = std::thread::spawn(move || {
            never_wait_on_this_thread();
            let t = web_time::Instant::now();
            let r = session.acquire_read().unwrap();
            let w = session.acquire_write().unwrap();
            drop((r, w));
            t.elapsed()
        });
        let took = ui.join().unwrap();
        go.send(()).unwrap();
        holder.join().unwrap();
        assert!(took < READER_WAIT / 2, "{took:?}");
    }

    #[test]
    fn a_failed_open_gives_its_place_back() {
        let dir = tempfile::tempdir().unwrap();
        let session = Session::bound(dir.path().join("missing").join("vector.db"));
        assert!(session.acquire_read().is_err());
        assert!(session.acquire_write().is_err());
        assert_eq!(session.readers_out.load(std::sync::atomic::Ordering::Relaxed), 0);
        assert_eq!(session.writers_out.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    #[test]
    fn a_nested_write_never_waits_on_itself() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let outer = session.acquire_write().unwrap();
        let t = web_time::Instant::now();
        let inner = session.acquire_write().unwrap();
        assert!(t.elapsed() < WRITER_WAIT / 2, "{:?}", t.elapsed());
        assert_ne!(handle_of(&inner), handle_of(&outer));
    }

    #[test]
    fn a_writer_held_past_the_wait_lets_another_write_open_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let session = writer_session(&dir);
        let first = session.acquire_write().unwrap();
        let held = handle_of(&first);
        let s2 = session.clone();
        let waiter = std::thread::spawn(move || {
            let t = web_time::Instant::now();
            let w = s2.acquire_write().unwrap();
            (handle_of(&w), t.elapsed())
        });
        let (got, waited) = waiter.join().unwrap();
        assert_ne!(got, held);
        assert!(waited >= WRITER_WAIT, "{waited:?}");
        drop(first);
    }

    /// A real file database: an in-memory one's pages ARE its storage and never trim.
    fn file_conn(dir: &tempfile::TempDir) -> rusqlite::Connection {
        let conn = open_connection(&dir.path().join("vector.db")).unwrap();
        conn.execute_batch("CREATE TABLE IF NOT EXISTS t(k BLOB PRIMARY KEY, v BLOB);").unwrap();
        conn
    }

    /// One transaction of ~6 MiB: past the idle cap, inside `cache_size`.
    const BURST: &str = "BEGIN; WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000) \
                         INSERT INTO t SELECT randomblob(16), randomblob(3000) FROM n; COMMIT;";

    #[test]
    fn the_writer_keeps_a_small_cache_warm_and_hands_back_a_burst() {
        // One page cache per process: a parallel trim or close would empty this test's.
        let _guard = DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let session = Session::empty();
        let parked = |s: &Arc<Session>| s.write_conn.lock().unwrap().as_ref().map(page_cache_bytes).unwrap();

        let w = WriteConnectionGuard::new(file_conn(&dir), session.clone());
        w.execute("INSERT INTO t VALUES (randomblob(16), randomblob(100))", []).unwrap();
        let small = page_cache_bytes(&w);
        assert!(small > 0);
        drop(w);
        assert_eq!(parked(&session), small, "everyday use stays warm");

        let w = WriteConnectionGuard::new(session.write_conn.lock().unwrap().take().unwrap(), session.clone());
        w.execute_batch(BURST).unwrap();
        assert!(page_cache_bytes(&w) > IDLE_CACHE_BYTES, "the burst had its headroom");
        drop(w);
        assert!(parked(&session) < IDLE_CACHE_BYTES);
    }

    #[test]
    fn a_reader_hands_back_a_burst_when_it_goes_idle() {
        let _guard = DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let session = Session::empty();
        file_conn(&dir).execute_batch(BURST).unwrap();

        let r = ConnectionGuard::new(file_conn(&dir), session.clone(), true);
        // Unmapped, so every page it scans lands in its own cache.
        r.execute_batch("PRAGMA mmap_size=0;").unwrap();
        let _: i64 = r.query_row("SELECT sum(length(v)) FROM t", [], |row| row.get(0)).unwrap();
        assert!(page_cache_bytes(&r) > IDLE_CACHE_BYTES);
        drop(r);
        assert!(page_cache_bytes(&session.read_pool.lock().unwrap()[0]) < IDLE_CACHE_BYTES);
    }

    #[test]
    fn a_guard_outstanding_across_a_swap_returns_to_the_session_it_came_from() {
        // The property that replaced the generation counter, and a stronger
        // one: the old design could only assert a stale connection did NOT
        // pollute the new pool. Holding the Arc says where it actually went,
        // so account A's connection is unreachable from account B by
        // construction rather than by a comparison someone has to remember.
        let old = Session::empty();
        let new_session = Session::empty();

        let guard = ConnectionGuard::new(fake_conn(), old.clone(), true);
        // ...the account switches while the guard is still in flight...
        drop(guard);

        assert_eq!(old.read_pool.lock().unwrap().len(), 1, "returned to the session it was taken from");
        assert_eq!(new_session.read_pool.lock().unwrap().len(), 0, "never reachable from the new account");
    }

    #[test]
    fn a_pool_miss_after_a_swap_opens_the_sessions_own_database() {
        // The other half of the guarantee. Returning a connection was already
        // safe; ACQUIRING one was not, because a miss resolved the ambient
        // account and could open the incoming account's file into the outgoing
        // account's pool. A bound session never asks what is current.
        let dir = tempfile::tempdir().unwrap();
        let path_a = dir.path().join("a.db");
        let path_b = dir.path().join("b.db");

        let session_a = Session::bound(path_a.clone());
        let _unrelated = Session::bound(path_b.clone());

        // A task still holding A misses A's (empty) pool and opens a connection.
        let guard = session_a.acquire_read().expect("acquire against the held session");
        // Compare by filename: macOS reports the /private-resolved path.
        let opened = guard.path().expect("a file-backed connection").to_string();
        assert!(
            opened.ends_with("a.db") && !opened.ends_with("b.db"),
            "a miss opens the session's OWN database, never the incoming account's (opened {opened})"
        );
        assert!(!Arc::ptr_eq(&session_a, &current_session()), "the live session really did move on");
    }

    /// Run `fut` bound to `session`, exactly as `spawn_bound` would.
    ///
    /// These tests never install their throwaway sessions globally. They used
    /// to, and every other test in the binary reads chats, caches and keys
    /// through the live session — so one of these swapping it mid-run pulled
    /// them out from under whatever was executing in parallel. Binding proves
    /// the same property without a global write.
    async fn bound_to<F: std::future::Future>(session: Arc<Session>, fut: F) -> F::Output {
        TASK_SESSION.scope(session, fut).await
    }

    /// Every task that touches per-account state must be bound to an account.
    ///
    /// The worklist is empty: every spawn in this crate either binds or says on
    /// the line why it owns no account state. See [`crate::spawn_audit`].
    #[test]
    fn per_account_tasks_are_spawned_bound_to_their_account() {
        crate::spawn_audit::assert_all_spawns_bound(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), &[]);
    }

    #[tokio::test]
    async fn a_bound_task_keeps_its_account_across_a_swap() {
        // What the std::sync::Arc<crate::db::Session> checks were approximating by hand: the task
        // began under account A, so its work resolves to A however many awaits
        // it spans and whoever logs in meanwhile. No check, nothing to forget.
        // The live session stands in for whoever logged in next.
        let dir = tempfile::tempdir().unwrap();
        let a = Session::bound(dir.path().join("a.db"));

        let seen = bound_to(a.clone(), async {
            crate::rt::yield_now().await;
            current_session()
        })
        .await;

        assert!(Arc::ptr_eq(&seen, &a), "the task still sees the account it started under");
        assert!(!Arc::ptr_eq(&seen, &current_session()), "the live account is not reachable from it");
    }

    #[tokio::test]
    async fn a_bound_tasks_chat_writes_cannot_reach_the_new_account() {
        // The bug this closes, in the form it actually took: a task holding a
        // chat id from account A finishes after the swap and inserts it into
        // whatever STATE it finds. The group chats that appeared in a freshly
        // created account arrived exactly this way.
        use crate::chat::{Chat, ChatType};
        let dir = tempfile::tempdir().unwrap();
        let a = Session::bound(dir.path().join("a.db"));
        let live_before = current_session().chat_state().lock().await.chats.len();

        bound_to(a.clone(), async {
            crate::rt::yield_now().await;
            crate::state::STATE.lock().await.chats.push(Chat::new("a-chat".into(), ChatType::DirectMessage, Vec::new()));
        })
        .await;

        assert_eq!(
            a.chat_state().lock().await.chats.len(),
            1,
            "it landed in the state of the account the task began under"
        );
        assert_eq!(
            current_session().chat_state().lock().await.chats.len(),
            live_before,
            "and nothing reached the account on screen"
        );
    }

    #[tokio::test]
    async fn a_bound_task_cannot_publish_through_the_new_accounts_client() {
        // The client carries the signer, so reaching the wrong one means
        // publishing account A's payload under account B's identity. A bound
        // task reaches the client it started with, which the swap has already
        // shut down — its send fails instead of succeeding as the wrong person.
        use nostr_sdk::prelude::*;
        let dir = tempfile::tempdir().unwrap();
        let a = Session::bound(dir.path().join("a.db"));
        let a_identity = Keys::generate().public_key();

        let seen = bound_to(a.clone(), async move {
            crate::state::set_my_public_key(a_identity);
            crate::rt::yield_now().await;
            crate::state::my_public_key()
        })
        .await;

        assert_eq!(seen, Some(a_identity), "the task signs as the account it began under");
        assert_ne!(crate::state::my_public_key(), Some(a_identity), "and the live account is someone else");
    }

    #[test]
    fn binding_an_unbound_session_to_a_database_keeps_what_it_holds() {
        // Creating an account installs its keys and client BEFORE its database
        // exists — `init_database` only runs once the user has chosen a PIN.
        // Replacing the session there would discard the login in progress.
        let dir = tempfile::tempdir().unwrap();
        let staging = Session::empty();
        let held = staging.scoped::<Session, Mutex<u8>>();
        *held.lock().unwrap() = 7;

        let promoted = staging.rebound(dir.path().join("a.db"));
        assert_eq!(*promoted.scoped::<Session, Mutex<u8>>().lock().unwrap(), 7, "the login survives being bound");
        assert!(promoted.db_path.is_some(), "and it now has a database");
        assert_eq!(promoted.id, staging.id, "and it is still the same account, so its tasks keep painting");
    }

    #[tokio::test]
    async fn a_bound_task_paints_nothing_into_the_account_on_screen() {
        // Binding fixes where work LANDS; it cannot fix what the user SEES,
        // because there is one UI showing one account. So emission asks once,
        // centrally, and a task belonging to a previous account goes quiet.
        let dir = tempfile::tempdir().unwrap();
        let previous = Session::bound(dir.path().join("previous.db"));
        assert!(session_is_live(), "work for the account on screen paints");

        let painted = bound_to(previous, async {
            crate::rt::yield_now().await;
            session_is_live()
        })
        .await;

        assert!(!painted, "a task bound to another account paints nothing");
        assert!(session_is_live(), "and the account now on screen still does");
    }

    #[tokio::test]
    async fn switching_accounts_tells_the_previous_one_to_stop() {
        // Purely an efficiency signal — the work would still be correct — but a
        // boot sync is minutes of relay traffic and decryption, and after a swap
        // nobody is waiting for any of it.
        let _serialized = DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let previous = current_session();
        assert!(!previous.stopped(), "running work is not told to stop");

        // `on_stop` must be pending until the switch, then resolve.
        let waiter = { let p = previous.clone(); crate::rt::spawn(async move { p.on_stop().await }) };
        crate::rt::yield_now().await;
        assert!(!waiter.is_finished(), "nothing to report while the account is current");

        close_database();

        assert!(previous.stopped(), "the outgoing account is told to stop");
        assert!(!current_session().stopped(), "the incoming one is not");
        crate::rt::time::timeout(std::time::Duration::from_secs(5), waiter)
            .await
            .expect("on_stop resolves on the switch")
            .expect("without panicking");
    }

    #[test]
    fn re_initialising_the_same_account_does_not_tell_it_to_stop() {
        // `init_database` runs more than once per account — the schema check at
        // boot, Android's background sync. Reading that as a swap would abort a
        // sync that is still perfectly wanted.
        let dir = tempfile::tempdir().unwrap();
        let staging = Session::empty();
        let promoted = staging.rebound(dir.path().join("a.db"));
        assert!(!staging.stopped(), "binding a session is not switching away from it");
        assert_eq!(promoted.id, staging.id);
    }

    /// Binding must not grow with what it binds.
    ///
    /// `scope` takes the future BY VALUE, so an unboxed `scoped` embeds the
    /// whole inner state machine in its caller's. Nesting then multiplies, and
    /// a deep chain of bound calls overflows a worker stack — which is exactly
    /// what happened: boot crashed on BOTH Android and macOS, several layers
    /// into the community sync, on stacks every one of these tests runs on
    /// happily. Sizes are what the compiler gives us; the invariant is that the
    /// wrapper adds a bounded amount regardless of the body.
    #[test]
    fn binding_a_future_does_not_embed_it() {
        // A deliberately fat body: 8KB of state the future must carry.
        let fat = async {
            let block = [0u8; 8192];
            crate::rt::yield_now().await;
            block[0]
        };
        let fat_size = std::mem::size_of_val(&fat);
        assert!(fat_size >= 8192, "the body really is large ({fat_size})");

        let bound = scoped(fat);
        let bound_size = std::mem::size_of_val(&bound);
        assert!(
            bound_size < 1024,
            "binding must cost a pointer, not a copy of the body \
             (body {fat_size} bytes, bound {bound_size})"
        );
    }

    #[test]
    fn a_dropped_session_closes_its_pool() {
        // Teardown IS the drop: no clearing step to forget.
        let session = Session::empty();
        drop(ConnectionGuard::new(fake_conn(), session.clone(), true));
        assert_eq!(Arc::strong_count(&session), 1, "the guard released its reference");
        drop(session); // pool + connections close here
    }

    #[test]
    fn a_stale_write_guard_cannot_clobber_the_new_accounts_connection() {
        // Under the old design the stale guard and the fresh connection shared
        // one global slot, so the guard's Drop had to be talked out of
        // overwriting it. They are now in different sessions and cannot meet.
        let old = Session::empty();
        let new_session = Session::empty();

        let stale_guard = WriteConnectionGuard::new(fake_conn(), old.clone());
        // init_database installs the new account's write connection.
        *new_session.write_conn.lock().unwrap() = Some(fake_conn());

        drop(stale_guard);

        assert!(
            new_session.write_conn.lock().unwrap().is_some(),
            "the new account's write connection is untouched"
        );
        assert!(
            old.write_conn.lock().unwrap().is_some(),
            "the stale guard returned to its own session's slot"
        );
    }

    #[test]
    fn a_new_accounts_empty_write_slot_stays_empty() {
        // The old worry: a stale guard filling the fresh account's empty slot
        // with a connection pointing at a different database. It has no way to
        // reach that slot now — it only knows its own session.
        let old = Session::empty();
        let new_session = Session::empty();

        let stale_guard = WriteConnectionGuard::new(fake_conn(), old.clone());
        drop(stale_guard);

        assert!(
            new_session.write_conn.lock().unwrap().is_none(),
            "the new account's slot is untouched by the previous account's guard"
        );
    }
}

#[cfg(test)]
mod downgrade_tests {
    use super::*;

    fn test_account() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>, String) {
        let guard = DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        close_database();
        clear_id_caches();
        let tmp = tempfile::tempdir().unwrap();
        // Bases must not collide across test modules: APP_DATA_DIR is a
        // OnceLock shared by the whole binary, and this generator collapses
        // after ~4 chars, so nearby seeds yield near-identical npubs.
        // Taken: 0, 900, 5_000, 50_000, 70_000, 71_000, 81_000, 90_000.
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(61_000);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        const B: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
        let mut acct = String::from("npub1");
        let mut v = n as usize;
        for _ in 0..58 {
            acct.push(B[v % 32] as char);
            v = v / 32 + 7;
        }
        set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        set_current_account(acct.clone()).unwrap();
        (tmp, guard, acct)
    }

    #[tokio::test]
    async fn re_initialising_the_same_account_keeps_its_loaded_state() {
        // init_database is documented idempotent, and callers lean on that —
        // the schema check and Android's background sync both re-run it against
        // an account already loaded. Dropping its chats there would empty the
        // list under a running app.
        use crate::chat::{Chat, ChatType};
        let (_dir, _lock, acct) = test_account();
        init_database(&acct).unwrap();
        crate::state::STATE.lock().await.chats.push(Chat::new("kept".into(), ChatType::DirectMessage, Vec::new()));

        init_database(&acct).unwrap();
        assert_eq!(crate::state::STATE.lock().await.chats.len(), 1, "same account, same in-memory state");
    }

    /// A DB this build fully understands must open, or the guard is useless.
    #[test]
    fn an_equal_schema_opens_normally() {
        let (_tmp, _guard, acct) = test_account();
        init_database(&acct).unwrap();
        assert!(inspect_downgrade(&acct).unwrap().is_none());
        // Re-opening is still fine: the stamp write must not trip the guard.
        init_database(&acct).unwrap();
        assert!(inspect_downgrade(&acct).unwrap().is_none());
    }

    /// Absent DB is not a downgrade; it must not be created just to look.
    #[test]
    fn a_missing_database_is_not_a_downgrade() {
        let (_tmp, _guard, acct) = test_account();
        assert!(inspect_downgrade(&acct).unwrap().is_none());
        assert!(!account_dir(&acct).unwrap().join("vector.db").exists());
    }

    #[test]
    fn a_newer_schema_blocks_the_open_and_names_the_build() {
        let (_tmp, _guard, acct) = test_account();
        init_database(&acct).unwrap();

        // Stand in for a newer Vector having run one migration past this build.
        let db_path = account_dir(&acct).unwrap().join("vector.db");
        {
            let conn = create_connection(&db_path).unwrap();
            conn.execute(
                "INSERT OR REPLACE INTO schema_migrations (id, applied_at) VALUES (?1, 0)",
                rusqlite::params![schema::HIGHEST_MIGRATION_ID + 1],
            )
            .unwrap();
            conn.execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                rusqlite::params![LAST_APP_VERSION_KEY, "9.9.9"],
            )
            .unwrap();
        }
        close_database();

        let block = inspect_downgrade(&acct)
            .unwrap()
            .expect("a higher migration id must read as a downgrade");
        assert_eq!(block.db_schema, schema::HIGHEST_MIGRATION_ID + 1);
        assert_eq!(block.supported_schema, schema::HIGHEST_MIGRATION_ID);
        assert_eq!(block.last_app_version.as_deref(), Some("9.9.9"));

        let err = init_database(&acct).unwrap_err();
        assert!(err.contains("9.9.9"), "must name the newer build: {err}");
    }

    /// The guard has to fire before SQL_SCHEMA runs: its CREATE TABLE IF NOT
    /// EXISTS statements would otherwise resurrect tables newer migrations drop.
    #[test]
    fn a_blocked_open_writes_nothing() {
        let (_tmp, _guard, acct) = test_account();
        init_database(&acct).unwrap();
        let db_path = account_dir(&acct).unwrap().join("vector.db");
        {
            let conn = create_connection(&db_path).unwrap();
            conn.execute(
                "INSERT OR REPLACE INTO schema_migrations (id, applied_at) VALUES (?1, 0)",
                rusqlite::params![schema::HIGHEST_MIGRATION_ID + 5],
            )
            .unwrap();
            conn.execute("DROP TABLE IF EXISTS settings", []).unwrap();
        }
        close_database();

        assert!(init_database(&acct).is_err());

        // SQL_SCHEMA would have recreated `settings`; it must still be gone.
        let conn = create_connection(&db_path).unwrap();
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type='table' AND name='settings'",
                [],
                |_| Ok(true),
            )
            .unwrap_or(false);
        assert!(!exists, "a blocked open must not write to the database");
    }
}

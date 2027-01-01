//! Opt-in automatic updates: a found release is downloaded and verified in the background, kept
//! in the data directory, and put in place as Vector quits. A quit the system cut short is made
//! up for at the next launch.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::{install, updates::Version};

const KEY: &str = "auto_update";
const RECORD: &str = "pending.json";
/// A launch this soon after a quit leaves the installer that quit started to finish.
const INSTALLER_GRACE: u64 = 60;

static SHELF: OnceLock<Shelf> = OnceLock::new();

/// Where this run keeps a waiting update; without it (fixtures) nothing is kept or applied.
pub fn init(data_dir: &Path) {
    // Android's installer is handed the APK through the FileProvider, which serves the cache.
    let dir = if cfg!(target_os = "android") { std::env::temp_dir().join("kept-update") } else { data_dir.join("updates") };
    let _ = SHELF.set(Shelf(dir));
}

/// A store updates its own copies.
pub fn available() -> bool {
    install::store().is_none() && install::supported()
}

/// Leave a waiting bundle to the system, and answer whether the user has to act for it to
/// go in. Android decides when it is scheduled; elsewhere a quit does it, where nothing asks.
pub fn hand_over(bundle: &Path) -> bool {
    #[cfg(all(target_os = "android", not(feature = "fdroid")))]
    return !crate::android::updates::schedule_quiet_install(&bundle.to_string_lossy()) || crate::android::updates::needs_tap();
    #[cfg(not(all(target_os = "android", not(feature = "fdroid"))))]
    {
        let _ = bundle;
        !install::silent()
    }
}

/// Once, as the setting goes on: whatever a quiet install will need from the user.
pub fn ask_permission() {
    #[cfg(all(target_os = "android", not(feature = "fdroid")))]
    crate::android::updates::ask_install_permission();
}

pub fn enabled() -> bool {
    available() && super::device::get(KEY).as_deref() == Some("true")
}

pub fn set_enabled(on: bool) {
    super::device::set(KEY, if on { "true" } else { "false" });
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Staged {
    pub version: String,
    pub notes: String,
    file: String,
    /// When a quit handed this to an installer, in Unix seconds.
    #[serde(default)]
    quit_at: u64,
    /// A launch tries once, so a bundle that can't be installed never keeps Vector from opening.
    #[serde(default)]
    tried: bool,
}

struct Shelf(PathBuf);

impl Shelf {
    fn bundle(&self, staged: &Staged) -> PathBuf {
        self.0.join(&staged.file)
    }

    fn write(&self, staged: &Staged) -> std::io::Result<()> {
        let part = self.0.join("pending.part");
        std::fs::write(&part, serde_json::to_vec(staged)?)?;
        std::fs::rename(part, self.0.join(RECORD))
    }

    fn keep(&self, bundle: &Path, version: Version, notes: &str, signature: &str) -> std::io::Result<PathBuf> {
        self.clear();
        install::private_dir(&self.0)?;
        let name = bundle.file_name().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
        let staged = Staged {
            version: version.tag(),
            notes: notes.to_string(),
            file: name.to_string_lossy().into_owned(),
            quit_at: 0,
            tried: false,
        };
        let kept = self.bundle(&staged);
        // The temporary folder is often another filesystem.
        if std::fs::rename(bundle, &kept).is_err() {
            std::fs::copy(bundle, &kept)?;
            let _ = std::fs::remove_file(bundle);
        }
        let _ = std::fs::remove_file(install::signature_of(bundle));
        // Android's installer checks the signing certificate instead.
        if !signature.is_empty() {
            std::fs::write(install::signature_of(&kept), signature)?;
        }
        self.write(&staged)?;
        Ok(kept)
    }

    /// The waiting update, if it is still newer than `current`; anything else is swept.
    fn waiting(&self, current: Version) -> Option<Staged> {
        let staged: Staged = std::fs::read(self.0.join(RECORD)).ok().and_then(|b| serde_json::from_slice(&b).ok())?;
        let newer = Version::parse(&staged.version).is_some_and(|v| v > current);
        if !newer || !self.bundle(&staged).is_file() {
            self.clear();
            return None;
        }
        Some(staged)
    }

    /// A bundle that fails its check is dropped, so the next check fetches it again.
    fn verified(&self, bundle: &Path) -> Result<(), String> {
        install::verify_file(bundle).inspect_err(|_| self.clear())
    }

    fn clear(&self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Keep a verified download for the next quit; where it now is.
pub fn stage(bundle: &Path, version: Version, notes: &str, signature: &str) -> Result<PathBuf, String> {
    let shelf = SHELF.get().ok_or_else(|| crate::t::settings_update_unsupported().to_string())?;
    shelf.keep(bundle, version, notes, signature).map_err(|e| crate::t::settings_update_stage_failed(e.to_string()).to_string())
}

/// The update waiting on disk, and its bundle.
pub fn staged() -> Option<(Staged, PathBuf)> {
    let shelf = SHELF.get()?;
    let staged = shelf.waiting(Version::current())?;
    let bundle = shelf.bundle(&staged);
    Some((staged, bundle))
}

/// Drop the waiting update and its bundle.
pub fn discard() {
    #[cfg(all(target_os = "android", not(feature = "fdroid")))]
    crate::android::updates::cancel_quiet_install();
    if let Some(shelf) = SHELF.get() {
        shelf.clear();
    }
}

/// Someone is installing the bundle by hand: nothing applies it a second time.
pub fn forget() {
    if let Some(shelf) = SHELF.get() {
        let _ = std::fs::remove_file(shelf.0.join(RECORD));
    }
}

fn now() -> u64 {
    // device-clock: how long ago this machine handed a bundle to its own installer.
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Install what is waiting, as this copy quits.
pub fn apply_at_quit() {
    let Some(shelf) = SHELF.get() else { return };
    let Some((mut staged, bundle)) = staged() else { return };
    if !install::silent() {
        return;
    }
    staged.quit_at = now();
    let _ = shelf.write(&staged);
    match shelf.verified(&bundle).and_then(|()| install::apply(&bundle, false)) {
        Ok(()) => log::info!("update: {} installing on quit", staged.version),
        Err(e) => log::error!("update: {} not installed on quit: {e}", staged.version),
    }
}

fn due_at_launch(staged: &Staged, now: u64) -> bool {
    !staged.tried && now.saturating_sub(staged.quit_at) >= INSTALLER_GRACE
}

/// Install what an earlier quit left behind, before a window opens. `true` means the new copy
/// is on its way and this one must exit.
pub fn apply_at_launch() -> bool {
    let Some(shelf) = SHELF.get() else { return false };
    let Some((mut staged, bundle)) = staged() else { return false };
    if !install::silent() || !due_at_launch(&staged, now()) {
        return false;
    }
    staged.tried = true;
    // Unrecorded, a failing install would be retried at every launch.
    if shelf.write(&staged).is_err() {
        return false;
    }
    match shelf.verified(&bundle).and_then(|()| install::apply(&bundle, true)) {
        Ok(()) => {
            log::info!("update: {} installing before launch", staged.version);
            true
        }
        Err(e) => {
            log::error!("update: {} not installed at launch: {e}", staged.version);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shelf(name: &str) -> (Shelf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("vector-autoupdate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let bundle = dir.join("Vector.AppImage");
        std::fs::write(&bundle, b"new").unwrap();
        (Shelf(dir.join("updates")), bundle)
    }

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn a_kept_update_waits_until_this_copy_has_caught_up() {
        let (shelf, bundle) = shelf("wait");
        let kept = shelf.keep(&bundle, v("0.6.1-2"), "notes", "sig").unwrap();
        assert!(!bundle.exists() && kept.is_file());
        let staged = shelf.waiting(v("0.6.1-1")).unwrap();
        assert_eq!((staged.version.as_str(), staged.notes.as_str()), ("v0.6.1-2", "notes"));
        assert!(shelf.waiting(v("0.6.1-2")).is_none());
        assert!(!kept.exists());
        std::fs::remove_dir_all(shelf.0.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_record_without_its_bundle_is_swept() {
        let (shelf, bundle) = shelf("gone");
        let kept = shelf.keep(&bundle, v("9.0.0"), "", "sig").unwrap();
        std::fs::remove_file(kept).unwrap();
        assert!(shelf.waiting(v("0.6.0")).is_none());
        assert!(!shelf.0.exists());
        std::fs::remove_dir_all(shelf.0.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_damaged_bundle_is_dropped() {
        let (shelf, bundle) = shelf("damaged");
        let kept = shelf.keep(&bundle, v("9.0.0"), "", "not a signature").unwrap();
        assert!(shelf.verified(&kept).is_err());
        assert!(!shelf.0.exists());
        std::fs::remove_dir_all(shelf.0.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_launch_tries_once_and_leaves_a_running_installer_alone() {
        let mut staged = Staged { version: "v9.0.0".into(), notes: String::new(), file: "f".into(), quit_at: 0, tried: false };
        assert!(due_at_launch(&staged, 1_000));
        staged.quit_at = 1_000;
        assert!(!due_at_launch(&staged, 1_010));
        assert!(due_at_launch(&staged, 1_000 + INSTALLER_GRACE));
        staged.tried = true;
        assert!(!due_at_launch(&staged, 5_000));
    }
}

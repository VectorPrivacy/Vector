//! The machine the installer runs on: Windows for real, a stand-in elsewhere so the window
//! can be drawn and driven on any desktop (`VECTOR_SETUP_FAKE`, see `fake.rs`).

use std::path::PathBuf;
use std::sync::Arc;

use crate::engine::Host;
use crate::plan::Existing;

#[cfg(windows)]
mod windows;
#[cfg(not(windows))]
mod fake;

pub const AUMID: &str = "io.vectorapp";
/// The app's own data folder name, under Roaming and Local app data alike.
pub const DATA_ID: &str = "io.vectorapp";

/// What the installer learns before it shows anything.
pub struct Survey {
    pub host: Arc<dyn Host>,
    /// The app this run installs; `None` when Vector runs as its own uninstaller.
    pub app: Option<crate::payload::Bundle>,
    /// The key the bundled app must be signed with.
    pub key: &'static str,
    /// The app's size as the window should show it, when the bundled one stands in for it.
    pub shown_size: Option<u64>,
    pub existing: Option<Existing>,
    pub default_dir: PathBuf,
    /// The language the system asks for, as a BCP 47 tag.
    pub locale: String,
}

/// Which of Vector's installers put a copy where it is: an update has to come the same way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installer {
    Setup,
    Msi,
}

/// `setup` and `msi` are the folders each one recorded. A portable or development copy matches
/// neither.
#[cfg_attr(not(windows), allow(dead_code))]
fn installer_of(dir: &str, setup: Option<&str>, msi: Option<&str>, program_files: bool) -> Option<Installer> {
    let plain = |p: &str| p.trim().trim_matches('"').replace('/', "\\").trim_end_matches('\\').to_lowercase();
    let is_here = |record: Option<&str>| record.is_some_and(|r| plain(r) == plain(dir));
    // The .msi takes over a setup's folder without clearing its record, never the other way round.
    if is_here(msi) {
        Some(Installer::Msi)
    } else if is_here(setup) {
        Some(Installer::Setup)
    } else {
        // An .msi installed for every user records its folder only for whoever ran it.
        program_files.then_some(Installer::Msi)
    }
}

/// How the copy in `dir` was installed.
#[cfg(windows)]
pub fn installed_by(dir: &std::path::Path) -> Option<Installer> {
    windows::installed_by(dir)
}

/// Starts a downloaded setup over the copy in `dir`, silently; with `relaunch` it starts Vector
/// again when done. The caller must quit.
#[cfg(windows)]
pub fn start_update(setup: &std::path::Path, dir: &std::path::Path, relaunch: bool) -> std::io::Result<()> {
    // `/D=` comes last: the rest of the line is its path.
    let mut setup = std::process::Command::new(setup);
    setup.arg("/P");
    if relaunch {
        setup.arg("/R");
    }
    setup.arg(format!("/D={}", dir.display())).spawn().map(|_| ())
}

#[cfg(test)]
mod installer_tests {
    use super::{Installer, installer_of};

    const USER: &str = r"C:\Users\a b\AppData\Local\Vector";
    const PF: &str = r"C:\Program Files\Vector";

    #[test]
    fn a_setup_install_is_known_wherever_it_went() {
        assert_eq!(installer_of(USER, Some(USER), None, false), Some(Installer::Setup));
        assert_eq!(installer_of(r"D:\Apps\Vector", Some("\"d:/apps/vector\\\""), None, false), Some(Installer::Setup));
        assert_eq!(installer_of(PF, Some(PF), None, true), Some(Installer::Setup));
    }

    #[test]
    fn an_msi_install_is_known() {
        assert_eq!(installer_of(PF, None, Some(r"C:\Program Files\Vector\"), true), Some(Installer::Msi));
        assert_eq!(installer_of(PF, None, None, true), Some(Installer::Msi));
        assert_eq!(installer_of(USER, Some(USER), Some(USER), false), Some(Installer::Msi));
    }

    #[test]
    fn a_copy_nothing_installed_is_left_alone() {
        assert_eq!(installer_of(r"D:\portable", Some(USER), Some(PF), false), None);
        assert_eq!(installer_of(r"D:\portable", None, None, false), None);
    }
}

/// The app the setup window works on outside `--setup`: none on Windows, a stand-in elsewhere.
/// The user's language tag, such as `de-AT`.
#[cfg(windows)]
pub fn locale_tag() -> String {
    windows::sys_locale_tag()
}

pub fn dev_app() -> Option<crate::payload::Bundle> {
    #[cfg(windows)]
    return std::env::current_exe().ok().and_then(crate::payload::Bundle::beside);
    #[cfg(not(windows))]
    return fake::dev_app();
}

pub fn survey(app: Option<crate::payload::Bundle>) -> Survey {
    #[cfg(windows)]
    return windows::survey(app);
    #[cfg(not(windows))]
    return fake::survey(app);
}

/// Bytes of chats, media and settings the app keeps for this user. Slow on a big profile:
/// call it off the UI thread.
/// A folder chosen in the system's picker, or `None`. Blocks: call it off the UI thread.
#[cfg(windows)]
pub fn pick_folder(title: &str, start: &std::path::Path) -> Option<PathBuf> {
    windows::pick_folder(title, start)
}

pub fn data_size() -> u64 {
    #[cfg(windows)]
    return windows::data_dirs().iter().map(|d| tree_size(d)).sum();
    #[cfg(not(windows))]
    return fake::data_size();
}

/// The cache folders the app rebuilds on demand (vector-core `vcache::KINDS`).
pub const IMAGE_CACHES: [&str; 12] = [
    "avatars", "banners", "emojis", "emoji_pack_icons", "emoji_spritesheets", "miniapp_icons",
    "inline_images", "embed_videos", "gif_previews", "svg_renders", "previews", "stills",
];

pub fn tree_size(path: &std::path::Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else { return 0 };
    if !meta.is_dir() {
        return meta.len();
    }
    std::fs::read_dir(path).into_iter().flatten().flatten().map(|e| tree_size(&e.path())).sum()
}

/// "412 MB", "1.3 GB": the app's own units.
pub fn human_size(bytes: u64) -> String {
    const MB: f64 = 1024. * 1024.;
    let mb = bytes as f64 / MB;
    if mb >= 1024. {
        format!("{:.1} GB", mb / 1024.)
    } else if mb >= 1. {
        format!("{mb:.0} MB")
    } else {
        format!("{} KB", (bytes / 1024).max(1))
    }
}

/// The toast activator the app registers (shared `native_notify` `clsid_for`): a name-based
/// GUID from the app's identity, so the installer can point it at the exe before first launch.
pub fn toast_clsid(aumid: &str) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(format!("vector-toast-activator:{aumid}").as_bytes());
    let mut b = [0u8; 16];
    b.copy_from_slice(&h[..16]);
    b[6] = (b[6] & 0x0f) | 0x50;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02X}")).collect();
    format!("{{{}-{}-{}-{}-{}}}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_like_the_app() {
        assert_eq!(human_size(412 * 1024 * 1024), "412 MB");
        assert_eq!(human_size(1400 * 1024 * 1024), "1.4 GB");
        assert_eq!(human_size(300), "1 KB");
    }

    #[test]
    fn the_toast_activator_is_a_v5_style_guid() {
        let id = toast_clsid(AUMID);
        assert_eq!(id.len(), 38);
        assert_eq!(&id[15..16], "5");
        assert!(matches!(&id[20..21], "8" | "9" | "A" | "B"));
        assert_eq!(id, toast_clsid(AUMID));
    }
}

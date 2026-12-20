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

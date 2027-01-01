//! In-app updates: the release's bundle for this platform, checked against the same minisign key
//! the Tauri updater trusts, then put in place of the running app.

use std::path::{Path, PathBuf};

/// The release signing key (minisign), the one the 0.5.x updaters trust.
const PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDQwRUU4N0Y0RTFEN0VCRTQKUldUazY5Zmg5SWZ1UUk0bEhjRlc2cWZsRWJpb3BSNXVjaFBKYzdmZzF4VENuREkrbEV4aFoxTXgK";

#[derive(Clone, Debug)]
pub struct Asset {
    pub url: String,
    pub check: Check,
}

/// What vouches for the downloaded bundle.
#[derive(Clone, Debug)]
pub enum Check {
    /// Base64 of the minisign `.sig` file, as the manifest carries it.
    Minisign(String),
    /// Android installs it only over a copy signed by the same certificate.
    SigningCertificate,
    /// The system fetches it from the signed Flatpak repository; nothing is downloaded here.
    Flatpak,
}

/// What came of an install.
pub enum Installed {
    /// In place: start it, and make way.
    Restart,
    /// The system has it and asks the user; this copy carries on meanwhile.
    Handed(String),
}

/// How this copy was installed, as the Tauri updater names it in a manifest key: an update
/// arrives as the same kind of bundle, so each install upgrades in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    App,
    AppImage,
    Deb,
    Rpm,
    Nsis,
    Msi,
    Apk,
    Flatpak,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::App => "app",
            Kind::AppImage => "appimage",
            Kind::Deb => "deb",
            Kind::Rpm => "rpm",
            Kind::Nsis => "nsis",
            Kind::Msi => "msi",
            Kind::Apk => "apk",
            Kind::Flatpak => "flatpak",
        }
    }
}

/// The manifest entries for `kind`, best first: its own, then the one the 0.5 test builds read
/// for the three kinds they shipped as.
fn keys_for(kind: Kind) -> Vec<String> {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    };
    let base = format!("{os}-{}", std::env::consts::ARCH);
    let mut keys = vec![format!("{base}-{}", kind.name())];
    if matches!(kind, Kind::App | Kind::AppImage | Kind::Nsis) {
        keys.push(format!("{base}-gpui"));
    }
    keys
}

pub fn asset(manifest: &serde_json::Value) -> Option<Asset> {
    match kind()? {
        Kind::Apk => apk_for(manifest),
        Kind::Flatpak => Some(Asset { url: String::new(), check: Check::Flatpak }),
        kind => asset_for(manifest, kind),
    }
}

/// The release's APK for this build's ABI: installing another ABI's would fail or ship dead code.
fn apk_name() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "Vector-arm64-v8a.apk",
        "arm" => "Vector-armeabi-v7a.apk",
        "x86_64" => "Vector-x86_64.apk",
        _ => "Vector.apk",
    }
}

/// Under the tag of the version the manifest names, so the APK is the release that was offered.
fn apk_for(manifest: &serde_json::Value) -> Option<Asset> {
    let version = super::updates::Version::parse(manifest.get("version")?.as_str()?)?;
    Some(Asset {
        url: super::updates::release_file(version, apk_name()),
        check: Check::SigningCertificate,
    })
}

fn asset_for(manifest: &serde_json::Value, kind: Kind) -> Option<Asset> {
    let platforms = manifest.get("platforms")?;
    keys_for(kind).iter().find_map(|key| {
        let p = platforms.get(key)?;
        Some(Asset {
            url: p.get("url")?.as_str()?.to_string(),
            check: Check::Minisign(p.get("signature")?.as_str()?.to_string()),
        })
    })
}

/// Whether the running copy can be replaced in place.
pub fn supported() -> bool {
    kind().is_some()
}

fn kind() -> Option<Kind> {
    target().map(|(kind, _)| kind)
}

/// Whether this copy can be updated with nobody watching: no password, no prompt.
pub fn silent() -> bool {
    static SILENT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SILENT.get_or_init(|| match target() {
        Some((Kind::App | Kind::AppImage, path)) => path.parent().is_some_and(writable),
        Some((Kind::Nsis | Kind::Flatpak, _)) => true,
        _ => false,
    })
}

/// Put a verified bundle in place without asking anything, then start the new copy if `restart`.
/// Only for the kinds [`silent`] answers for; the caller is about to exit.
pub fn apply(bundle: &Path, restart: bool) -> Result<(), String> {
    match target() {
        #[cfg(windows)]
        Some((Kind::Nsis, dir)) => vector_installer::sys::start_update(bundle, &dir, restart)
            .map_err(|e| crate::t::settings_update_installer_failed(e.to_string()).to_string()),
        Some((Kind::App | Kind::AppImage, target)) => {
            install_at(bundle, &target)?;
            if restart {
                relaunch()?;
            }
            Ok(())
        }
        _ => Err(crate::t::settings_update_unsupported().into()),
    }
}

/// Check a bundle that has waited on disk against the release signature kept beside it.
pub fn verify_file(bundle: &Path) -> Result<(), String> {
    verify_file_with(PUBKEY, bundle)
}

fn verify_file_with(pubkey: &str, bundle: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| crate::t::settings_update_file_failed(e.to_string()).to_string();
    let signature = std::fs::read_to_string(signature_of(bundle)).map_err(failed)?;
    verify_with(pubkey, &std::fs::read(bundle).map_err(failed)?, &signature)
}

/// The store that installed this copy, by its own name, when it can open Vector's page: a copy
/// a store signed only ever updates from that store. Previews never come from one.
pub fn store() -> Option<String> {
    #[cfg(target_os = "android")]
    {
        static STORE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        STORE
            .get_or_init(|| {
                use crate::android::updates as up;
                if super::updates::Version::current().preview.is_some() {
                    return None;
                }
                let pkg = up::get_installer_package().ok().flatten()?;
                if !up::resolves_market_link(&pkg).unwrap_or(false) {
                    return None;
                }
                Some(match pkg.as_str() {
                    "com.android.vending" => "Google Play".to_string(), // i18n-exempt: brand
                    _ => up::get_app_label(&pkg)
                        .ok()
                        .flatten()
                        .unwrap_or_else(|| crate::t::settings_update_your_store().to_string()),
                })
            })
            .clone()
    }
    #[cfg(not(target_os = "android"))]
    None
}

/// Vector's page in the store that installed this copy, on its own Update control; `false` when
/// the store can't take it.
pub fn open_store() -> bool {
    #[cfg(target_os = "android")]
    {
        use crate::android::updates as up;
        let Ok(Some(pkg)) = up::get_installer_package() else { return false };
        up::open_url_in_app(&pkg, "market://details?id=io.vectorapp").unwrap_or(false) // i18n-exempt: URI
    }
    #[cfg(not(target_os = "android"))]
    false
}

/// What the update replaces: the `.app` bundle, the AppImage, or the install folder.
fn target() -> Option<(Kind, PathBuf)> {
    if cfg!(target_os = "android") {
        // A sideload carries the release key, so the next release installs over it.
        let sideload = !cfg!(feature = "fdroid") && store().is_none();
        return sideload.then(|| (Kind::Apk, std::env::temp_dir()));
    }
    let exe = std::env::current_exe().ok()?;
    #[cfg(target_os = "linux")]
    if crate::flatpak::sandboxed() {
        return Some((Kind::Flatpak, exe));
    }
    if cfg!(target_os = "macos") {
        return exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).map(|p| (Kind::App, p.to_path_buf()));
    }
    if cfg!(target_os = "linux") {
        if let Some(image) = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_file()) {
            return Some((Kind::AppImage, image));
        }
        return linux_package(&exe).map(|kind| (kind, exe));
    }
    windows_target(exe.parent()?)
}

#[cfg(windows)]
fn windows_target(dir: &Path) -> Option<(Kind, PathBuf)> {
    use vector_installer::sys::Installer;
    // Asked on every Settings redraw, and fixed while this copy runs.
    static TARGET: std::sync::OnceLock<Option<(Kind, PathBuf)>> = std::sync::OnceLock::new();
    TARGET
        .get_or_init(|| {
            let kind = match vector_installer::sys::installed_by(dir)? {
                Installer::Msi => Kind::Msi,
                // A setup run as administrator can have used a folder this copy can't write.
                Installer::Setup if writable(dir) => Kind::Nsis,
                Installer::Setup => return None,
            };
            Some((kind, dir.to_path_buf()))
        })
        .clone()
}

fn writable(dir: &Path) -> bool {
    let probe = dir.join(".vector-update-probe");
    let made = std::fs::File::create(&probe).is_ok();
    let _ = std::fs::remove_file(probe);
    made
}

#[cfg(not(windows))]
fn windows_target(_: &Path) -> Option<(Kind, PathBuf)> {
    None
}

/// Which package manager owns `exe`, when one of the `vector` packages put it there.
fn linux_package(exe: &Path) -> Option<Kind> {
    if !exe.starts_with("/usr") {
        return None;
    }
    let listed = std::fs::read_to_string("/var/lib/dpkg/info/vector.list")
        .is_ok_and(|list| list.lines().any(|line| Path::new(line) == exe));
    if listed {
        return Some(Kind::Deb);
    }
    let owned = std::process::Command::new("rpm")
        .args(["-qf", "--quiet"])
        .arg(exe)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    owned.then_some(Kind::Rpm)
}

fn verify(bytes: &[u8], signature: &str) -> Result<(), String> {
    verify_with(PUBKEY, bytes, signature)
}

fn verify_with(pubkey: &str, bytes: &[u8], signature: &str) -> Result<(), String> {
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let text = |s: &str| {
        b64.decode(s.trim()).ok().and_then(|b| String::from_utf8(b).ok()).ok_or_else(|| crate::t::settings_update_bad_signature().to_string())
    };
    let key = minisign_verify::PublicKey::decode(&text(pubkey)?).map_err(|_| crate::t::settings_update_bad_key().to_string())?;
    let sig = minisign_verify::Signature::decode(&text(signature)?).map_err(|_| crate::t::settings_update_bad_signature().to_string())?;
    key.verify(bytes, &sig, false).map_err(|_| crate::t::settings_update_signature_mismatch().to_string())
}

/// Where a bundle lands: a folder only this account can reach, never the shared temporary one.
fn download_dir() -> PathBuf {
    // Android's temporary folder is the app's own cache, which its FileProvider serves.
    if cfg!(target_os = "android") {
        std::env::temp_dir().join("io.vectorapp-update")
    } else {
        super::default_data_dir().join("download")
    }
}

/// Make `dir`, closed to everyone else.
pub fn private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Fails on a folder another account made.
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// The release signature kept beside a bundle, for the check made again before it is installed.
pub fn signature_of(bundle: &Path) -> PathBuf {
    let mut name = bundle.as_os_str().to_owned();
    name.push(".sig");
    name.into()
}

/// Download and verify the bundle, reporting `(received, total)`; the checked file's path.
pub async fn download(asset: Asset, progress: impl Fn(u64, u64) + Send + 'static) -> Result<PathBuf, String> {
    #[cfg(target_os = "linux")]
    if matches!(asset.check, Check::Flatpak) {
        return vector_core::rt::spawn_blocking(move || super::flatpak_update::update(|p| progress(p, 100)))
            .await
            .map_err(|e| e.to_string())?
            .map(|()| PathBuf::new());
    }
    let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?;
    let mut resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, &asset.url).await.send().await.map_err(|e| crate::t::settings_update_download_failed(e.to_string()).to_string())?;
    if !resp.status().is_success() {
        return Err(crate::t::settings_update_download_http(resp.status().to_string()).to_string());
    }
    let total = resp.content_length().unwrap_or(0);
    let name = asset.url.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("update").to_string();
    let dir = download_dir();
    let _ = std::fs::remove_dir_all(&dir);
    private_dir(&dir).map_err(|e| crate::t::settings_update_folder_failed(e.to_string()).to_string())?;
    let path = dir.join(name);
    let file_failed = |e: std::io::Error| crate::t::settings_update_file_failed(e.to_string()).to_string();
    // A minisign check needs the whole bundle; an APK streams to a part file, never handed on
    // half written.
    let part = path.with_extension("part");
    let (mut bytes, mut file) = match asset.check {
        Check::Minisign(_) => (Vec::with_capacity(total as usize), None),
        Check::SigningCertificate => (Vec::new(), Some(std::fs::File::create(&part).map_err(file_failed)?)),
        Check::Flatpak => return Err(crate::t::settings_update_unsupported().into()),
    };
    let (mut got, mut shown) = (0u64, 0u64);
    while let Some(chunk) = resp.chunk().await.map_err(|e| crate::t::settings_update_download_interrupted(e.to_string()).to_string())? {
        match file.as_mut() {
            Some(f) => std::io::Write::write_all(f, &chunk).map_err(file_failed)?,
            None => bytes.extend_from_slice(&chunk),
        }
        got += chunk.len() as u64;
        if got - shown >= 256 * 1024 || got == total {
            shown = got;
            progress(got, total);
        }
    }
    match (&asset.check, file) {
        (Check::Minisign(signature), _) => {
            verify(&bytes, signature)?;
            std::fs::write(&path, &bytes).map_err(file_failed)?;
            std::fs::write(signature_of(&path), signature).map_err(file_failed)?;
        }
        (Check::SigningCertificate, Some(f)) => {
            f.sync_all().map_err(file_failed)?;
            drop(f);
            std::fs::rename(&part, &path).map_err(file_failed)?;
        }
        (Check::SigningCertificate, None) | (Check::Flatpak, _) => unreachable!(),
    }
    Ok(path)
}

/// Put the verified bundle in place. On Windows the installer takes over and the app must quit.
pub fn install(bundle: &Path) -> Result<Installed, String> {
    let (kind, target) = target().ok_or_else(|| crate::t::settings_update_manual().to_string())?;
    // It has waited on disk since its download was checked.
    if !matches!(kind, Kind::Apk | Kind::Flatpak) {
        verify_file(bundle)?;
    }
    match kind {
        Kind::Deb | Kind::Rpm => install_package(bundle, &target),
        Kind::Msi => install_msi(bundle),
        Kind::App | Kind::AppImage | Kind::Nsis => install_at(bundle, &target),
        Kind::Apk => return install_apk(bundle).map(Installed::Handed),
        // The update already deployed it.
        Kind::Flatpak => Ok(()),
    }
    .map(|()| Installed::Restart)
}

/// The system installer, once the APK's signing certificate matches this copy's.
#[cfg(all(target_os = "android", not(feature = "fdroid")))]
fn install_apk(apk: &Path) -> Result<String, String> {
    let status = crate::android::updates::install_update(&apk.to_string_lossy())?;
    match status.as_str() {
        "ok" => Ok(crate::t::settings_update_confirm_install().into()),
        "needs-permission" => Ok(crate::t::settings_update_allow_installs().into()),
        "signature-mismatch" => {
            let _ = std::fs::remove_file(apk);
            Err(crate::t::settings_update_other_key().into())
        }
        "unverifiable" => {
            let _ = std::fs::remove_file(apk);
            Err(crate::t::settings_update_unverifiable().into())
        }
        other => Err(crate::t::settings_update_install_failed(other).into()),
    }
}

#[cfg(not(all(target_os = "android", not(feature = "fdroid"))))]
fn install_apk(_: &Path) -> Result<String, String> {
    Err(crate::t::settings_update_unsupported().into())
}

/// Once this process has gone, polkit's prompt runs the installed Vector as root to put the
/// package in (see [`install_as_root`]), then the app starts again whether or not it did.
fn install_package(bundle: &Path, exe: &Path) -> Result<(), String> {
    std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(format!("while kill -0 {} 2>/dev/null; do sleep 0.2; done; pkexec \"$2\" {INSTALL_FLAG} \"$1\"; rm -f \"$1\" \"$1.sig\"; exec \"$2\"", std::process::id())) // i18n-exempt: shell
        .arg("vector-update")
        .arg(bundle)
        .arg(exe)
        .spawn()
        .map(|_| ())
        .map_err(|e| crate::t::settings_update_installer_failed(e.to_string()).to_string())
}

/// `vector --install-update <package>`, run as root by [`install_package`].
pub const INSTALL_FLAG: &str = "--install-update";

/// A package this large is not one of Vector's.
const MAX_PACKAGE: u64 = 1 << 30;

/// Whoever can write the downloaded package could change it before root reads it, so root takes
/// a copy into a folder only it can write, and checks and installs that.
#[cfg(target_os = "linux")]
pub fn install_as_root(bundle: &Path) -> i32 {
    let dir = PathBuf::from(format!("/var/tmp/vector-update-{}-{:016x}", std::process::id(), rand::random::<u64>()));
    let out = checked_copy(PUBKEY, bundle, &dir).and_then(|copy| {
        // Signed releases only ever move forward: an old one is not put back.
        let (tool, args): (&str, &[&str]) = match copy.extension().and_then(|e| e.to_str()) {
            Some("deb") => ("/usr/bin/dpkg", &["--refuse-downgrade", "-i"]),
            Some("rpm") => ("/usr/bin/rpm", &["-U"]),
            _ => return Err(crate::t::settings_update_unsupported().into()),
        };
        let done = std::process::Command::new(tool).args(args).arg(&copy).status();
        done.map_err(|e| crate::t::settings_update_installer_failed(e.to_string()).to_string())
    });
    let _ = std::fs::remove_dir_all(&dir);
    match out {
        Ok(status) => status.code().unwrap_or(1),
        Err(e) => {
            eprintln!("vector: {e}");
            1
        }
    }
}

/// `bundle` and its signature copied into the new folder `dir`, if the copy is a signed release.
#[cfg(target_os = "linux")]
fn checked_copy(pubkey: &str, bundle: &Path, dir: &Path) -> Result<PathBuf, String> {
    use std::io::Read;
    use std::os::unix::fs::DirBuilderExt;
    let failed = |e: std::io::Error| crate::t::settings_update_file_failed(e.to_string()).to_string();
    // Not recursive: a folder already there belongs to someone else.
    std::fs::DirBuilder::new().mode(0o700).create(dir).map_err(failed)?;
    let name = bundle.file_name().ok_or_else(|| crate::t::settings_update_unsupported().to_string())?;
    let copy = dir.join(name);
    for (from, to, limit) in [(bundle.to_path_buf(), copy.clone(), MAX_PACKAGE), (signature_of(bundle), signature_of(&copy), 1 << 16)] {
        let file = std::fs::File::open(from).map_err(failed)?;
        if !file.metadata().map_err(failed)?.is_file() {
            return Err(crate::t::settings_update_unsupported().into());
        }
        std::io::copy(&mut file.take(limit), &mut std::fs::File::create(to).map_err(failed)?).map_err(failed)?;
    }
    verify_file_with(pubkey, &copy)?;
    Ok(copy)
}

/// `bundle` held so that nothing can write, replace or remove it while the handle lives, and
/// checked through that handle.
#[cfg(windows)]
fn locked(pubkey: &str, bundle: &Path) -> Result<std::fs::File, String> {
    use std::io::Read;
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    let failed = |e: std::io::Error| crate::t::settings_update_file_failed(e.to_string()).to_string();
    let signature = std::fs::read_to_string(signature_of(bundle)).map_err(failed)?;
    let mut file = std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(bundle).map_err(failed)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(failed)?;
    verify_with(pubkey, &bytes, &signature)?;
    Ok(file)
}

/// msiexec waits for this process to let go of its files; AUTOLAUNCHAPP starts the app after.
/// It is handed the lock on the package, so what it installs past the admin prompt is what was
/// checked.
fn install_msi(bundle: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let held = {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::{SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT};
        let held = locked(PUBKEY, bundle)?;
        // SAFETY: the handle is open for as long as `held`.
        unsafe { SetHandleInformation(HANDLE(held.as_raw_handle()), HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }
            .map_err(|e| crate::t::settings_update_installer_failed(e.to_string()).to_string())?;
        held
    };
    let spawned = std::process::Command::new("msiexec.exe")
        .arg("/i")
        .arg(bundle)
        .args(["/passive", "AUTOLAUNCHAPP=True"]) // i18n-exempt: msiexec property
        .spawn();
    #[cfg(windows)]
    drop(held);
    spawned
        .map(|_| ())
        .map_err(|e| crate::t::settings_update_installer_failed(e.to_string()).to_string())
}

#[cfg(target_os = "linux")]
fn install_at(bundle: &Path, appimage: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let staged = appimage.with_extension("update");
    std::fs::copy(bundle, &staged).map_err(|e| crate::t::settings_update_stage_failed(e.to_string()).to_string())?;
    std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    std::fs::rename(&staged, appimage).map_err(|e| crate::t::settings_update_replace_failed(e.to_string()).to_string())?;
    let _ = std::fs::remove_file(bundle);
    Ok(())
}

#[cfg(target_os = "macos")]
fn install_at(bundle: &Path, app: &Path) -> Result<(), String> {
    let parent = app.parent().ok_or_else(|| crate::t::settings_update_no_folder().to_string())?;
    let staging = parent.join(".vector-update");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| crate::t::settings_update_stage_failed(e.to_string()).to_string())?;
    let file = std::fs::File::open(bundle).map_err(|e| e.to_string())?;
    tar::Archive::new(flate2::read::GzDecoder::new(file))
        .unpack(&staging)
        .map_err(|e| crate::t::settings_update_unpack_failed(e.to_string()).to_string())?;
    let fresh = std::fs::read_dir(&staging)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .ok_or_else(|| crate::t::settings_update_empty().to_string())?;
    // Swapped by rename, so a failure part way leaves the old app where it was.
    let old = staging.join("previous.app");
    std::fs::rename(app, &old).map_err(|e| crate::t::settings_update_replace_failed(e.to_string()).to_string())?;
    if let Err(e) = std::fs::rename(&fresh, app) {
        let _ = std::fs::rename(&old, app);
        return Err(crate::t::settings_update_replace_failed(e.to_string()).to_string());
    }
    let _ = std::fs::remove_dir_all(&staging);
    let _ = std::fs::remove_file(bundle);
    Ok(())
}

#[cfg(windows)]
fn install_at(bundle: &Path, dir: &Path) -> Result<(), String> {
    vector_installer::sys::start_update(bundle, dir, true)
        .map_err(|e| crate::t::settings_update_installer_failed(e.to_string()).to_string())
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn install_at(_: &Path, _: &Path) -> Result<(), String> {
    Err(crate::t::settings_update_unsupported().into())
}

/// Start the installed copy once this process has gone, so it isn't handed back to us as a
/// second instance. Installers and package managers start it themselves.
pub fn relaunch() -> Result<(), String> {
    #[cfg(unix)]
    {
        let (kind, target) = target().ok_or_else(|| crate::t::settings_update_nothing_to_start().to_string())?;
        #[cfg(target_os = "linux")]
        if kind == Kind::Flatpak {
            return super::flatpak_update::relaunch();
        }
        if !matches!(kind, Kind::App | Kind::AppImage) {
            return Ok(());
        }
        // i18n-exempt: shell
        let start = if cfg!(target_os = "macos") { "open -n \"$1\"" } else { "exec \"$1\"" };
        std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("while kill -0 {} 2>/dev/null; do sleep 0.2; done; {start}", std::process::id())) // i18n-exempt: shell
            .arg("vector-relaunch")
            .arg(target)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(unix))]
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_release_key_decodes() {
        use base64::Engine;
        let text = String::from_utf8(base64::engine::general_purpose::STANDARD.decode(PUBKEY).unwrap()).unwrap();
        assert!(minisign_verify::PublicKey::decode(&text).is_ok());
    }

    const TEST_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IHRlc3QKUldRQkFnTUVCUVlIQ0FPaEI3L3p6aEMrSFhEZEdPZEx3SmxuNU5Zd202VU5YeDNjaG1RU1ZURzQK";
    const TEST_SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRQkFnTUVCUVlIQ0hxcStvenNSbDhVTG5LMGN0Q3ZJYnFPNXFrd3BMcGt6TmJTRW9CZE1YV0JDMnNYWlFIODVBbkg3RWlOUlFqbzNMMEVnNkZQaWNvMHRPeTFkOGxjcWdrPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDowCWZpbGU6YnVuZGxlCnZwSzJNcU9hQ1QrUFcvTUpvNjhIbkJXKzB4RHdaNXFCM0I3anl6aWpJUlhxSDZWTEtwY0ZpbEFBWFNKaWZ0aXZ4QkVrUFlYQ0pTM1c2V21maUVSR0NBPT0K";

    #[test]
    fn a_signed_bundle_verifies_and_a_changed_one_does_not() {
        assert!(verify_with(TEST_KEY, b"vector update bundle", TEST_SIG).is_ok());
        assert!(verify_with(TEST_KEY, b"vector update bundle!", TEST_SIG).is_err());
        // Signed by another key than the release's.
        assert!(verify(b"vector update bundle", TEST_SIG).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn root_installs_only_its_own_checked_copy() {
        let dir = std::env::temp_dir().join(format!("vector-root-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        private_dir(&dir).unwrap();
        let bundle = dir.join("vector.deb");
        std::fs::write(&bundle, b"vector update bundle").unwrap();
        std::fs::write(signature_of(&bundle), TEST_SIG).unwrap();
        let copy = checked_copy(TEST_KEY, &bundle, &dir.join("root")).unwrap();
        assert_eq!(std::fs::read(&copy).unwrap(), b"vector update bundle");
        // A folder made beforehand is never used.
        assert!(checked_copy(TEST_KEY, &bundle, &dir.join("root")).is_err());
        std::fs::write(&bundle, b"someone else's package").unwrap();
        assert!(checked_copy(TEST_KEY, &bundle, &dir.join("again")).is_err());
        assert!(verify_file_with(TEST_KEY, &copy).is_ok());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_held_package_cannot_be_swapped() {
        let dir = std::env::temp_dir().join(format!("vector-msi-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bundle = dir.join("vector.msi");
        std::fs::write(&bundle, b"vector update bundle").unwrap();
        std::fs::write(signature_of(&bundle), TEST_SIG).unwrap();
        let held = locked(TEST_KEY, &bundle).unwrap();
        assert!(std::fs::write(&bundle, b"other").is_err());
        assert!(std::fs::remove_file(&bundle).is_err());
        assert!(std::fs::rename(&dir, dir.with_extension("moved")).is_err());
        assert!(std::fs::read(&bundle).is_ok());
        drop(held);
        std::fs::write(&bundle, b"other").unwrap();
        assert!(locked(TEST_KEY, &bundle).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_bad_signature_is_refused() {
        use base64::Engine;
        let sig = "untrusted comment: signature\nRUTk69fh9IfuQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\ntrusted comment: x\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n";
        let b64 = base64::engine::general_purpose::STANDARD.encode(sig);
        assert!(verify(b"bundle", &b64).is_err());
        assert!(verify(b"bundle", "not base64!").is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_appimage_is_replaced_whole_and_left_runnable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("vector-install-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (app, bundle) = (dir.join("Vector.AppImage"), dir.join("new.AppImage"));
        std::fs::write(&app, b"old").unwrap();
        std::fs::write(&bundle, b"new").unwrap();
        install_at(&bundle, &app).unwrap();
        assert_eq!(std::fs::read(&app).unwrap(), b"new");
        assert_eq!(std::fs::metadata(&app).unwrap().permissions().mode() & 0o777, 0o755);
        assert!(!bundle.exists() && !app.with_extension("update").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn each_install_takes_the_bundle_of_its_own_kind() {
        let base = format!("{}-{}", if cfg!(target_os = "macos") { "darwin" } else { std::env::consts::OS }, std::env::consts::ARCH);
        let entry = |name: &str| serde_json::json!({"url": format!("https://x/{name}"), "signature": "c2ln"});
        let m = serde_json::json!({"platforms": {
            base.clone(): entry("bare"),
            format!("{base}-appimage"): entry("appimage"),
            format!("{base}-deb"): entry("deb"),
            format!("{base}-msi"): entry("msi"),
            format!("{base}-gpui"): entry("gpui"),
        }});
        let url = |kind| asset_for(&m, kind).map(|a| a.url);
        assert_eq!(url(Kind::AppImage).as_deref(), Some("https://x/appimage"));
        assert_eq!(url(Kind::Deb).as_deref(), Some("https://x/deb"));
        assert_eq!(url(Kind::Msi).as_deref(), Some("https://x/msi"));
        // A 0.5 manifest has only the test builds' entry.
        assert_eq!(url(Kind::Nsis).as_deref(), Some("https://x/gpui"));
        // Never another kind's bundle, nor the bare entry older clients read.
        assert_eq!(url(Kind::Rpm), None);
    }
}

//! What each job does, in order, over a `Host` that touches the system. The window and the
//! silent path both run jobs through here, so an update the app starts behaves exactly like
//! one a person clicks through.

use std::path::{Path, PathBuf};

use crate::payload;

pub const APP_EXE: &str = "Vector.exe";
/// The separate uninstaller earlier installers left: Vector is its own uninstaller now.
pub const OLD_UNINSTALLER: &str = "uninstall.exe";

#[derive(Clone, Debug)]
pub enum Job {
    /// A first install or an update over an existing one; `fresh` makes the first-run choices.
    Install { dir: PathBuf, desktop: bool, startup: bool, fresh: bool },
    /// `put_app` puts this installer's app in place when the installed one differs; off when
    /// the installed one is a newer release.
    Repair { dir: PathBuf, clear_images: bool, put_app: bool },
    Uninstall { dir: PathBuf, wipe: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Verify,
    Close,
    Copy,
    Shortcuts,
    Links,
    Notify,
    Images,
    Unlink,
    RemoveApp,
    RemoveData,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Step(usize),
    /// Bytes of the app written so far, and its whole size.
    Copied(u64, u64),
    Finished,
    Failed(Failure),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// The bundled app's signature does not hold: nothing was written.
    Tampered,
    Other(String),
}

pub type Result<T> = std::result::Result<T, String>;

/// Everything a job does to the machine. Windows has the real one; elsewhere a stand-in lets
/// the window be drawn and driven.
pub trait Host: Send + Sync {
    /// Is a Vector from `dir` running?
    fn running(&self, dir: &Path) -> bool;
    /// Ends it: asks first, then insists once `patience` runs out.
    fn close_app(&self, dir: &Path, patience: std::time::Duration) -> Result<()>;
    /// Writes `exe` as the app, calling `progress(written)` as it goes. The old copy may still
    /// be letting go of its file, so this retries for a while.
    fn write_app(&self, dir: &Path, exe: &[u8], progress: &mut dyn FnMut(u64)) -> Result<()>;
    /// Start menu always; desktop when `desktop`. `force` replaces ones that exist.
    fn shortcuts(&self, dir: &Path, desktop: bool, force: bool) -> Result<()>;
    fn links(&self, dir: &Path) -> Result<()>;
    fn notifications(&self, dir: &Path) -> Result<()>;
    /// The Apps & Features entry and the install folder record.
    fn register(&self, dir: &Path, version: &str) -> Result<()>;
    fn startup(&self, dir: &Path, on: bool) -> Result<()>;
    fn clear_images(&self) -> Result<()>;
    /// Shortcuts, links, notification identity, startup entry and the Apps & Features entry.
    fn unregister(&self, dir: &Path) -> Result<()>;
    fn remove_app(&self, dir: &Path) -> Result<()>;
    fn remove_data(&self) -> Result<()>;
    /// Removes the Windows Installer copy `code`, asking for permission when it was installed
    /// for every user.
    fn remove_msi(&self, code: &str) -> Result<()>;
    fn launch(&self, dir: &Path) -> Result<()>;
    /// The release signature of the app last put in place, so a repair can check it later.
    fn app_signature(&self) -> Option<Vec<u8>> {
        None
    }
    fn keep_app_signature(&self, _signature: &[u8]) -> Result<()> {
        Ok(())
    }
}

/// The steps `job` will show, in order. `running` is whether the app was open when it began.
pub fn steps(job: &Job, running: bool, has_payload: bool) -> Vec<Step> {
    let mut out = Vec::new();
    match job {
        Job::Install { .. } => {
            out.push(Step::Verify);
            if running {
                out.push(Step::Close);
            }
            out.extend([Step::Copy, Step::Shortcuts, Step::Links, Step::Notify]);
        }
        Job::Repair { clear_images, .. } => {
            if has_payload {
                out.push(Step::Verify);
            }
            if running {
                out.push(Step::Close);
            }
            if has_payload {
                out.push(Step::Copy);
            }
            out.extend([Step::Shortcuts, Step::Links, Step::Notify]);
            if *clear_images {
                out.push(Step::Images);
            }
        }
        Job::Uninstall { wipe, .. } => {
            if running {
                out.push(Step::Close);
            }
            out.extend([Step::Unlink, Step::RemoveApp]);
            if *wipe {
                out.push(Step::RemoveData);
            }
        }
    }
    out
}

/// How a run finds its app and how long it waits on an open Vector.
pub struct Ctx<'a> {
    /// The app this run puts in place: none when Vector runs as its own uninstaller.
    pub app: Option<&'a payload::Bundle>,
    /// The key the bundled app must be signed with (`payload::RELEASE_KEY`).
    pub key: &'a str,
    /// The installed version a repair re-registers when it has no app of its own to put in place.
    pub existing_version: Option<&'a str>,
    /// How long an open Vector gets to close itself before it is ended: the in-app updater's
    /// copy is already on its way out, a person who asked to close it is waiting.
    pub patience: std::time::Duration,
    /// An .msi install this one takes over from.
    pub old_msi: Option<&'a str>,
}

/// Runs `job`, reporting each step and the copy's progress through `emit`.
pub fn run(job: &Job, host: &dyn Host, ctx: &Ctx, emit: &mut dyn FnMut(Event)) {
    let Ctx { app, key, existing_version, patience, old_msi } = *ctx;
    let dir = match job {
        Job::Install { dir, .. } | Job::Repair { dir, .. } | Job::Uninstall { dir, .. } => dir.as_path(),
    };
    let bundled = app;
    let running = host.running(dir);
    let plan = steps(job, running, bundled.is_some());
    // Without an app of its own (Vector run as its uninstaller), a repair can check the installed
    // copy against its signature, but not put back a missing or damaged one.
    if matches!(job, Job::Repair { .. }) && bundled.is_none() {
        let on_disk = std::fs::read(dir.join(APP_EXE)).ok().filter(|b| b.starts_with(b"MZ"));
        let Some(on_disk) = on_disk else {
            emit(Event::Failed(Failure::Other("Vector's app file is missing. Run the Vector setup again to put it back.".into())));
            return;
        };
        if host.app_signature().is_some_and(|sig| payload::verify(&on_disk, &sig, key).is_err()) {
            emit(Event::Failed(Failure::Other("Vector's app file is damaged. Run the Vector setup again to repair it.".into())));
            return;
        }
    }
    let mut exe: Option<Vec<u8>> = None;
    for (i, step) in plan.iter().enumerate() {
        emit(Event::Step(i));
        let done = match step {
            Step::Verify => match bundled.as_ref().map(|p| p.open(key)) {
                Some(Ok(bytes)) => {
                    exe = Some(bytes);
                    Ok(())
                }
                None => Err(Failure::Other("this run carries no app".into())),
                Some(Err(payload::Error::Unpack)) => Err(Failure::Other("the unpacked app could not be read".into())),
                Some(Err(_)) => Err(Failure::Tampered),
            },
            Step::Close => host.close_app(dir, patience).map_err(Failure::Other),
            Step::Copy => {
                let bytes = exe.as_deref().unwrap_or_default();
                let total = bytes.len() as u64;
                let replace = match job {
                    // A repair only puts the app back when it is missing or not this release's.
                    Job::Repair { put_app, .. } => {
                        let on_disk = std::fs::read(dir.join(APP_EXE)).ok();
                        on_disk.as_deref().is_none_or(|b| b.len() < 2 || &b[..2] != b"MZ") || (*put_app && on_disk.as_deref() != Some(bytes))
                    }
                    _ => true,
                };
                // Declining the permission prompt leaves the old copy listed beside this one: no reason to stop.
                if let (Job::Install { .. }, Some(code)) = (job, old_msi) {
                    let _ = host.remove_msi(code);
                }
                let wrote = if replace {
                    emit(Event::Copied(0, total));
                    host.write_app(dir, bytes, &mut |n| emit(Event::Copied(n, total)))
                } else {
                    Ok(())
                };
                // What is on disk now is this run's checked app.
                let wrote = wrote.and_then(|()| match (bundled, &exe) {
                    (Some(app), Some(_)) => host.keep_app_signature(&app.signature),
                    _ => Ok(()),
                });
                emit(Event::Copied(total, total));
                wrote.map_err(Failure::Other)
            }
            Step::Shortcuts => match job {
                Job::Install { desktop, fresh, .. } => host.shortcuts(dir, *desktop && *fresh, false),
                _ => host.shortcuts(dir, true, true),
            }
            .map_err(Failure::Other),
            Step::Links => host.links(dir).map_err(Failure::Other),
            Step::Notify => {
                let version = bundled.as_ref().filter(|_| exe.is_some()).map(|p| p.manifest.version.as_str()).or(existing_version).unwrap_or("");
                host.notifications(dir)
                    .and_then(|()| host.register(dir, version))
                    .and_then(|()| match job {
                        Job::Install { startup, fresh: true, .. } => host.startup(dir, *startup),
                        _ => Ok(()),
                    })
                    .map_err(Failure::Other)
            }
            Step::Images => host.clear_images().map_err(Failure::Other),
            Step::Unlink => host.unregister(dir).map_err(Failure::Other),
            Step::RemoveApp => old_msi.map_or(Ok(()), |code| host.remove_msi(code)).and_then(|()| host.remove_app(dir)).map_err(Failure::Other),
            Step::RemoveData => host.remove_data().map_err(Failure::Other),
        };
        if let Err(failure) = done {
            emit(Event::Failed(failure));
            return;
        }
    }
    emit(Event::Finished);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Log {
        calls: Mutex<Vec<String>>,
        running: bool,
        signature: Option<Vec<u8>>,
    }

    impl Log {
        fn note(&self, s: impl Into<String>) -> Result<()> {
            self.calls.lock().unwrap().push(s.into());
            Ok(())
        }
        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl Host for Log {
        fn running(&self, _: &Path) -> bool {
            self.running
        }
        fn close_app(&self, _: &Path, _: std::time::Duration) -> Result<()> {
            self.note("close")
        }
        fn write_app(&self, _: &Path, exe: &[u8], progress: &mut dyn FnMut(u64)) -> Result<()> {
            progress(exe.len() as u64);
            self.note(format!("app {}", exe.len()))
        }
        fn shortcuts(&self, _: &Path, desktop: bool, force: bool) -> Result<()> {
            self.note(format!("shortcuts desktop={desktop} force={force}"))
        }
        fn links(&self, _: &Path) -> Result<()> {
            self.note("links")
        }
        fn notifications(&self, _: &Path) -> Result<()> {
            self.note("notifications")
        }
        fn register(&self, _: &Path, version: &str) -> Result<()> {
            self.note(format!("register {version}"))
        }
        fn startup(&self, _: &Path, on: bool) -> Result<()> {
            self.note(format!("startup {on}"))
        }
        fn clear_images(&self) -> Result<()> {
            self.note("images")
        }
        fn unregister(&self, _: &Path) -> Result<()> {
            self.note("unregister")
        }
        fn remove_app(&self, _: &Path) -> Result<()> {
            self.note("remove app")
        }
        fn remove_data(&self) -> Result<()> {
            self.note("remove data")
        }
        fn remove_msi(&self, code: &str) -> Result<()> {
            self.note(format!("remove msi {code}"))
        }
        fn launch(&self, _: &Path) -> Result<()> {
            self.note("launch")
        }
        fn app_signature(&self) -> Option<Vec<u8>> {
            self.signature.clone()
        }
        fn keep_app_signature(&self, signature: &[u8]) -> Result<()> {
            self.note(format!("signature {}", signature.len()))
        }
    }

    fn installer(signature: &str) -> payload::Bundle {
        let manifest = payload::Manifest { version: "0.6.0".into(), arch: "x64".into(), exe_len: 20, packed_len: 0, sig_len: 0, chunks: Vec::new() };
        payload::Bundle { manifest, signature: signature.as_bytes().to_vec(), exe: payload::Exe::Bytes(b"vector update bundle".to_vec()) }
    }

    fn drive(job: &Job, host: &Log, file: Option<&payload::Bundle>) -> Vec<Event> {
        let mut events = Vec::new();
        let ctx = Ctx { app: file, key: payload::RELEASE_KEY, existing_version: Some("0.5.2"), patience: std::time::Duration::ZERO, old_msi: None };
        run(job, host, &ctx, &mut |e| events.push(e));
        events
    }

    #[test]
    fn a_tampered_app_writes_nothing() {
        let host = Log::default();
        // Signed by the test key, which the release key does not accept.
        let file = installer(crate::payload::tests::SIG);
        let job = Job::Install { dir: "C:/V".into(), desktop: true, startup: false, fresh: true };
        let events = drive(&job, &host, Some(&file));
        assert_eq!(events.last(), Some(&Event::Failed(Failure::Tampered)));
        assert!(host.calls().is_empty());
    }

    #[test]
    fn an_msi_copy_goes_before_this_one_is_written() {
        let host = Log::default();
        let file = installer(crate::payload::tests::SIG);
        let job = Job::Install { dir: "C:/V".into(), desktop: false, startup: false, fresh: false };
        let ctx = Ctx { app: Some(&file), key: crate::payload::tests::KEY, existing_version: Some("0.5.2"), patience: std::time::Duration::ZERO, old_msi: Some("{X}") };
        run(&job, &host, &ctx, &mut |_| {});
        assert_eq!(host.calls()[..2], ["remove msi {X}", "app 20"]);
    }

    #[test]
    fn a_signed_app_installs_step_by_step() {
        let host = Log::default();
        let file = installer(crate::payload::tests::SIG);
        let job = Job::Install { dir: "C:/V".into(), desktop: true, startup: true, fresh: true };
        let mut events = Vec::new();
        let ctx = Ctx { app: Some(&file), key: crate::payload::tests::KEY, existing_version: None, patience: std::time::Duration::ZERO, old_msi: None };
        run(&job, &host, &ctx, &mut |e| events.push(e));
        assert_eq!(events.last(), Some(&Event::Finished));
        assert_eq!(
            host.calls(),
            ["app 20", "signature 376", "shortcuts desktop=true force=false", "links", "notifications", "register 0.6.0", "startup true"]
        );
        // An update keeps the person's shortcuts and startup choice as they are.
        let host = Log::default();
        let job = Job::Install { dir: "C:/V".into(), desktop: true, startup: true, fresh: false };
        run(&job, &host, &ctx, &mut |_| {});
        assert!(host.calls().contains(&"shortcuts desktop=false force=false".to_string()));
        assert!(!host.calls().iter().any(|c| c.starts_with("startup")));
    }

    #[test]
    fn an_installer_with_no_app_cannot_install() {
        let host = Log::default();
        let job = Job::Install { dir: "C:/V".into(), desktop: true, startup: false, fresh: true };
        let events = drive(&job, &host, None);
        assert!(matches!(events.last(), Some(Event::Failed(Failure::Other(_)))));
        assert!(host.calls().is_empty());
    }

    #[test]
    fn uninstall_closes_first_and_keeps_data_unless_asked() {
        let host = Log { running: true, ..Default::default() };
        let events = drive(&Job::Uninstall { dir: "C:/V".into(), wipe: false }, &host, None);
        assert_eq!(events.last(), Some(&Event::Finished));
        assert_eq!(host.calls(), ["close", "unregister", "remove app"]);

        let host = Log::default();
        drive(&Job::Uninstall { dir: "C:/V".into(), wipe: true }, &host, None);
        assert_eq!(host.calls(), ["unregister", "remove app", "remove data"]);
    }

    #[test]
    fn a_repair_without_an_app_re_registers_the_installed_version() {
        let host = Log::default();
        let dir = std::env::temp_dir().join(format!("vector-setup-repair-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(APP_EXE), b"MZ app").unwrap();
        let events = drive(&Job::Repair { dir: dir.clone(), clear_images: true, put_app: true }, &host, None);
        assert_eq!(events.last(), Some(&Event::Finished));
        assert_eq!(host.calls(), ["shortcuts desktop=true force=true", "links", "notifications", "register 0.5.2", "images"]);
        // Damaged: its bytes no longer match the signature kept at install.
        let host = Log { signature: Some(crate::payload::tests::SIG.as_bytes().to_vec()), ..Log::default() };
        let ctx = Ctx { app: None, key: crate::payload::tests::KEY, existing_version: Some("0.5.2"), patience: std::time::Duration::ZERO, old_msi: None };
        let mut events = Vec::new();
        run(&Job::Repair { dir: dir.clone(), clear_images: false, put_app: true }, &host, &ctx, &mut |e| events.push(e));
        assert!(matches!(events.last(), Some(Event::Failed(Failure::Other(_)))), "a damaged app is not called repaired");
        assert!(host.calls().is_empty());
        std::fs::remove_file(dir.join(APP_EXE)).unwrap();
        let events = drive(&Job::Repair { dir: dir.clone(), clear_images: false, put_app: true }, &host, None);
        assert!(matches!(events.last(), Some(Event::Failed(Failure::Other(_)))), "a missing app can't be repaired without one");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn steps_match_what_runs() {
        let job = Job::Install { dir: "C:/V".into(), desktop: true, startup: false, fresh: false };
        assert_eq!(steps(&job, true, true), [Step::Verify, Step::Close, Step::Copy, Step::Shortcuts, Step::Links, Step::Notify]);
        assert_eq!(steps(&job, false, true), [Step::Verify, Step::Copy, Step::Shortcuts, Step::Links, Step::Notify]);
    }
}

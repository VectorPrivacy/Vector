//! What Vector runs as when started with `--setup` (by the setup file) or `--uninstall`
//! (from Apps & Features): the same exe installs, repairs and removes itself.

use std::path::PathBuf;
use std::time::Duration;

use crate::engine::{self, Event, Job};
use crate::{args, payload, sys, ui};

/// Setup mode, if `argv` (without the program name) asks for it: the exit code to end with.
/// `fonts`: Inter's four weights, when the caller carries them already.
pub fn dispatch(argv: &[String], fonts: Option<Vec<std::borrow::Cow<'static, [u8]>>>) -> Option<i32> {
    let (first, rest) = argv.split_first()?;
    let app = match first.as_str() {
        "--setup" => Some(std::env::current_exe().ok().and_then(payload::Bundle::beside)),
        "--uninstall" => Some(None),
        _ => None,
    }?;
    Some(run(rest, app, fonts))
}

/// Runs setup over `app`, the copy of Vector to put in place; `None` uninstalls.
pub fn run(argv: &[String], app: Option<payload::Bundle>, fonts: Option<Vec<std::borrow::Cow<'static, [u8]>>>) -> i32 {
    let args = args::parse(argv);
    let survey = sys::survey(app);
    let has_app = survey.app.is_some();

    // An installed exe can't remove its own file while it runs: it hands over to a copy in Temp.
    #[cfg(windows)]
    if !has_app && args.from.is_none() {
        if let Some(code) = hand_over(argv) {
            return code;
        }
    }

    let dir = args.dir.clone().or(args.from.clone()).map(PathBuf::from);
    if args.silent {
        let code = silent(&survey, dir, has_app, args.relaunch);
        #[cfg(windows)]
        if args.from.is_some() {
            forget_self();
        }
        return code;
    }
    #[cfg(windows)]
    let on_quit: Option<fn()> = args.from.is_some().then_some(forget_self as fn());
    #[cfg(not(windows))]
    let on_quit: Option<fn()> = None;
    ui::run(ui::Start { fonts, survey, dir, modify: args.modify, relaunch: args.relaunch, on_quit });
    0
}

/// `/P` (the in-app updater) or `/S` (a quiet uninstall): no window, the same steps.
fn silent(survey: &sys::Survey, dir: Option<PathBuf>, has_app: bool, relaunch: bool) -> i32 {
    let dir = dir.or_else(|| survey.existing.as_ref().map(|e| PathBuf::from(&e.dir))).unwrap_or_else(|| survey.default_dir.clone());
    let job = if has_app {
        Job::Install { dir: dir.clone(), desktop: true, startup: false, fresh: survey.existing.is_none() }
    } else {
        Job::Uninstall { dir: dir.clone(), wipe: false }
    };
    let ctx = engine::Ctx {
        app: survey.app.as_ref(),
        key: survey.key,
        existing_version: survey.existing.as_ref().map(|e| e.version.as_str()),
        // The updater's copy is already quitting: give it time to finish writing.
        patience: Duration::from_secs(20),
        old_msi: survey.existing.as_ref().and_then(|e| e.msi.as_deref()),
    };
    let mut code = 1;
    engine::run(&job, &*survey.host, &ctx, &mut |e| match e {
        Event::Finished => code = 0,
        Event::Failed(f) => eprintln!("vector-setup: {f:?}"),
        _ => {}
    });
    // A failed update left the old copy in place, and the app that asked has already quit.
    if relaunch && has_app {
        let _ = survey.host.launch(&dir);
    }
    code
}

/// Runs this uninstall again from a copy in Temp, so the folder Vector lives in can go.
#[cfg(windows)]
fn hand_over(argv: &[String]) -> Option<i32> {
    let me = std::env::current_exe().ok()?;
    let from = me.parent()?.to_path_buf();
    // One fixed name, so Windows keeps one Prefetch entry for it, not one per run.
    let fixed = std::env::temp_dir().join("vector-uninstall.exe");
    let temp = if std::fs::copy(&me, &fixed).is_ok() {
        fixed
    } else {
        let spare = std::env::temp_dir().join(format!("vector-uninstall-{}.exe", std::process::id()));
        std::fs::copy(&me, &spare).ok()?;
        spare
    };
    let mut cmd = std::process::Command::new(&temp);
    cmd.arg("--uninstall").args(argv).arg(format!("--from={}", from.display()));
    // Exits at once: the original file must be free for the copy to delete it.
    cmd.spawn().ok()?;
    Some(0)
}

/// The Temp copy deletes itself once it has exited. A fresh exe can stay open a while after
/// (an antivirus scan), so the delete retries for up to a minute.
#[cfg(windows)]
fn forget_self() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    if let Ok(me) = std::env::current_exe() {
        let me = me.display().to_string();
        let script = format!(
            "/C for /l %i in (1,1,30) do @(ping -n 3 127.0.0.1 >nul & del /f /q \"{me}\" 2>nul & if not exist \"{me}\" exit /b 0)"
        );
        let _ = std::process::Command::new("cmd").raw_arg(script).creation_flags(CREATE_NO_WINDOW).spawn();
    }
}

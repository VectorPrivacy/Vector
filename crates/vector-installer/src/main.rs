// No console behind the window; the silent path reports through its exit code.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod ui;

use std::path::PathBuf;
use std::time::Duration;

use vector_installer::engine::{self, Event, Job};
use vector_installer::{args, payload, sys};

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = args::parse(&argv);
    let survey = sys::survey();
    let has_app = payload::find(&survey.installer).is_ok();

    // The uninstaller can't remove its own file while it runs: it hands over to a copy in Temp.
    #[cfg(windows)]
    if !has_app && args.from.is_none() {
        if let Some(code) = hand_over(&argv) {
            std::process::exit(code);
        }
    }

    let dir = args.dir.clone().or(args.from.clone()).map(PathBuf::from);
    if args.silent {
        let code = silent(&survey, dir, has_app, args.relaunch);
        #[cfg(windows)]
        if args.from.is_some() {
            forget_self();
        }
        std::process::exit(code);
    }
    #[cfg(windows)]
    let on_quit: Option<fn()> = args.from.is_some().then_some(forget_self as fn());
    #[cfg(not(windows))]
    let on_quit: Option<fn()> = None;
    ui::run(ui::Start { survey, dir, modify: args.modify, relaunch: args.relaunch, on_quit });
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
        installer: &survey.installer,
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
    if code == 0 && relaunch && has_app {
        let _ = survey.host.launch(&dir);
    }
    code
}

/// Runs this uninstaller again from Temp, so the folder it lives in can go.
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
    cmd.args(argv).arg(format!("--from={}", from.display()));
    // Exits at once: the original file must be free for the copy to delete it.
    cmd.spawn().ok()?;
    Some(0)
}

/// The Temp copy deletes itself once it has exited.
#[cfg(windows)]
fn forget_self() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    if let Ok(me) = std::env::current_exe() {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "ping", "127.0.0.1", "-n", "3", ">", "nul", "&", "del", "/f", "/q"])
            .arg(&me)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

//! File pickers: the system's, except under Gamescope, which would never show it.

use std::path::{Path, PathBuf};

use anyhow::Result;
use futures::channel::oneshot;
use gpui::{App, PathPromptOptions};

pub fn paths(cx: &App, options: PathPromptOptions) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>> {
    #[cfg(target_os = "linux")]
    if crate::steam::game_mode() {
        let mode = if options.directories && !options.files {
            "folder"
        } else if options.multiple {
            "open-many"
        } else {
            "open"
        };
        let title = options.prompt.map(|p| p.to_string()).unwrap_or_else(|| crate::t::dialog_open().to_string());
        let mut args = vec![mode.into(), title, crate::t::dialog_open().to_string(), crate::t::dialog_cancel().to_string(), home(), String::new()];
        for (name, extensions) in options.filters.into_iter().flatten() {
            args.push(name.to_string());
            args.push(extensions.join(","));
        }
        return ours(cx, args, Some);
    }
    cx.prompt_for_paths(options)
}

pub fn new_path(cx: &App, directory: &Path, suggested_name: Option<&str>) -> oneshot::Receiver<Result<Option<PathBuf>>> {
    #[cfg(target_os = "linux")]
    if crate::steam::game_mode() {
        let folder = if directory.is_dir() { directory.to_string_lossy().into_owned() } else { home() };
        let save = crate::t::dialog_save().to_string();
        let args = vec!["save".into(), save.clone(), save, crate::t::dialog_cancel().to_string(), folder, suggested_name.unwrap_or_default().to_string()];
        return ours(cx, args, |paths| paths.into_iter().next());
    }
    cx.prompt_for_new_path(directory, suggested_name)
}

#[cfg(target_os = "linux")]
fn home() -> String {
    std::env::var("HOME").unwrap_or_default() // i18n-exempt: environment name
}

/// Runs the helper's chooser and waits for it off the main thread.
#[cfg(target_os = "linux")]
fn ours<T: Send + 'static>(cx: &App, args: Vec<String>, take: impl FnOnce(Vec<PathBuf>) -> Option<T> + Send + 'static) -> oneshot::Receiver<Result<Option<T>>> {
    use std::os::unix::ffi::OsStringExt;
    let (tx, rx) = oneshot::channel();
    let spawned = crate::thread::Builder::new().name("file-picker".into()).spawn(move || {
        let answer = crate::miniapp::picker_command()
            .and_then(|mut cmd| cmd.arg("--pick").args(args).output().map_err(|e| e.to_string())) // i18n-exempt: argument
            .map_err(anyhow::Error::msg)
            .and_then(|out| match out.status.code() {
                Some(0) => Ok(take(out.stdout.split(|&b| b == 0).filter(|p| !p.is_empty()).map(|p| std::ffi::OsString::from_vec(p.to_vec()).into()).collect())),
                Some(1) => Ok(None),
                _ => Err(anyhow::anyhow!("file chooser failed: {}", out.status)), // i18n-exempt: developer error
            });
        let _ = tx.send(answer);
    });
    if let Err(e) = spawned {
        log::warn!("[pick] no thread: {e}");
    }
    cx.held_prompt(rx)
}

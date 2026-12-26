//! Files an image or svg names, on a platform without `std::fs`: the app hands over a reader
//! for its own store, answering on a channel so the asset future stays `Send`.

use std::path::Path;
use std::sync::OnceLock;

use futures::channel::oneshot;

/// Starts reading the named file (a path, or an asset name the reader claims), or declines.
pub type Reader = fn(&str) -> Option<oneshot::Receiver<Result<Vec<u8>, String>>>;

static READER: OnceLock<Reader> = OnceLock::new();

/// Called once at startup by a platform without `std::fs`.
pub fn set_reader(reader: Reader) {
    let _ = READER.set(reader);
}

/// The reader's answer for `name`, or None when it declines (or there is none).
pub(crate) fn start(name: &str) -> Option<oneshot::Receiver<Result<Vec<u8>, String>>> {
    READER.get().and_then(|r| r(name))
}

pub(crate) async fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let Some(rx) = start(&path.to_string_lossy()) else { return std::fs::read(path) };
    match rx.await {
        Ok(Ok(bytes)) => Ok(bytes),
        Ok(Err(e)) => Err(std::io::Error::new(std::io::ErrorKind::NotFound, e)),
        Err(_) => Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "reader gone")),
    }
}

/// Takes a dropped file's name and bytes and answers with the path it is held under.
pub type DropHolder = fn(&str, Vec<u8>) -> std::path::PathBuf;

static DROP_HOLDER: OnceLock<DropHolder> = OnceLock::new();

/// Called once at startup by an app that accepts dropped files where they have no path.
pub fn set_drop_holder(holder: DropHolder) {
    let _ = DROP_HOLDER.set(holder);
}

/// The app's holder for dropped files, if it set one.
pub fn drop_holder() -> Option<DropHolder> {
    DROP_HOLDER.get().copied()
}

/// Opens a file picker for the options, inside the tap that asked, and answers with each
/// picked file held where a path would be.
pub type PathPrompt =
    fn(&crate::PathPromptOptions) -> oneshot::Receiver<anyhow::Result<Option<Vec<std::path::PathBuf>>>>;

static PATH_PROMPT: OnceLock<PathPrompt> = OnceLock::new();

/// Called once at startup by an app that can hold picked files where they have no path.
pub fn set_path_prompt(prompt: PathPrompt) {
    let _ = PATH_PROMPT.set(prompt);
}

/// The app's file picker, if it set one.
pub fn path_prompt() -> Option<PathPrompt> {
    PATH_PROMPT.get().copied()
}

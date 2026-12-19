//! Your clips and screenshots, newest first: the Capture tab's library.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use gpui::{Context, RenderImage};

use super::Overlay;

/// How many the tab shows.
const SHOWN: usize = 12;
/// A screenshot's tile picture, at most this many pixels a side.
const TILE_PX: u32 = 360;

pub struct Capture {
    pub path: PathBuf,
    pub video: bool,
    at: SystemTime,
    /// `None` until read; then the picture, if the file has one.
    pub thumb: Option<Option<Arc<RenderImage>>>,
}

fn ext_of(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// The newest captures in both folders. Blocking.
fn scan() -> Vec<Capture> {
    let mut found = Vec::new();
    for (dir, video) in [(crate::capture::clips_dir(), true), (crate::capture::shots_dir(), false)] {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let path = e.path();
            let ext = ext_of(&path);
            let kind = if video { crate::video::EXTENSIONS.contains(&ext.as_str()) } else { crate::formats::drawn(&ext) };
            let Ok(meta) = e.metadata() else { continue };
            if kind && meta.is_file() {
                found.push(Capture { path, video, at: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), thumb: None });
            }
        }
    }
    found.sort_by(|a, b| b.at.cmp(&a.at));
    found.truncate(SHOWN);
    found
}

/// A tile-sized picture: a clip's first frame, a screenshot scaled down. Blocking.
fn thumb(path: &Path, video: bool) -> Option<Arc<RenderImage>> {
    if video {
        return crate::video::poster(path, 0.6);
    }
    let bytes = std::fs::read(path).ok()?;
    crate::media::decode(&bytes, &ext_of(path), (TILE_PX, TILE_PX)).map(|(i, _, _)| Arc::new(i))
}

/// Where clips and screenshots go, as a person finds them: `Movies › Vector Clips`.
pub fn folders() -> &'static (String, String) {
    static SHOWN: std::sync::OnceLock<(String, String)> = std::sync::OnceLock::new();
    SHOWN.get_or_init(|| (shown_dir(&crate::capture::clips_dir()), shown_dir(&crate::capture::shots_dir())))
}

fn shown_dir(dir: &Path) -> String {
    let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match dir.parent() {
        Some(parent) => format!("{} › {}", name(parent), name(dir)), // i18n-exempt: a path
        None => name(dir),
    }
}

impl Overlay {
    /// Re-reads both folders, keeping the pictures already made, then makes the missing ones
    /// one at a time so each tile fills in as it's ready.
    pub(super) fn load_library(&mut self, cx: &mut Context<Self>) {
        self.library_fresh = true;
        cx.spawn(async move |this, cx| {
            let mut found = cx.background_executor().spawn(async { scan() }).await;
            let missing = this
                .update(cx, |o, cx| {
                    let old = o.library.take().unwrap_or_default();
                    for c in &mut found {
                        if let Some(was) = old.iter().find(|o| o.path == c.path) {
                            c.thumb = was.thumb.clone();
                        }
                    }
                    let missing: Vec<(PathBuf, bool)> = found.iter().filter(|c| c.thumb.is_none()).map(|c| (c.path.clone(), c.video)).collect();
                    o.library = Some(found);
                    cx.notify();
                    missing
                })
                .unwrap_or_default();
            for (path, video) in missing {
                let made = cx.background_executor().spawn({
                    let path = path.clone();
                    async move { thumb(&path, video) }
                });
                let made = made.await;
                let alive = this.update(cx, |o, cx| {
                    if let Some(c) = o.library.as_mut().and_then(|l| l.iter_mut().find(|c| c.path == path)) {
                        c.thumb = Some(made);
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    return;
                }
            }
        })
        .detach();
    }
}

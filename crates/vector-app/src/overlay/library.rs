//! Your clips and screenshots, newest first: the Capture tab's library.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use futures::StreamExt as _;
use gpui::{Context, RenderImage};

use super::Overlay;

/// How many the tab shows.
const SHOWN: usize = 12;
/// A tile's picture, at most this many pixels a side.
const TILE_PX: u32 = 360;
/// Tiles read at once, few enough to leave a running game its cores.
const AT_ONCE: usize = 3;

pub struct Capture {
    pub path: PathBuf,
    pub video: bool,
    at: SystemTime,
    /// `None` until read; then the picture, if the file has one.
    pub thumb: Option<Option<Arc<RenderImage>>>,
    /// When it was taken, as its tile says it.
    pub when: gpui::SharedString,
}

pub(super) fn ext_of(path: &Path) -> String {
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
                found.push(Capture { path, video, at: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), thumb: None, when: Default::default() });
            }
        }
    }
    found.sort_by(|a, b| b.at.cmp(&a.at));
    found.truncate(SHOWN);
    found
}

/// A tile-sized picture: a clip's first frame or a screenshot, scaled down. Blocking.
fn thumb(path: &Path, video: bool) -> Option<Arc<RenderImage>> {
    if video {
        return crate::video::poster_within(path, (TILE_PX, TILE_PX));
    }
    let bytes = std::fs::read(path).ok()?;
    crate::media::decode(&bytes, &ext_of(path), (TILE_PX, TILE_PX)).map(|(i, _, _)| Arc::new(i))
}

/// A capture's age on its tile: the time of day within a day, then days, weeks, months, years ago.
fn when(at: SystemTime, now: SystemTime) -> gpui::SharedString {
    use crate::t;
    const DAY: u64 = 86_400;
    let secs = now.duration_since(at).map_or(0, |d| d.as_secs());
    let days = (secs / DAY) as i64;
    match days {
        0 => {
            let ms = at.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
            crate::data::clock(ms).into()
        }
        1..7 => t::time_ago_days(days),
        7..30 => t::time_ago_weeks(days / 7),
        30..365 => t::time_ago_months(days / 30),
        _ => t::time_ago_years(days / 365),
    }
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
    /// newest first, each tile filling in as it's ready.
    pub(super) fn load_library(&mut self, cx: &mut Context<Self>) {
        self.library_fresh = true;
        cx.spawn(async move |this, cx| {
            let mut found = cx.background_executor().spawn(async { scan() }).await;
            let missing = this
                .update(cx, |o, cx| {
                    let old = o.library.take().unwrap_or_default();
                    let now = SystemTime::now();
                    for c in &mut found {
                        c.when = when(c.at, now);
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
            let reads = cx.background_executor().clone();
            let mut made = futures::stream::iter(missing)
                .map(move |(path, video)| reads.spawn(async move { (thumb(&path, video), path) }))
                .buffer_unordered(AT_ONCE);
            while let Some((picture, path)) = made.next().await {
                let alive = this.update(cx, |o, cx| {
                    if let Some(c) = o.library.as_mut().and_then(|l| l.iter_mut().find(|c| c.path == path)) {
                        c.thumb = Some(picture);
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    #[test]
    fn a_capture_older_than_a_day_says_how_long_ago_in_the_unit_that_fits() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let ago = |days: u64| super::when(now - Duration::from_secs(days * 86_400 + 60), now).to_string();
        assert_eq!(ago(1), "1 day ago");
        assert_eq!(ago(6), "6 days ago");
        assert_eq!(ago(14), "2 weeks ago");
        assert_eq!(ago(65), "2 months ago");
        assert_eq!(ago(400), "1 year ago");
        assert!(!super::when(now - Duration::from_secs(3600), now).contains("ago"));
    }
}

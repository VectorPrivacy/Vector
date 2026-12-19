//! Where overlays go: one over each open game, on whatever surface its platform composites.

use std::sync::Mutex;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::App;

static CHANGED: Mutex<Option<mpsc::UnboundedSender<()>>> = Mutex::new(None);

/// Keeps the overlays matched to the open games from now on.
pub fn start(cx: &mut App) {
    let (tx, mut rx) = mpsc::unbounded();
    *CHANGED.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
    cx.spawn(async move |cx| {
        while rx.next().await.is_some() {
            while let Ok(Some(())) = rx.try_next() {}
            cx.update(sync);
        }
    })
    .detach();
}

/// A game opened, closed or moved seats: from any thread.
pub fn changed() {
    if let Some(tx) = CHANGED.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = tx.unbounded_send(());
    }
}

/// Matches the overlays to the games open now.
pub fn sync(cx: &mut App) {
    let games = crate::miniapp::presence::overlays();
    #[cfg(target_os = "linux")]
    let live = crate::miniapp::overlay::sync(games, cx);
    #[cfg(not(target_os = "linux"))]
    let live = {
        let _ = (games, cx);
        false
    };
    crate::backend::notify::set_game_overlay(live);
}

/// The summon shortcut changed.
pub fn rebind() {
    #[cfg(target_os = "linux")]
    crate::miniapp::overlay::rebind();
}

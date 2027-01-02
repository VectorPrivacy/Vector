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
        // A game opened before the overlays were linked changed nothing they heard.
        cx.update(sync);
        while rx.next().await.is_some() {
            while rx.try_recv().is_ok() {}
            cx.update(sync);
        }
    })
    .detach();
}

/// Lets go of the app `start` was given, on its own thread.
#[cfg(test)]
pub fn stop() {
    CHANGED.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// A game opened, closed or moved seats: from any thread.
pub fn changed() {
    if let Some(tx) = CHANGED.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = tx.unbounded_send(());
    }
}

/// Matches the overlays to the games open now.
pub fn sync(cx: &mut App) {
    let mut games = crate::miniapp::presence::overlays();
    games.extend(crate::programs::games());
    if super::SUPPORTED {
        switched_on(&mut games);
    }
    let programs = crate::programs::sync(&games, cx);
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let live = crate::miniapp::overlay::sync(games, cx);
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    let live = {
        let _ = games;
        false
    };
    #[cfg(any(target_os = "android", target_family = "wasm"))]
    {
        let open = super::app().and_then(|a| a.upgrade()).is_some_and(|a| a.read(cx).covers_game());
        crate::miniapp::set_phone_up(!crate::miniapp::presence::overlays().is_empty() && !open);
    }
    crate::backend::notify::set_game_overlay(live || programs);
}

/// Drops the games whose overlay is off; every host then tears down what it had over them.
fn switched_on(games: &mut Vec<super::Game>) {
    let saved = super::saved();
    let mut new = false;
    for g in games.iter() {
        new |= saved.borrow_mut().note(g.switch_keys()[0], &g.name);
    }
    if new {
        saved.borrow().save();
    }
    games.retain(|g| saved.borrow().covers(&g.switch_keys()) || super::ask::waiting(&g.label));
}

/// The summon shortcut changed.
pub fn rebind() {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    crate::miniapp::overlay::rebind();
    crate::programs::rebind();
}

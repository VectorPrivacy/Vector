//! Quitting while Vector is doing something that shouldn't be cut short (`vector_core::critical`):
//! the user is asked first, and the OS is told to hold a logout or shutdown where it can be.

use gpui::App;
use serde_json::Value;
use vector_core::critical::{self, Work};

use crate::t;

/// Tells the client, and Android's service, each time such work starts or ends.
pub fn watch() {
    // spawn-detached: quitting is the process's business, whoever is signed in.
    vector_core::rt::spawn(async {
        let mut work = critical::changes();
        loop {
            let held = *work.borrow_and_update();
            #[cfg(target_os = "android")]
            crate::android::work_service(held.is_some());
            crate::backend::emit("critical_work", held.is_some());
            if work.changed().await.is_err() {
                return;
            }
        }
    });
}

/// Whether a quit has to wait for the user's answer, which it then asks for.
pub fn holds() -> bool {
    let held = critical::held().is_some();
    if held {
        crate::backend::emit("quit_held", Value::Null);
    }
    held
}

fn reason(work: Work) -> gpui::SharedString {
    match work {
        Work::RelayMove => t::quit_held_reason(),
    }
}

/// Has the OS hold, or stop holding, what would end the app, and the computer from sleeping.
pub fn sync(cx: &mut App) {
    use std::cell::RefCell;
    thread_local! {
        static AWAKE: RefCell<Option<gpui::Task<()>>> = const { RefCell::new(None) };
    }
    let why = critical::held().map(reason);
    cx.set_quit_hold(why.as_deref());
    let awake = why.map(|why| {
        let asked = cx.prevent_idle_sleep(&why);
        cx.spawn(async move |_| {
            // Held by the task: dropping it lets the computer sleep again.
            let _guard = asked.await.ok();
            std::future::pending::<()>().await
        })
    });
    AWAKE.with(|a| *a.borrow_mut() = awake);
}

/// Quit though the work isn't done.
pub fn quit_anyway(window: &mut gpui::Window, cx: &mut App) {
    cx.set_quit_hold(None);
    crate::winstate::save(window, cx);
    cx.quit();
}

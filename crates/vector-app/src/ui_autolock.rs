//! Auto-lock's clock over the live account: input, focus and sight feed it; a lock tears the
//! account down to its PIN screen as a switch would, keeping it the account boot opens.

use std::time::Duration;
use web_time::Instant;

use futures::StreamExt as _;
use gpui::{Context, Window};

use super::{Screen, VectorApp};
use crate::autolock::{self, Config, Verdict};
use crate::backend::{self, account};

/// A settings change: the clock looks again now.
pub(super) fn poke(poke: &Option<futures::channel::mpsc::UnboundedSender<()>>) {
    if let Some(p) = poke {
        let _ = p.unbounded_send(());
    }
}

impl VectorApp {
    /// A session's clock: runs until the lock, or until the session it was started for is gone.
    pub(super) fn start_autolock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<()>();
        self.autolock_poke = Some(tx);
        self.locking = false;
        self.hidden_at = (!window.is_visible()).then(Instant::now);
        let rx_cfg = backend::run(async {
            let minutes = backend::prefs::sql(autolock::MINUTES_KEY);
            let hidden = backend::prefs::sql_bools(&[(autolock::HIDDEN_KEY, false)])[0];
            Config::from_settings(minutes.as_deref(), hidden)
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(cfg) = rx_cfg.await {
                let _ = this.update(cx, |app, _| app.autolock = cfg);
            }
            loop {
                let Ok(wait) = this.update_in(cx, |app, window, cx| app.autolock_check(None, window, cx)) else {
                    return;
                };
                let Some(wait) = wait else { return };
                let timer = cx.background_executor().timer(wait);
                futures::pin_mut!(timer);
                if let futures::future::Either::Right((None, _)) = futures::future::select(timer, rx.next()).await {
                    return;
                }
            }
        })
        .detach();
    }

    /// Something that must not be cut off: a call, a recording, a file prompt or signer request
    /// out of the window, an upload, or Local Encryption being changed.
    fn autolock_held(&self) -> bool {
        #[cfg(target_os = "android")]
        let signer = crate::android::external_signer::prompt_open();
        #[cfg(not(target_os = "android"))]
        let signer = false;
        self.call.id.is_some()
            || self.voice.session.is_some()
            || self.voice.beside.is_some()
            || self.voice.joining.is_some()
            || self.rec.busy()
            || gpui::App::prompts_open() > 0
            || signer
            || backend::messaging::uploading()
            || backend::security::refuse_if_migrating().is_err()
    }

    /// How long until the next look, or None once locking (the clock then ends).
    /// `idle` overrides the input clock when focus has just reset it.
    fn autolock_check(&mut self, idle: Option<Duration>, window: &mut Window, cx: &mut Context<Self>) -> Option<Duration> {
        if self.locking {
            return None;
        }
        let eligible = self.live
            && matches!(self.screen, Screen::Main)
            && crate::backend::security::has_credential();
        let cfg = if eligible { self.autolock } else { Config::default() };
        if !window.is_window_active() {
            self.away_input = gpui::last_input();
        }
        let idle = idle.unwrap_or_else(|| gpui::last_input().map_or(Duration::ZERO, |t| t.elapsed()));
        let hidden = self.hidden_at.map(|t| t.elapsed());
        match autolock::verdict(cfg, idle, hidden, self.autolock_held()) {
            Verdict::Wait(d) => Some(d),
            Verdict::Lock => {
                self.lock_now(false, window, cx);
                Some(Duration::from_secs(15))
            }
        }
    }

    pub(super) fn autolock_activation(&mut self, active: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !active {
            self.away_input = gpui::last_input();
            return;
        }
        // Focus counts as input: judge the time away by the input before it.
        if let Some(before) = self.away_input.take() {
            self.autolock_check(Some(before.elapsed()), window, cx);
        }
    }

    pub(super) fn autolock_visibility(&mut self, visible: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !visible {
            self.hidden_at.get_or_insert_with(Instant::now);
            poke(&self.autolock_poke);
            return;
        }
        // Judged before the first frame back, while the input clock still reads the time away.
        self.autolock_check(None, window, cx);
        self.hidden_at = None;
    }

    /// Lock now. `asked`: the user pressed Lock Now, so an open Mini App closes with the rest.
    pub(super) fn lock_now(&mut self, asked: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.locking || !self.live {
            return;
        }
        self.locking = true;
        let check = backend::run(async move { asked || !crate::miniapp::any_open().await });
        cx.spawn_in(window, async move |this, cx| {
            let go = check.await.unwrap_or(false);
            let _ = this.update_in(cx, |app, window, cx| {
                if !go {
                    app.locking = false;
                    return;
                }
                app.autolock_poke = None;
                // Cover everything at once: the teardown takes a moment.
                app.screen = Screen::Booting(Instant::now());
                cx.notify();
                let rx = backend::run(account::lock());
                cx.spawn_in(window, async move |this, cx| {
                    let result = rx.await.unwrap_or_else(|_| Err(crate::t::backend_stopped().into()));
                    let _ = this.update_in(cx, |app, window, cx| {
                        // Refused before anything was torn down: the account is still open.
                        if let Err(e) = result {
                            log::warn!("auto-lock refused: {e}");
                            app.screen = Screen::Main;
                            app.start_autolock(window, cx);
                            return cx.notify();
                        }
                        app.reboot(window, cx);
                        cx.evict_idle_images(Duration::ZERO, Some(window));
                        crate::trim::soon();
                    });
                })
                .detach();
            });
        })
        .detach();
    }
}

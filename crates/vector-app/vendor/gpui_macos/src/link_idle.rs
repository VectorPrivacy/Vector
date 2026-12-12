//! A `CVDisplayLink`-paced window holds its vsync callbacks back once frames go by in which GPUI
//! neither drew nor asked for another, and lets them through again on GPUI's next frame demand.

use std::cell::{Cell, OnceCell};

/// Idle callbacks in a row before the window holds them back: about half a second at 120 Hz.
const IDLE_CALLBACKS: u32 = 60;

#[derive(Default)]
pub(crate) struct LinkIdle {
    /// GPUI asked for a frame since the current callback began.
    woken: Cell<bool>,
    /// The window drew or presented since the current callback began.
    drew: Cell<bool>,
    idle: Cell<u32>,
    /// Callbacks are held back for idleness: a frame demand lets them through.
    paused: Cell<bool>,
    /// When a demand let callbacks through, until the first.
    resumed_at: Cell<Option<std::time::Instant>>,
    /// Counts pauses, so a task started by one can tell it is still the current one.
    pauses: Cell<u64>,
    /// Where a demand that finds the window busy lets them through.
    pub(crate) executor: OnceCell<gpui::ForegroundExecutor>,
}

impl LinkIdle {
    pub(crate) fn begin(&self) {
        if let Some(at) = self.resumed_at.take() {
            gpui::draw_stats::probe("link_resume_to_callback", at.elapsed());
        }
        self.woken.set(false);
        self.drew.set(false);
    }

    pub(crate) fn drew(&self) {
        self.drew.set(true);
    }

    /// Ends a callback: whether callbacks should now be held back.
    pub(crate) fn end(&self) -> bool {
        if self.woken.get() || self.drew.get() {
            self.idle.set(0);
            return false;
        }
        let idle = self.idle.get() + 1;
        self.idle.set(idle);
        if idle < IDLE_CALLBACKS {
            return false;
        }
        self.paused.set(true);
        self.pauses.set(self.pauses.get() + 1);
        true
    }

    /// The pause now in force, if callbacks are held back.
    pub(crate) fn pause(&self) -> Option<u64> {
        self.paused.get().then(|| self.pauses.get())
    }

    /// A frame demand: whether callbacks were held back and must be let through.
    pub(crate) fn wake(&self) -> bool {
        self.woken.set(true);
        self.idle.set(0);
        let was = self.paused.replace(false);
        if was {
            self.resumed_at.set(gpui::draw_stats::probe_start());
        }
        was
    }

    /// The link was started for any reason.
    pub(crate) fn started(&self) {
        self.paused.set(false);
        self.idle.set(0);
    }
}

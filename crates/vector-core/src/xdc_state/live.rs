//! What keeps one open instance in step: flushes paced by Delta Chat's bucket after each send,
//! and pulls while it's open. A client starts one per window and drops it on close. A solo app
//! runs the same loop against the account's own log.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;

use super::app::{bucket, Opened};
use super::solo::Solo;
use crate::db::xdc_state as store;
use crate::rt::{self, JoinHandle, MaybeSend};

/// How often an open instance reads the relays for others' moves.
pub const PULL_EVERY: Duration = Duration::from_secs(5);

/// What a live loop keeps in step.
#[derive(Clone, Debug)]
pub enum Driven {
    Shared(Opened),
    Solo(Solo),
}

impl Driven {
    pub fn topic(&self) -> &str {
        match self {
            Driven::Shared(o) => &o.topic,
            Driven::Solo(s) => &s.topic,
        }
    }

    fn expired(&self) -> bool {
        matches!(self, Driven::Shared(o) if o.expired())
    }

    pub fn updates_after(&self, serial: u64) -> Result<Vec<serde_json::Value>, String> {
        match self {
            Driven::Shared(o) => o.updates_after(serial),
            Driven::Solo(s) => s.updates_after(serial),
        }
    }

    fn send(&self, update: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
        match self {
            Driven::Shared(o) => o.send(update),
            Driven::Solo(s) => s.send(update),
        }
    }

    async fn flush(&self) -> Result<usize, String> {
        match self {
            Driven::Shared(o) => o.flush().await,
            Driven::Solo(s) => s.flush().await,
        }
    }

    async fn pull(&self) -> Result<Vec<serde_json::Value>, String> {
        match self {
            Driven::Shared(o) => o.pull().await,
            Driven::Solo(s) => s.pull().await,
        }
    }
}

pub struct Live {
    pub driven: Driven,
    wake: Arc<Notify>,
    task: JoinHandle<()>,
}

impl Live {
    /// Drive `opened`; `deliver` hears every update others sent, in serial order.
    pub fn start(opened: Opened, deliver: impl Fn(Vec<serde_json::Value>) + MaybeSend + Sync + 'static) -> Live {
        Self::drive(Driven::Shared(opened), deliver)
    }

    /// Drive a solo app; `deliver` hears what this account's other devices played.
    pub fn solo(solo: Solo, deliver: impl Fn(Vec<serde_json::Value>) + MaybeSend + Sync + 'static) -> Live {
        Self::drive(Driven::Solo(solo), deliver)
    }

    fn drive(driven: Driven, deliver: impl Fn(Vec<serde_json::Value>) + MaybeSend + Sync + 'static) -> Live {
        let wake = Arc::new(Notify::new());
        let task = crate::db::spawn_bound(run(driven.clone(), wake.clone(), deliver));
        Live { driven, wake, task }
    }

    /// The shared instance this drives, if it isn't a solo app.
    pub fn opened(&self) -> Option<&Opened> {
        match &self.driven {
            Driven::Shared(o) => Some(o),
            Driven::Solo(_) => None,
        }
    }

    /// `sendUpdate`: stored now, sent on the next paced flush.
    pub fn send(&self, update: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
        let out = self.driven.send(update)?;
        if out.is_some() {
            self.wake.notify_one();
        }
        Ok(out)
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.task.abort();
        if rt::can_spawn() {
            let driven = self.driven.clone();
            crate::db::spawn_bound(async move {
                let _ = driven.flush().await;
            });
        }
    }
}

async fn run(driven: Driven, wake: Arc<Notify>, deliver: impl Fn(Vec<serde_json::Value>)) {
    if matches!(driven, Driven::Solo(_)) {
        super::solo::refresh_roots().await;
    }
    let mut pace = bucket();
    let mut next_pull = rt::time::Instant::now();
    loop {
        if driven.expired() {
            return;
        }
        if store::has_unsent(driven.topic()).unwrap_or(false) {
            let wait = pace.wait_ms(crate::clock::now_ms());
            if wait > 0 {
                rt::time::sleep(Duration::from_millis(wait)).await;
            }
            pace.send(crate::clock::now_ms());
            if let Err(e) = driven.flush().await {
                crate::log_warn!("[xdc] flush {}: {e}", driven.topic());
            }
        }
        if rt::time::Instant::now() >= next_pull {
            match driven.pull().await {
                Ok(fresh) if !fresh.is_empty() => deliver(fresh),
                Ok(_) => {}
                Err(e) => crate::log_debug!("[xdc] pull {}: {e}", driven.topic()),
            }
            next_pull = rt::time::Instant::now() + PULL_EVERY;
        }
        let rest = next_pull.saturating_duration_since(rt::time::Instant::now());
        let _ = rt::time::timeout(rest, wake.notified()).await;
    }
}

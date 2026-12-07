//! What keeps one open instance in step: flushes paced by Delta Chat's bucket after each send,
//! and pulls while it's open. A client starts one per window and drops it on close.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;

use super::app::{bucket, Opened};
use crate::db::xdc_state as store;
use crate::rt::{self, JoinHandle, MaybeSend};

/// How often an open instance reads the relays for others' moves.
pub const PULL_EVERY: Duration = Duration::from_secs(5);

pub struct Live {
    pub opened: Opened,
    wake: Arc<Notify>,
    task: JoinHandle<()>,
}

impl Live {
    /// Drive `opened`; `deliver` hears every update others sent, in serial order.
    pub fn start(opened: Opened, deliver: impl Fn(Vec<serde_json::Value>) + MaybeSend + Sync + 'static) -> Live {
        let wake = Arc::new(Notify::new());
        let task = crate::db::spawn_bound(run(opened.clone(), wake.clone(), deliver));
        Live { opened, wake, task }
    }

    /// `sendUpdate`: stored now, sent on the next paced flush.
    pub fn send(&self, update: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
        let out = self.opened.send(update)?;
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
            let opened = self.opened.clone();
            crate::db::spawn_bound(async move {
                let _ = opened.flush().await;
            });
        }
    }
}

async fn run(opened: Opened, wake: Arc<Notify>, deliver: impl Fn(Vec<serde_json::Value>)) {
    let mut pace = bucket();
    let mut next_pull = rt::time::Instant::now();
    loop {
        if opened.expired() {
            return;
        }
        if store::has_unsent(&opened.topic).unwrap_or(false) {
            let wait = pace.wait_ms(crate::clock::now_ms());
            if wait > 0 {
                rt::time::sleep(Duration::from_millis(wait)).await;
            }
            pace.send(crate::clock::now_ms());
            if let Err(e) = opened.flush().await {
                crate::log_warn!("[xdc] flush {}: {e}", opened.topic);
            }
        }
        if rt::time::Instant::now() >= next_pull {
            match opened.pull().await {
                Ok(fresh) if !fresh.is_empty() => deliver(fresh),
                Ok(_) => {}
                Err(e) => crate::log_debug!("[xdc] pull {}: {e}", opened.topic),
            }
            next_pull = rt::time::Instant::now() + PULL_EVERY;
        }
        let rest = next_pull.saturating_duration_since(rt::time::Instant::now());
        let _ = rt::time::timeout(rest, wake.notified()).await;
    }
}

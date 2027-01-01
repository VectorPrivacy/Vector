//! While this account is in use at a computer, its phones ring only for what calls it by name.
//! The settings every device syncs say whether there is a phone to hold at all.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use vector_push::bell::wire::{Busy, Op};

use super::link;
use crate::clock::now_secs;

/// How long one word holds. A computer that vanishes stops holding by itself.
const LEASE_SECS: u64 = 600;
const RENEW_SECS: u64 = 480;
const LOOK: Duration = Duration::from_secs(20);
const DAY: u64 = 86_400;
/// A phone says it is still there this often, and counts for three times as long.
const PHONE_DAYS: u64 = 30;

#[derive(Default)]
struct Desk {
    at_desk: AtomicBool,
    /// When this device last said it was in use, 0 once it took that back.
    said: AtomicU64,
}

fn desk() -> std::sync::Arc<Desk> {
    crate::db::current_session().scoped::<Desk, _>()
}

/// Note this device's own phone in the synced settings, and drop the one it was before.
pub(crate) fn note_phone(old: Option<&str>) {
    let today = now_secs() / DAY;
    let dev = crate::push::device();
    let settings = crate::synced_prefs::load_settings();
    let mut say: Vec<(String, Option<u64>)> = Vec::new();
    if let Some(d) = &dev {
        if settings.phones.get(&d.id).is_none_or(|at| at + PHONE_DAYS <= today) {
            say.push((d.id.clone(), Some(today)));
        }
    }
    if let Some(o) = old.filter(|o| dev.as_ref().is_none_or(|d| d.id != *o) && settings.phones.contains_key(*o)) {
        say.push((o.to_string(), None));
    }
    say.extend(settings.phones.iter().filter(|(_, at)| *at + 3 * PHONE_DAYS < today).map(|(id, _)| (id.clone(), None)));
    if !say.is_empty() {
        if let Err(e) = crate::synced_prefs::set_phones(say) {
            crate::log_warn!("[Bells] noting this phone: {e}");
        }
    }
}

/// Whether another device of this account takes pushes.
fn has_phone() -> bool {
    let mine = crate::push::device().map(|d| d.id);
    let today = now_secs() / DAY;
    crate::synced_prefs::load_settings().phones.iter().any(|(id, at)| Some(id) != mine.as_ref() && at + 3 * PHONE_DAYS >= today)
}

fn due(in_use: bool, said: u64, now: u64) -> Option<u64> {
    match in_use {
        true if now >= said + RENEW_SECS => Some(LEASE_SECS),
        false if said != 0 && now < said + LEASE_SECS => Some(0),
        _ => None,
    }
}

async fn say(lease: u64) -> Result<(), String> {
    let account = super::account(true).await?;
    let until = if lease == 0 { 0 } else { link::now().await + lease };
    link::ask(vec![Op::Busy(Busy { id: account.bell.busy(), until })]).await?;
    desk().said.store(if lease == 0 { 0 } else { now_secs() }, Ordering::Relaxed);
    Ok(())
}

pub(super) async fn look() {
    let d = desk();
    let in_use = d.at_desk.load(Ordering::Relaxed) && crate::presence::in_use();
    let Some(lease) = due(in_use, d.said.load(Ordering::Relaxed), now_secs()) else { return };
    if lease != 0 && !has_phone() {
        return;
    }
    if let Err(e) = say(lease).await {
        crate::log_net_fail!("[Bells] holding phones: {}", e);
    }
}

pub(super) fn start(at_desk: bool) {
    desk().at_desk.store(at_desk, Ordering::Relaxed);
    if !at_desk {
        return;
    }
    crate::db::spawn_bound(async {
        loop {
            crate::rt::time::sleep(LOOK).await;
            look().await;
        }
    });
}

/// This device is closing: its phones ring for everything again.
pub(crate) async fn release() {
    let said = desk().said.load(Ordering::Relaxed);
    if due(false, said, now_secs()).is_some() {
        let _ = crate::rt::time::timeout(Duration::from_secs(2), say(0)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_is_renewed_before_it_lapses_and_let_go_once() {
        assert_eq!(due(true, 0, 10_000), Some(LEASE_SECS));
        assert_eq!(due(true, 10_000, 10_020), None);
        assert_eq!(due(true, 10_000, 10_000 + RENEW_SECS), Some(LEASE_SECS));
        assert_eq!(due(false, 10_000, 10_020), Some(0), "stepped away");
        assert_eq!(due(false, 0, 10_020), None, "nothing held");
        assert_eq!(due(false, 10_000, 10_000 + LEASE_SECS), None, "it lapsed by itself");
    }
}

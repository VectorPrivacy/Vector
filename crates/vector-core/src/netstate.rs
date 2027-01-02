//! Whether the OS lets this process use a network. Only Android says (doze cuts an app off, and
//! a phone loses signal); elsewhere it stays usable.

use std::sync::LazyLock;
use std::time::Duration;

use tokio::sync::watch;

static USABLE: LazyLock<watch::Sender<bool>> = LazyLock::new(|| watch::channel(true).0);

/// A report that never turns usable again costs a delay of this much, not the connection.
pub const RECHECK: Duration = Duration::from_secs(5 * 60);

pub fn set_usable(usable: bool) {
    USABLE.send_if_modified(|was| std::mem::replace(was, usable) != usable);
}

pub fn usable() -> bool {
    *USABLE.borrow()
}

/// The rest between two passes of a redial loop: `every` while the network is usable, else until
/// it is again (at once) or [`RECHECK`] has passed.
pub async fn rest(every: Duration) {
    let mut rx = USABLE.subscribe();
    if *rx.borrow_and_update() {
        crate::rt::time::sleep(every).await;
    } else {
        let _ = crate::rt::time::timeout(RECHECK, rx.wait_for(|usable| *usable)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_rest_without_a_network_ends_when_it_returns() {
        let start = tokio::time::Instant::now();
        rest(Duration::from_secs(10)).await;
        assert_eq!(start.elapsed(), Duration::from_secs(10));

        set_usable(false);
        let start = tokio::time::Instant::now();
        tokio::join!(rest(Duration::from_secs(10)), async {
            tokio::time::sleep(Duration::from_secs(42)).await;
            set_usable(true);
        });
        assert_eq!(start.elapsed(), Duration::from_secs(42));

        set_usable(false);
        let start = tokio::time::Instant::now();
        rest(Duration::from_secs(10)).await;
        assert_eq!(start.elapsed(), RECHECK);
        set_usable(true);
    }
}

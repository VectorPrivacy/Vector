//! One listener per relay connection, handing each read only its own subscription's frames.
//! A read that listened to the relay's broadcast itself paid a copy and a wake-up for every frame
//! on the socket, its own or not: eight reads sharing a plane socket read eight times its frames.

use nostr_sdk::prelude::{Relay, RelayMessage, RelayNotification, SubscriptionId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, LazyLock, Mutex};
use tokio::sync::mpsc;

enum Frame {
    Note(RelayNotification),
    /// The socket outran its listener: frames for this read were dropped.
    Lost,
}

type Tx = mpsc::UnboundedSender<Frame>;

#[derive(Default)]
struct Routes {
    subs: HashMap<SubscriptionId, Tx>,
    /// Listeners for the socket's challenges and status only.
    watchers: HashMap<u64, Tx>,
}

impl Routes {
    fn is_empty(&self) -> bool {
        self.subs.is_empty() && self.watchers.is_empty()
    }
}

struct Router {
    routes: Arc<Mutex<Routes>>,
    /// Dropped with the router: its task stops listening.
    _stop: tokio::sync::oneshot::Sender<()>,
}

/// By relay connection: its address, held only while the router (and so a read on it) lives.
static ROUTERS: LazyLock<Mutex<HashMap<usize, Router>>> = LazyLock::new(Default::default);
static NEXT_WATCHER: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
pub(crate) static STARTED: AtomicU64 = AtomicU64::new(0);

/// The same relay connection to every clone of its handle, and different for another client's
/// connection to the same URL.
fn connection(relay: &Relay) -> usize {
    Arc::as_ptr(relay.capabilities()) as usize
}

enum Slot {
    Sub(SubscriptionId),
    Watch(u64),
}

/// A read's frames from one relay connection: its own subscription's, and what concerns every
/// read on the socket (challenges, notices, status). `None` once the socket's notifications end,
/// or once frames meant for the read were lost ([`Route::lost`]).
pub(crate) struct Route {
    key: usize,
    slot: Slot,
    rx: mpsc::UnboundedReceiver<Frame>,
    lost: bool,
}

impl Route {
    pub(crate) async fn next(&mut self) -> Option<RelayNotification> {
        match self.rx.recv().await? {
            Frame::Note(n) => Some(n),
            Frame::Lost => {
                self.lost = true;
                None
            }
        }
    }

    /// The route ended on lost frames, not a closed socket: what it carried is incomplete.
    pub(crate) fn lost(&self) -> bool {
        self.lost
    }
}

impl Drop for Route {
    fn drop(&mut self) {
        let mut routers = ROUTERS.lock().unwrap_or_else(|e| e.into_inner());
        let Some(router) = routers.get(&self.key) else { return };
        let empty = {
            let mut routes = router.routes.lock().unwrap_or_else(|e| e.into_inner());
            match &self.slot {
                Slot::Sub(id) => routes.subs.remove(id),
                Slot::Watch(n) => routes.watchers.remove(n),
            };
            routes.is_empty()
        };
        if empty {
            routers.remove(&self.key);
        }
    }
}

/// Frames for subscription `id` on `relay`, listening from now: call before sending its REQ.
pub(crate) fn subscribe(relay: &Relay, id: &SubscriptionId) -> Route {
    route(relay, Slot::Sub(id.clone()))
}

/// The socket's challenges and status, from now.
pub(crate) fn watch(relay: &Relay) -> Route {
    route(relay, Slot::Watch(NEXT_WATCHER.fetch_add(1, Relaxed)))
}

fn route(relay: &Relay, slot: Slot) -> Route {
    let key = connection(relay);
    let (tx, rx) = mpsc::unbounded_channel();
    let mut routers = ROUTERS.lock().unwrap_or_else(|e| e.into_inner());
    let router = routers.entry(key).or_insert_with(|| start(relay, key));
    let mut routes = router.routes.lock().unwrap_or_else(|e| e.into_inner());
    match &slot {
        Slot::Sub(id) => routes.subs.insert(id.clone(), tx),
        Slot::Watch(n) => routes.watchers.insert(*n, tx),
    };
    drop(routes);
    Route { key, slot, rx, lost: false }
}

/// Vector's nostr-sdk fork reports the frames a slow reader missed. A published crate resolves
/// stock nostr-sdk, which has no such stream, so this stands in there; the fork's own method
/// takes precedence where it exists.
#[allow(dead_code)]
trait Checked {
    fn notifications_checked(&self) -> std::pin::Pin<Box<dyn futures_util::Stream<Item = Result<RelayNotification, u64>> + Send>>;
}

impl Checked for Relay {
    fn notifications_checked(&self) -> std::pin::Pin<Box<dyn futures_util::Stream<Item = Result<RelayNotification, u64>> + Send>> {
        use futures_util::StreamExt;
        Box::pin(self.notifications().map(Ok))
    }
}

/// The router's task. It holds the socket's notifications, never the relay handle, so it doesn't
/// keep a dropped relay open.
fn start(relay: &Relay, key: usize) -> Router {
    use futures_util::StreamExt;
    #[cfg(test)]
    STARTED.fetch_add(1, Relaxed);
    let mut frames = relay.notifications_checked();
    let routes: Arc<Mutex<Routes>> = Arc::default();
    let (stop, mut stopped) = tokio::sync::oneshot::channel();
    let ours = routes.clone();
    // spawn-detached: forwards one socket's frames to the reads listening on it; no account state.
    crate::rt::spawn(async move {
        loop {
            let frame = tokio::select! {
                f = frames.next() => f,
                _ = &mut stopped => return,
            };
            match frame {
                Some(Ok(frame)) => {
                    crate::boot_probe::note(&crate::boot_probe::READ_FRAMES);
                    dispatch(&ours, frame);
                }
                Some(Err(_)) => lose(&ours),
                None => break,
            }
        }
        // The socket's notifications ended: every read on it sees its route end.
        let mut routers = ROUTERS.lock().unwrap_or_else(|e| e.into_inner());
        if routers.get(&key).is_some_and(|r| Arc::ptr_eq(&r.routes, &ours)) {
            routers.remove(&key);
        }
        drop(routers);
        let mut routes = ours.lock().unwrap_or_else(|e| e.into_inner());
        routes.subs.clear();
        routes.watchers.clear();
    });
    Router { routes, _stop: stop }
}

/// Ends every read on the socket, since any of them may have lost frames. Watchers stay: a lost
/// challenge is gone either way.
fn lose(routes: &Mutex<Routes>) {
    let mut routes = routes.lock().unwrap_or_else(|e| e.into_inner());
    for (_, tx) in routes.subs.drain() {
        let _ = tx.send(Frame::Lost);
    }
}

fn dispatch(routes: &Mutex<Routes>, frame: RelayNotification) {
    let routes = routes.lock().unwrap_or_else(|e| e.into_inner());
    let own = match &frame {
        // A routed read sent its REQ itself, so every event also comes as the relay's message.
        RelayNotification::Event { .. } => return,
        RelayNotification::Message { message } => match &**message {
            RelayMessage::Event { subscription_id, .. }
            | RelayMessage::Closed { subscription_id, .. }
            | RelayMessage::NegMsg { subscription_id, .. }
            | RelayMessage::NegErr { subscription_id, .. } => Some(&**subscription_id),
            RelayMessage::EndOfStoredEvents(id) => Some(&**id),
            RelayMessage::Auth { .. } => {
                for tx in routes.subs.values().chain(routes.watchers.values()) {
                    let _ = tx.send(Frame::Note(frame.clone()));
                }
                return;
            }
            RelayMessage::Notice(_) => {
                for tx in routes.subs.values() {
                    let _ = tx.send(Frame::Note(frame.clone()));
                }
                return;
            }
            _ => return,
        },
        RelayNotification::RelayStatus { .. } => {
            for tx in routes.subs.values().chain(routes.watchers.values()) {
                let _ = tx.send(Frame::Note(frame.clone()));
            }
            return;
        }
        RelayNotification::Authenticated | RelayNotification::AuthenticationFailed => return,
    };
    if let Some(tx) = own.and_then(|id| routes.subs.get(id)) {
        let _ = tx.send(Frame::Note(frame));
    }
}

#[cfg(test)]
pub(crate) fn routers() -> usize {
    ROUTERS.lock().unwrap().len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::RelayStatus;

    fn route_into(routes: &Mutex<Routes>, slot: Slot) -> Route {
        let (tx, rx) = mpsc::unbounded_channel();
        let mut held = routes.lock().unwrap();
        match &slot {
            Slot::Sub(id) => held.subs.insert(id.clone(), tx),
            Slot::Watch(n) => held.watchers.insert(*n, tx),
        };
        // No router keys on `usize::MAX`, so the route's drop leaves the live map alone.
        Route { key: usize::MAX, slot, rx, lost: false }
    }

    #[tokio::test]
    async fn lost_frames_end_every_read_but_no_watcher() {
        let routes = Mutex::new(Routes::default());
        let mut read = route_into(&routes, Slot::Sub(SubscriptionId::new("read")));
        let mut watcher = route_into(&routes, Slot::Watch(u64::MAX));

        lose(&routes);
        dispatch(&routes, RelayNotification::RelayStatus { status: RelayStatus::Connected });

        assert!(read.next().await.is_none() && read.lost(), "a read learns its frames were lost");
        assert!(read.next().await.is_none(), "and stays ended");
        assert!(matches!(watcher.next().await, Some(RelayNotification::RelayStatus { .. })) && !watcher.lost());
    }
}

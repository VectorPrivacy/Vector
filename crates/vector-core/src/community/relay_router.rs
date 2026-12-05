//! One listener per relay connection, handing each read only its own subscription's frames.
//! A read that listened to the relay's broadcast itself paid a copy and a wake-up for every frame
//! on the socket, its own or not: eight reads sharing a plane socket read eight times its frames.

use nostr_sdk::prelude::{Relay, RelayMessage, RelayNotification, SubscriptionId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, LazyLock, Mutex};
use tokio::sync::mpsc;

type Tx = mpsc::UnboundedSender<RelayNotification>;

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
/// read on the socket (challenges, notices, status). `None` once the socket's notifications end.
pub(crate) struct Route {
    key: usize,
    slot: Slot,
    rx: mpsc::UnboundedReceiver<RelayNotification>,
}

impl Route {
    pub(crate) async fn next(&mut self) -> Option<RelayNotification> {
        self.rx.recv().await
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
    Route { key, slot, rx }
}

/// The router's task. It holds the socket's notifications, never the relay handle, so it doesn't
/// keep a dropped relay open.
fn start(relay: &Relay, key: usize) -> Router {
    use futures_util::StreamExt;
    #[cfg(test)]
    STARTED.fetch_add(1, Relaxed);
    let mut frames = relay.notifications();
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
            let Some(frame) = frame else { break };
            crate::boot_probe::note(&crate::boot_probe::READ_FRAMES);
            dispatch(&ours, frame);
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
                    let _ = tx.send(frame.clone());
                }
                return;
            }
            RelayMessage::Notice(_) => {
                for tx in routes.subs.values() {
                    let _ = tx.send(frame.clone());
                }
                return;
            }
            _ => return,
        },
        RelayNotification::RelayStatus { .. } => {
            for tx in routes.subs.values().chain(routes.watchers.values()) {
                let _ = tx.send(frame.clone());
            }
            return;
        }
        RelayNotification::Authenticated | RelayNotification::AuthenticationFailed => return,
    };
    if let Some(tx) = own.and_then(|id| routes.subs.get(id)) {
        let _ = tx.send(frame);
    }
}

#[cfg(test)]
pub(crate) fn routers() -> usize {
    ROUTERS.lock().unwrap().len()
}

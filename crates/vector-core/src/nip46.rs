//! NIP-46 remote signer client: requests to a signer app over relays, answered whenever a person
//! gets round to it.
//!
//! One connection per signer, shared by every clone. A single task reads the relays and hands each
//! answer to the request that asked, so a stranger's event or a stray reply never disturbs one in
//! flight. A signer that shows signs of life is waited on as long as a person may need; one that
//! shows none is given up on quickly. Relays drop: a request outlives the drop, and is sent again
//! to a relay that comes back.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use futures_util::StreamExt;
use nostr_sdk::prelude::*;
use serde_json::{Value, json};
use tokio::sync::{OnceCell, Semaphore, mpsc};
use web_time::Instant;

use crate::event_ext::FinalizeOnClock;
use crate::signer::{BoxedFuture, SignerError, SignerFault};

/// How long a signer that is there may take over one request: a person is deciding.
const APPROVAL_LIMIT: Duration = pace(5 * 60_000, 12_000);

/// How long a request goes unanswered before the signer is asked whether it is there at all.
const PING_AFTER: Duration = pace(2_000, 300);

/// A signer heard from this recently is taken to be there. For one that wasn't, a ping goes out
/// beside the request: it alone going unanswered tells a request that was missed from a slow one.
const FRESH: Duration = pace(10_000, 1_000);

/// How often it is asked again while it says nothing.
const PING_EVERY: Duration = pace(4_000, 400);

/// How often a waiting request looks at its relays.
const LOOK: Duration = pace(2_000, 100);

/// How long an answer may still be on its way after the relay that would carry it came back.
const LOST_AFTER: Duration = pace(10_000, 500);

/// How long the courtesies (new relays, a goodbye) wait for a signer that may not know them.
const COURTESY: Duration = pace(6_000, 1_500);

/// How long a signer has to answer a ping, over relays that may be reconnecting.
const PING_LIMIT: Duration = pace(12_000, 2_000);

/// The patience left for a signer that has just used all of it.
const SHORT_PATIENCE: Duration = pace(20_000, 600);

/// Requests a signer is given at once.
const IN_FLIGHT: usize = 16;

/// The most relays taken from a signer's list.
const MOST_RELAYS: usize = 8;

/// The tests keep a shorter clock.
const fn pace(ms: u64, test_ms: u64) -> Duration {
    Duration::from_millis(if cfg!(test) { test_ms } else { ms })
}

/// The subscription the signer's answers come by.
const LISTENING: &str = "signer";

/// A relay that never confirms a subscription is taken to have it after this long.
const SAID_NOTHING_SECS: u64 = 4;

/// The same approval page isn't opened again this soon.
const PAGE_AGAIN_AFTER: Duration = Duration::from_secs(60);

/// How the signer is met the first time this connection is used.
#[derive(Clone)]
enum Hello {
    /// A `bunker://` link: we introduce ourselves, with its one-time secret if it has one.
    Introduce(Option<String>),
    /// A `nostrconnect://` link: the signer comes to us and says this secret.
    Await(String),
    /// Paired before.
    Known,
}

enum Reply {
    Answer(Result<Value, String>),
    /// The signer wants a page opened for the person to approve on.
    Page(Url),
    /// The connection was closed under the request.
    Closed,
}

/// Pings sent while a request waits. An answered one whose elders weren't means the signer was
/// away and missed what was sent then: relays don't keep requests.
#[derive(Default)]
struct Pings {
    unanswered: Vec<(String, Instant)>,
    /// What was asked before this may never have arrived.
    missed: Option<Instant>,
}

impl Pings {
    fn due(&mut self) -> Option<String> {
        if self.unanswered.last().is_some_and(|(_, at)| at.elapsed() < PING_EVERY) {
            return None;
        }
        self.unanswered.push((new_id(), Instant::now()));
        self.unanswered.last().map(|(id, _)| id.clone())
    }

    fn answered(&mut self, id: &str) {
        if let Some(at) = self.unanswered.iter().position(|(ping, _)| ping == id) {
            if at > 0 {
                self.missed = Some(self.unanswered[at].1);
            }
            self.unanswered.drain(..=at);
        }
    }
}

struct Inner {
    keys: Keys,
    client: Client,
    hello: Hello,
    /// How long a signer that shows no sign of life is waited on.
    patience: Duration,
    relays: Mutex<Vec<RelayUrl>>,
    /// The signer's own key, which is not the account's.
    remote: OnceLock<PublicKey>,
    /// Who this account is on record as. The signer must agree before it is asked anything.
    expected: OnceLock<PublicKey>,
    opened: OnceCell<()>,
    met: OnceCell<()>,
    identity: OnceCell<PublicKey>,
    /// Why the last introduction failed, for the callers that were waiting on it.
    unmet: Mutex<Option<(Instant, SignerError)>>,
    /// The last request ran out of patience: the next ones have less of it.
    silent: AtomicBool,
    closed: AtomicBool,
    pending: Mutex<HashMap<String, mpsc::UnboundedSender<Reply>>>,
    /// The connection each relay confirmed our subscription on.
    listening: Mutex<HashMap<RelayUrl, u64>>,
    /// The connection each relay was last sent the subscription on by us.
    told: Mutex<HashMap<RelayUrl, u64>>,
    heard: Mutex<Option<Instant>>,
    pings: Mutex<Pings>,
    pages: Mutex<HashMap<String, Instant>>,
    slots: Semaphore,
}

/// A remote signer. Clones share its connection.
#[derive(Clone)]
pub struct RemoteSigner {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for RemoteSigner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteSigner").field("remote", &self.inner.remote.get()).finish_non_exhaustive()
    }
}

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Takes its request's entry with it, however the wait for it ends.
struct Waiting<'a> {
    inner: &'a Inner,
    ids: Vec<String>,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut pending = locked(&self.inner.pending);
        for id in &self.ids {
            pending.remove(id);
        }
    }
}

/// Where the signer's own hello is waited for, before it has a request to answer.
const HELLO: &str = "";

/// A person is watching a request that waits on a dropped relay: dial it again sooner than the
/// relays that only sync.
fn relay_options() -> RelayOptions {
    RelayOptions::new().retry_interval(pace(3_000, 300)).connect_timeout(crate::transport::ws::outer_connect_timeout())
}

fn unavailable<T>(why: &str) -> Result<T, SignerError> {
    Err(SignerError::unavailable(why))
}

/// Signers word a refusal their own way.
fn refusal(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    ["permission", "denied", "deny", "reject", "refus", "not allowed", "declin", "cancel", "authori", "blocked", "invalid secret", "already connected"]
        .iter()
        .any(|w| lower.contains(w))
}

const OTHER_ACCOUNT: &str = "the signer signs for another account";
const FORGOTTEN: &str = "the signer no longer knows this app";

/// Whether only pairing again helps.
pub(crate) fn unpaired(error: &SignerError) -> bool {
    let said = error.to_string();
    said == OTHER_ACCOUNT || said == FORGOTTEN
}

/// Whether an error may mean the signer doesn't know this app at all.
fn unknown_to(error: &SignerError) -> bool {
    let lower = error.to_string().to_ascii_lowercase();
    error.fault() == SignerFault::Refused && ["no permission", "authorized", "authorised", "not connected"].iter().any(|w| lower.contains(w))
}

impl RemoteSigner {
    /// A signer reached at `uri`, which nothing contacts until it is first asked something.
    pub fn new(uri: NostrConnectUri, keys: Keys, patience: Duration) -> Result<Self, String> {
        let (remote, relays, hello) = match uri {
            NostrConnectUri::Bunker { remote_signer_public_key, relays, secret } => {
                (Some(remote_signer_public_key), relays, Hello::Introduce(secret))
            }
            NostrConnectUri::Client { public_key, relays, secret, .. } => {
                if public_key != keys.public_key() {
                    return Err("the pairing link names another client key".into());
                }
                (None, relays, Hello::Await(secret))
            }
        };
        Ok(Self::build(remote, relays, hello, keys, patience))
    }

    /// A signer paired before, for the account `expected`. Its link's secret is long spent.
    pub fn known(remote: PublicKey, relays: Vec<RelayUrl>, keys: Keys, expected: Option<PublicKey>, patience: Duration) -> Self {
        let signer = Self::build(Some(remote), relays, Hello::Known, keys, patience);
        if let Some(pk) = expected {
            let _ = signer.inner.expected.set(pk);
        }
        signer
    }

    fn build(remote: Option<PublicKey>, relays: Vec<RelayUrl>, hello: Hello, keys: Keys, patience: Duration) -> Self {
        // The client key answers for itself to a relay that asks: the account's identity is the
        // very thing this connection is still asking for.
        let builder = ClientBuilder::new().authenticator(SignerAuthenticator::new(keys.clone()));
        let client = crate::apply_transport(builder, crate::transport::Lane::Account).build();
        let remote_cell = OnceLock::new();
        if let Some(pk) = remote {
            let _ = remote_cell.set(pk);
        }
        Self {
            inner: Arc::new(Inner {
                keys,
                client,
                hello,
                patience,
                relays: Mutex::new(relays),
                remote: remote_cell,
                expected: OnceLock::new(),
                opened: OnceCell::new(),
                met: OnceCell::new(),
                identity: OnceCell::new(),
                unmet: Mutex::default(),
                silent: AtomicBool::new(false),
                closed: AtomicBool::new(false),
                pending: Mutex::default(),
                listening: Mutex::default(),
                told: Mutex::default(),
                heard: Mutex::default(),
                pings: Mutex::default(),
                pages: Mutex::default(),
                slots: Semaphore::new(IN_FLIGHT),
            }),
        }
    }

    /// The keypair this app talks to the signer with.
    pub fn local_keys(&self) -> &Keys {
        &self.inner.keys
    }

    /// What reaches this signer again, once it is known. Never carries the pairing secret.
    pub fn known_uri(&self) -> Option<NostrConnectUri> {
        Some(NostrConnectUri::Bunker {
            remote_signer_public_key: *self.inner.remote.get()?,
            relays: locked(&self.inner.relays).clone(),
            secret: None,
        })
    }

    /// [`known_uri`](Self::known_uri), meeting the signer first.
    pub async fn bunker_uri(&self) -> Result<NostrConnectUri, SignerError> {
        self.inner.meet().await?;
        self.known_uri().ok_or_else(|| SignerError::unavailable("the signer never said who it is"))
    }

    /// Whether the signer said who it signs for.
    pub fn is_met(&self) -> bool {
        self.inner.identity.initialized()
    }

    pub fn is_closed(&self) -> bool {
        self.inner.closed.load(Ordering::Acquire)
    }

    /// Whether it ever opened a connection.
    pub fn is_open(&self) -> bool {
        self.inner.opened.initialized() && !self.is_closed()
    }

    /// The account the signer signs for.
    pub async fn user(&self) -> Result<PublicKey, SignerError> {
        self.inner.identify().await
    }

    /// Whether the signer is there, without asking a person anything. Any answer will do, one
    /// that says it doesn't know the question included.
    pub async fn is_there(&self) -> Result<(), SignerError> {
        match self.inner.ask_briefly("ping", PING_LIMIT).await {
            Err(e) if e.fault() == SignerFault::Unavailable => Err(e),
            _ => Ok(()),
        }
    }

    pub async fn sign_event(&self, unsigned: UnsignedEvent) -> Result<Event, SignerError> {
        let me = self.user().await?;
        let answer = self.inner.request("sign_event", vec![unsigned.as_json()]).await?;
        // Some signers send the event itself rather than its JSON as text.
        let signed = match &answer {
            Value::String(json) => crate::event_json::event(json),
            other => crate::event_json::event(&other.to_string()),
        }
        .map_err(SignerError::backend)?;
        crate::signer::accept_signed(&unsigned, me, signed)
    }

    /// `nip04_*` and `nip44_*`, with `other`.
    pub async fn cipher(&self, method: &'static str, other: &PublicKey, text: &str) -> Result<String, SignerError> {
        self.user().await?;
        match self.inner.request(method, vec![other.to_hex(), text.to_string()]).await? {
            // Amber's answer when it can't, in place of an error.
            Value::String(s) if s == "Could not decrypt the message" => Err(SignerError::backend(s)),
            Value::String(s) => Ok(s),
            _ => Err(SignerError::backend("the signer's answer isn't text")),
        }
    }

    /// Move to the relays the signer would rather use, as NIP-46 asks of a new connection. The
    /// link to keep when they changed.
    pub async fn follow_relays(&self) -> Option<NostrConnectUri> {
        let inner = &self.inner;
        inner.identify().await.ok()?;
        let answer = inner.ask_briefly("switch_relays", COURTESY).await.ok()?;
        let list: Vec<String> = match answer {
            Value::String(s) => serde_json::from_str(&s).ok()?,
            other => serde_json::from_value(other).ok()?,
        };
        let mut fresh: Vec<RelayUrl> = Vec::new();
        for relay in list.iter().filter_map(|r| RelayUrl::parse(r).ok()).take(MOST_RELAYS) {
            if !fresh.contains(&relay) {
                fresh.push(relay);
            }
        }
        let held = locked(&inner.relays).clone();
        if fresh.is_empty() || (fresh.len() == held.len() && fresh.iter().all(|r| held.contains(r))) {
            return None;
        }
        // The old ones stay connected for this session: an answer may still be on its way there.
        for relay in &fresh {
            inner.client.add_relay(relay).opts(relay_options()).await.ok()?;
        }
        inner.client.connect().await;
        inner.listen().await.ok()?;
        let until = Instant::now() + COURTESY;
        let reached = loop {
            let up = inner.relays_up().await;
            if fresh.iter().any(|r| up.contains_key(r)) {
                break true;
            }
            if Instant::now() >= until {
                break false;
            }
            crate::rt::time::sleep(Duration::from_millis(200)).await;
        };
        if !reached {
            fresh.extend(held.into_iter().filter(|r| !fresh.contains(r)).collect::<Vec<_>>());
        }
        *locked(&inner.relays) = fresh;
        self.known_uri()
    }

    /// Tell the signer this pairing is over. A courtesy: it may never hear.
    pub async fn goodbye(&self) {
        if self.is_open() {
            let _ = self.inner.ask_briefly("logout", COURTESY).await;
        }
    }

    /// Close every connection and fail what is waiting.
    pub async fn shutdown(self) {
        self.inner.closed.store(true, Ordering::Release);
        for (_, waiter) in locked(&self.inner.pending).drain() {
            let _ = waiter.send(Reply::Closed);
        }
        self.inner.client.shutdown().await;
    }
}

impl Inner {
    /// Open the relays and start reading them, once.
    async fn connect(self: &Arc<Self>) -> Result<(), SignerError> {
        if self.closed.load(Ordering::Acquire) {
            return unavailable("the signer connection is closed");
        }
        self.opened
            .get_or_try_init(|| async {
                let relays = locked(&self.relays).clone();
                for relay in &relays {
                    self.client.add_relay(relay).opts(relay_options()).await.map_err(SignerError::unavailable)?;
                }
                let mut notifications = self.client.notifications();
                let inner = Arc::downgrade(self);
                // spawn-detached: drains this client's sockets and owns no account state.
                crate::rt::spawn(async move {
                    while let Some(notification) = notifications.next().await {
                        let Some(inner) = inner.upgrade() else { return };
                        match notification {
                            ClientNotification::Event { event, .. } => inner.hear(&event),
                            ClientNotification::Message { relay_url, message } => {
                                if matches!(&*message, RelayMessage::EndOfStoredEvents(id) if id.as_str() == LISTENING) {
                                    if let Ok(Some(relay)) = inner.client.relay(&relay_url).await {
                                        locked(&inner.listening).insert(relay_url, relay.stats().success() as u64);
                                    }
                                }
                            }
                            ClientNotification::Shutdown => return,
                        }
                    }
                });
                self.client.connect().await;
                self.listen().await
            })
            .await?;
        let until = Instant::now() + crate::relay_connect_timeout(Duration::from_secs(15));
        while self.relays_up().await.is_empty() {
            if self.closed.load(Ordering::Acquire) {
                return unavailable("the signer connection is closed");
            }
            if Instant::now() >= until {
                return unavailable("none of the signer's relays can be reached");
            }
            crate::rt::time::sleep(Duration::from_millis(50)).await;
        }
        Ok(())
    }

    fn answers(&self) -> Filter {
        Filter::new().pubkey(self.keys.public_key()).kind(Kind::NostrConnect).limit(0)
    }

    async fn listen(&self) -> Result<(), SignerError> {
        self.client.subscribe(self.answers()).with_id(SubscriptionId::new(LISTENING)).await.map(drop).map_err(SignerError::unavailable)
    }

    /// The relays an answer could come by, and which connection of theirs it is. A relay that is
    /// connected but hasn't taken the subscription yet would drop an answer to a quick signer.
    async fn relays_up(&self) -> HashMap<RelayUrl, u64> {
        // device-clock: held against nostr-sdk's own stamp of the connection.
        let now = Timestamp::now().as_secs();
        let mut up = HashMap::new();
        for (url, relay) in self.client.relays().await {
            if relay.status() != RelayStatus::Connected {
                continue;
            }
            let connection = relay.stats().success() as u64;
            if locked(&self.listening).get(&url) == Some(&connection) {
                up.insert(url, connection);
                continue;
            }
            if now.saturating_sub(relay.stats().connected_at().as_secs()) >= SAID_NOTHING_SECS {
                up.insert(url.clone(), connection);
            }
            // nostr-sdk tells connections apart by the second, and leaves a socket that came back
            // within one without its subscription.
            if locked(&self.told).insert(url, connection) != Some(connection) {
                let _ = relay
                    .send_msg(ClientMessage::Req {
                        subscription_id: std::borrow::Cow::Owned(SubscriptionId::new(LISTENING)),
                        filters: vec![std::borrow::Cow::Owned(self.answers())],
                    })
                    .await;
            }
        }
        up
    }

    /// One event from the relays. Only the signer's own answers get past here.
    fn hear(&self, event: &Event) {
        if event.kind != Kind::NostrConnect || self.remote.get().is_some_and(|remote| *remote != event.pubkey) {
            return;
        }
        let Ok(plain) = nip44::decrypt(self.keys.secret_key(), &event.pubkey, &event.content) else { return };
        let Ok(message) = serde_json::from_str::<Value>(&plain) else { return };
        if message.get("method").is_some() {
            return;
        }
        let text = |key: &str| message.get(key).and_then(Value::as_str).filter(|s| !s.is_empty());
        if self.remote.get().is_none() {
            // A bare "ack" would let anyone on the relay pair as the signer.
            let Hello::Await(secret) = &self.hello else { return };
            if text("result") != Some(secret.as_str()) || self.remote.set(event.pubkey).is_err() {
                return;
            }
        }
        *locked(&self.heard) = Some(Instant::now());
        self.silent.store(false, Ordering::Release);
        if let Some(id) = text("id") {
            locked(&self.pings).answered(id);
        }
        let error = text("error");
        let reply = match (text("result"), error) {
            (Some("auth_url"), Some(url)) => match Url::parse(url) {
                Ok(url) if matches!(url.scheme(), "https" | "http") => Reply::Page(url),
                _ => return,
            },
            (_, Some(error)) => Reply::Answer(Err(error.to_string())),
            _ => Reply::Answer(Ok(message.get("result").cloned().unwrap_or(Value::Null))),
        };
        let pending = locked(&self.pending);
        let waiter = text("id").and_then(|id| pending.get(id)).or_else(|| pending.get(HELLO));
        if let Some(waiter) = waiter {
            let _ = waiter.send(reply);
        }
    }

    /// Meet the signer, once: every request waits on the same introduction.
    async fn meet(self: &Arc<Self>) -> Result<(), SignerError> {
        self.met
            .get_or_try_init(|| async {
                match &self.hello {
                    Hello::Known => self.connect().await,
                    Hello::Introduce(secret) => {
                        self.connect().await?;
                        self.introduce(secret.as_deref()).await
                    }
                    Hello::Await(_) => {
                        // Before the relays open, so a signer that is quick isn't missed.
                        let (tx, mut rx) = mpsc::unbounded_channel();
                        locked(&self.pending).insert(HELLO.to_string(), tx);
                        let _waiting = Waiting { inner: self, ids: vec![HELLO.to_string()] };
                        self.connect().await?;
                        match crate::rt::time::timeout(self.patience, rx.recv()).await {
                            Ok(Some(Reply::Closed) | None) => unavailable("the signer connection is closed"),
                            Ok(Some(_)) => Ok(()),
                            Err(_) => unavailable("the signer never connected"),
                        }
                    }
                }
            })
            .await
            .map(drop)
    }

    async fn introduce(&self, secret: Option<&str>) -> Result<(), SignerError> {
        let remote = self.remote.get().map(PublicKey::to_hex).unwrap_or_default();
        let params = vec![remote, secret.unwrap_or_default().to_string(), crate::signer::nip46_perms(), crate::signer::nip46_metadata()];
        // Whatever it says instead of an error is a yes: only the signer's own key gets heard.
        self.ask("connect", params, self.patience).await.map(drop)
    }

    /// Whose signer this is, asked once and held to the account on record.
    async fn identify(self: &Arc<Self>) -> Result<PublicKey, SignerError> {
        if let Some(user) = self.identity.get() {
            return Ok(*user);
        }
        let inner = self.clone();
        // Not the caller's to drive: one that stops polling would hold up all who wait with it.
        crate::db::spawn_bound(async move { inner.identify_once().await }).await.map_err(SignerError::unavailable)?
    }

    async fn identify_once(self: &Arc<Self>) -> Result<PublicKey, SignerError> {
        let asked = Instant::now();
        self.identity
            .get_or_try_init(|| async {
                // Everyone who waited on a failed introduction shares its answer.
                if let Some((_, why)) = locked(&self.unmet).as_ref().filter(|(at, _)| *at >= asked) {
                    return Err(why.clone());
                }
                let met = self.introduced().await;
                if let Err(why) = &met {
                    *locked(&self.unmet) = Some((Instant::now(), why.clone()));
                }
                met
            })
            .await
            .copied()
    }

    async fn introduced(self: &Arc<Self>) -> Result<PublicKey, SignerError> {
        self.meet().await?;
        let mut answer = self.ask("get_public_key", vec![], self.patience).await;
        // A signer that keeps no record of its clients has to be met again, and may say nothing
        // until it is.
        if matches!(self.hello, Hello::Known) && answer.is_err() && !self.closed.load(Ordering::Acquire) {
            match self.introduce(None).await {
                Err(e) if e.fault() == SignerFault::Unavailable => return Err(e),
                _ => answer = self.ask("get_public_key", vec![], self.patience).await,
            }
        }
        let user = match answer {
            Ok(said) => said.as_str().and_then(|s| PublicKey::parse(s).ok()).ok_or_else(|| SignerError::backend("the signer didn't say whose it is"))?,
            Err(e) if matches!(self.hello, Hello::Known) && unknown_to(&e) => return Err(SignerError::of(SignerFault::Refused, FORGOTTEN)),
            Err(e) => return Err(e),
        };
        match self.expected.get() {
            Some(expected) if *expected != user => unavailable(OTHER_ACCOUNT),
            _ => Ok(user),
        }
    }

    /// On a task of its own: a caller that stops polling would keep its slot from the others.
    async fn request(self: &Arc<Self>, method: &'static str, params: Vec<String>) -> Result<Value, SignerError> {
        struct Dropped(crate::rt::JoinHandle<Result<Value, SignerError>>);
        impl Drop for Dropped {
            fn drop(&mut self) {
                self.0.abort();
            }
        }
        let inner = self.clone();
        let mut asking = Dropped(crate::db::spawn_bound(async move { inner.request_in_turn(method, params).await }));
        (&mut asking.0).await.map_err(SignerError::unavailable)?
    }

    async fn request_in_turn(&self, method: &str, params: Vec<String>) -> Result<Value, SignerError> {
        let _slot = self.slots.acquire().await.map_err(SignerError::unavailable)?;
        let answer = self.ask(method, params, self.patience).await;
        // The same words may refuse this one request, or say the pairing is gone.
        if answer.as_ref().is_err_and(unknown_to) && self.ask_briefly("get_public_key", PING_LIMIT).await.is_err_and(|e| unknown_to(&e)) {
            return Err(SignerError::of(SignerFault::Refused, FORGOTTEN));
        }
        answer
    }

    fn envelope(&self, id: &str, method: &str, params: &[String]) -> Result<Event, SignerError> {
        let remote = self.remote.get().ok_or_else(|| SignerError::unavailable("the signer isn't known yet"))?;
        let message = json!({ "id": id, "method": method, "params": params }).to_string();
        let content = nip44::encrypt(self.keys.secret_key(), remote, message, nip44::Version::V2).map_err(SignerError::backend)?;
        EventBuilder::new(Kind::NostrConnect, content).tag(Tag::public_key(*remote)).finalize_on_clock(&self.keys).map_err(SignerError::backend)
    }

    /// Ask what no person has to decide, and isn't worth asking twice.
    async fn ask_briefly(&self, method: &str, limit: Duration) -> Result<Value, SignerError> {
        self.ask_for(method, vec![], limit, true).await
    }

    async fn ask(&self, method: &str, params: Vec<String>, patience: Duration) -> Result<Value, SignerError> {
        let patience = if self.silent.load(Ordering::Acquire) { patience.min(SHORT_PATIENCE) } else { patience };
        self.ask_for(method, params, patience, false).await
    }

    /// Ask, and wait for as long as the answer is worth waiting for: `patience` for a signer that
    /// shows no sign of life, [`APPROVAL_LIMIT`] for one that does.
    async fn ask_for(&self, method: &str, params: Vec<String>, patience: Duration, brief: bool) -> Result<Value, SignerError> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut waiting = Waiting { inner: self, ids: Vec::new() };
        let mut register = || {
            let id = new_id();
            locked(&self.pending).insert(id.clone(), tx.clone());
            waiting.ids.push(id.clone());
            id
        };
        let event = self.envelope(&register(), method, &params)?;
        if self.closed.load(Ordering::Acquire) {
            return unavailable("the signer connection is closed");
        }
        let started = Instant::now();
        let mut on = self.relays_up().await;
        let mut sending: Vec<BoxedFuture<'_, ()>> = vec![self.publish(event.clone(), None)];
        // A signer that hasn't met this app yet may take a ping from it for a stranger's.
        let pings = !brief && method != "connect";
        let fresh = locked(&self.heard).is_some_and(|at| at.elapsed() < FRESH);
        if pings && !fresh {
            sending.extend(self.ping());
        }
        // When the relay an answer would have come by was found to have dropped.
        let mut dropped: Option<Instant> = None;
        let mut asked_again = brief;
        loop {
            let reply = {
                let next = crate::rt::time::timeout(LOOK.min(patience), rx.recv());
                tokio::pin!(next);
                loop {
                    if sending.is_empty() {
                        break next.await;
                    }
                    let sent = futures_util::future::select_all(sending.iter_mut());
                    match futures_util::future::select(&mut next, sent).await {
                        futures_util::future::Either::Left((reply, _)) => break reply,
                        futures_util::future::Either::Right(((_, at, _), _)) => drop(sending.swap_remove(at)),
                    }
                }
            };
            match reply {
                Ok(Some(Reply::Answer(Ok(value)))) => return Ok(value),
                Ok(Some(Reply::Answer(Err(error)))) => {
                    let fault = if refusal(&error) { SignerFault::Refused } else { SignerFault::Failed };
                    return Err(SignerError::of(fault, error));
                }
                Ok(Some(Reply::Page(url))) => {
                    self.open_page(url);
                    continue;
                }
                Ok(Some(Reply::Closed) | None) => return unavailable("the signer connection is closed"),
                Err(_) => {}
            }

            let waited = started.elapsed();
            let there = locked(&self.heard).is_some_and(|at| at >= started);
            if waited >= if there && !brief { APPROVAL_LIMIT } else { patience } {
                self.silent.store(!there, Ordering::Release);
                return unavailable(if there { "the signer didn't decide in time" } else { "the signer isn't answering" });
            }
            if !there && pings && waited >= PING_AFTER {
                sending.extend(self.ping());
            }
            for (relay, connection) in self.relays_up().await {
                match on.insert(relay.clone(), connection) {
                    Some(before) if before == connection => continue,
                    Some(_) => dropped = Some(Instant::now()),
                    None => {}
                }
                sending.push(self.publish(event.clone(), Some(relay)));
            }
            // The answer went by while no relay was carrying it to us, or the signer was away when
            // it was asked: signers ignore an event they have seen, so it is asked as a new one, once.
            let missed = locked(&self.pings).missed.is_some_and(|at| at > started);
            if !asked_again && (missed || dropped.is_some_and(|at| at.elapsed() >= LOST_AFTER)) {
                asked_again = true;
                let again = self.envelope(&register(), method, &params)?;
                sending.push(self.publish(again, None));
            }
        }
    }

    /// A ping, unless one was just sent.
    fn ping(&self) -> Option<BoxedFuture<'_, ()>> {
        let id = locked(&self.pings).due()?;
        let ping = self.envelope(&id, "ping", &[]).ok()?;
        Some(self.publish(ping, None))
    }

    /// A relay's refusal isn't the signer's, so it only shows as silence.
    fn publish(&self, event: Event, to: Option<RelayUrl>) -> BoxedFuture<'_, ()> {
        Box::pin(async move {
            let sent = match to {
                Some(relay) => self.client.send_event(&event).to([relay]).await,
                None => self.client.send_event(&event).await,
            };
            match sent {
                Ok(out) if out.success.is_empty() => crate::log_warn!("[Signer] no relay took a request: {:?}", out.failed),
                Err(e) => crate::log_warn!("[Signer] request not sent: {e}"),
                Ok(_) => {}
            }
        })
    }

    fn open_page(&self, url: Url) {
        let url = url.to_string();
        let mut pages = locked(&self.pages);
        pages.retain(|_, at| at.elapsed() < PAGE_AGAIN_AFTER);
        if pages.insert(url.clone(), Instant::now()).is_none() {
            crate::traits::emit_event_json("bunker_auth_url", json!({ "url": url }));
        }
    }
}

fn new_id() -> String {
    use ::rand::RngCore;
    let mut bytes = [0u8; 8];
    ::rand::rngs::OsRng.fill_bytes(&mut bytes);
    crate::simd::hex::bytes_to_hex_string(&bytes)
}

#[cfg(test)]
mod tests;

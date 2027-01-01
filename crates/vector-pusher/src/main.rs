//! The blind pusher. It listens for sealed push requests addressed to it, opens the one part
//! sealed to it (a device's push address and VAPID key), and forwards an encrypted body it
//! cannot read. It never learns who asked or who the device belongs to, and for DMs keeps
//! nothing: no endpoints, no keys, no delivery log. Counts only.
//!
//! Communities ring through [`bells`]: phones register with settings and a push address sealed
//! under a key only members hold, and a sender's one request carries it. What is kept opens for
//! no one without a member's keys, and is sealed once more on disk.
//!
//! Environment:
//! - `PUSHER_KEY_FILE`: hex secret key, created (0600) on first run. Default `pusher.key`.
//! - `PUSHER_RELAYS`: comma-separated relays to listen on. Default Vector's.
//! - `PUSHER_SUBJECT`: the VAPID `sub` claim push services may contact. Default
//!   `https://vectorapp.io`.
//! - `PUSHER_REPORT_SECS`: how often the counts are printed. Default 600.
//! - `PUSHER_HOLDS_FILE`: where held capability ids live across restarts. Default
//!   `holds.json`. Random ids and times, nothing else.
//! - `PUSHER_BELLS_DIR`: where bells are kept, sealed. Default `bells`.
//! - `PUSHER_REST_KEY_FILE`: the hex key they are sealed with, created (0600) on first run.
//!   Default `bells.key`. Kept on another disk, a copy of the first shows nothing.
//! - `PUSHER_BELLS_MB`: the most memory those take. Default 2048.

mod bells;
mod deliver;
mod net;
mod store;
#[cfg(test)]
mod testing;

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use futures_util::StreamExt;
use nostr_sdk::prelude::*;
use vector_push::bell::{courier::{Pool, Ready}, wire, Answer, Op};

use deliver::Try;
use vector_push::{request, ticket, vapid, webpush, Incoming, Request, HOLD_FOREVER};

/// A contact may wake a device about this often: a burst, then one per interval.
const BURST: f64 = 20.0;
const REFILL_EVERY: Duration = Duration::from_secs(3);
/// A push service that answered 404/410 is not asked again for this long.
const GONE_FOR: Duration = Duration::from_secs(3600);
const MAX_TTL: u32 = 7 * 24 * 3600;
/// Deliveries talking to push services at once; the rest wait their turn.
const IN_FLIGHT: usize = 256;
/// The same for bells, so a message to thousands never holds up a DM: to the services nearly
/// every phone uses, to others that have been taking pushes, and to those nobody knows.
const BELLS_IN_FLIGHT: usize = 512;
const PROVEN_IN_FLIGHT: usize = 128;
const UNTRIED_IN_FLIGHT: usize = 256;
/// What one push service may have in flight of the last two.
const PROVEN_EACH: usize = 32;
const UNTRIED_EACH: usize = 8;
/// A push service nobody has seen working is waited for this long.
const UNTRIED_WAIT: Duration = Duration::from_secs(5);
/// Parts of long lists being published at once, everyone's in turn, and the length up to which
/// one needn't wait: a moderator's app gives up after 12 seconds.
const LISTS_AT_ONCE: usize = 8;
/// Short answers on their way to the relays at once.
const ANSWERS_AT_ONCE: usize = 512;
/// How long a relay may take to confirm an answer before the next one goes.
const ANSWER_WAIT: Duration = Duration::from_secs(2);
/// Bells waiting out a push service's "slow down".
const RESTING: usize = 20_000;
/// Signed headers kept for reuse, about 500 bytes each.
const HEADERS: usize = 100_000;
/// How often the subscription is asked for again, and how soon after a relay closes it.
const RENEW: Duration = Duration::from_secs(60);
const REASK: Duration = Duration::from_secs(5);
/// How soon a dropped relay is tried again.
const RETRY_RELAY: Duration = Duration::from_secs(2);
/// How long a push service keeps a bell for a phone that is off.
const BELL_TTL: u32 = 2 * 24 * 3600;
/// Requests waiting or in flight before new ones are dropped, so a flood can't grow memory.
const QUEUE_LIMIT: usize = 20_000;
/// The same for requests about Communities, counted apart so they never crowd out a DM.
const BELL_LIMIT: usize = 4_096;
/// Waits before each retry of a push the service couldn't take yet ("slow down", or a 5xx).
const RETRY_AFTER: [u64; 3] = [2, 10, 30];
/// A service's own Retry-After is honoured up to this.
const MAX_RETRY_WAIT: u64 = 120;

#[derive(Default)]
struct Stats {
    delivered: AtomicU64,
    gone: AtomicU64,
    failed: AtomicU64,
    rejected: AtomicU64,
    limited: AtomicU64,
    held: AtomicU64,
    controls: AtomicU64,
    retried: AtomicU64,
    overflow: AtomicU64,
}

struct Pusher {
    keys: Keys,
    subject: String,
    headers: vapid::Headers,
    http: reqwest::Client,
    stats: Stats,
    seen: Mutex<(HashSet<EventId>, VecDeque<EventId>)>,
    buckets: Mutex<HashMap<String, (f64, Instant)>>,
    gone: Mutex<HashMap<String, Instant>>,
    /// Capability id → unix seconds its pushes are held until (`HOLD_FOREVER` for a block).
    holds: Mutex<HashMap<String, u64>>,
    holds_file: String,
    slots: tokio::sync::Semaphore,
    pending: AtomicUsize,
    client: Client,
    bells: Option<std::sync::mpsc::Sender<bells::Job>>,
    bell_stats: Arc<bells::Stats>,
    bell_pending: AtomicUsize,
    resting: AtomicUsize,
    lists: tokio::sync::Semaphore,
    answering: tokio::sync::Semaphore,
    known: deliver::Turns,
    proven: deliver::Turns,
    untried: deliver::Turns,
}

/// One push to one address.
struct Push<'a> {
    endpoint: &'a str,
    vapid: &'a str,
    body: &'a [u8],
    ttl: u32,
    /// How long to wait for an answer, when not as long as for any other.
    wait: Option<Duration>,
    /// Whether its signed header is kept for the next push. Never for a DM's.
    keep: bool,
}

/// What one try at a push service came to.
enum Outcome {
    Delivered,
    Gone,
    /// Worth another try, after the service's own wait if it named one.
    Retry(Option<u64>),
    /// No answer at all, which is worth another try too.
    Silent,
    Failed(String),
}

#[tokio::main]
async fn main() {
    let keys = load_keys(&std::env::var("PUSHER_KEY_FILE").unwrap_or_else(|_| "pusher.key".into()));
    let relays: Vec<String> = std::env::var("PUSHER_RELAYS")
        .map(|s| s.split(',').map(|r| r.trim().to_string()).filter(|r| !r.is_empty()).collect())
        .unwrap_or_else(|_| vector_push::DEFAULT_PUSHER_RELAYS.iter().map(|r| r.to_string()).collect());
    let subject = std::env::var("PUSHER_SUBJECT").unwrap_or_else(|_| "https://vectorapp.io".into());
    let holds_file = std::env::var("PUSHER_HOLDS_FILE").unwrap_or_else(|_| "holds.json".into());
    let holds: HashMap<String, u64> = std::fs::read_to_string(&holds_file).ok().and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    println!("vector-pusher {} listening on {}", keys.public_key().to_hex(), relays.join(", "));

    let bells_dir = std::env::var("PUSHER_BELLS_DIR").unwrap_or_else(|_| "bells".into());
    let rest_file = std::env::var("PUSHER_REST_KEY_FILE").unwrap_or_else(|_| "bells.key".into());
    let budget = std::env::var("PUSHER_BELLS_MB").ok().and_then(|v| v.parse::<usize>().ok()).map(|mb| mb << 20);
    let (ready, due) = tokio::sync::mpsc::unbounded_channel();
    let bell_stats = Arc::new(bells::Stats::default());
    // DMs go on ringing whatever is wrong with the disk.
    let bells = load_rest_key(&rest_file)
        .and_then(|rest| bells::start(bells_dir.into(), rest, budget, ready, bell_stats.clone()))
        .inspect_err(|e| eprintln!("bells are off: {e}"))
        .ok();

    let client = ClientBuilder::new().build();
    let pusher = Arc::new(Pusher {
        keys: keys.clone(),
        subject,
        headers: vapid::Headers::new(HEADERS),
        http: net::client(),
        stats: Stats::default(),
        seen: Mutex::new((HashSet::new(), VecDeque::new())),
        buckets: Mutex::new(HashMap::new()),
        gone: Mutex::new(HashMap::new()),
        holds: Mutex::new(holds),
        holds_file,
        slots: tokio::sync::Semaphore::new(IN_FLIGHT),
        pending: AtomicUsize::new(0),
        client: client.clone(),
        bells,
        bell_stats,
        bell_pending: AtomicUsize::new(0),
        resting: AtomicUsize::new(0),
        known: deliver::Turns::new(BELLS_IN_FLIGHT),
        proven: deliver::Turns::new(PROVEN_EACH),
        untried: deliver::Turns::new(UNTRIED_EACH),
        lists: tokio::sync::Semaphore::new(LISTS_AT_ONCE),
        answering: tokio::sync::Semaphore::new(ANSWERS_AT_ONCE),
    });
    pusher.deliver(due);

    for relay in &relays {
        // The default waits longer the more often a relay has ever failed, up to a minute deaf.
        if let Err(e) = client.add_relay(relay.as_str()).retry_interval(RETRY_RELAY).adjust_retry_interval(false).await {
            eprintln!("relay {relay}: {e}");
        }
    }
    client.connect().await;
    // A relay may drop a subscription and keep the connection, with or without saying so.
    let mut subscription = Subscription::new(client.clone(), keys.public_key());
    subscription.renew().await;

    let reporter = pusher.clone();
    tokio::spawn(async move {
        let every = std::env::var("PUSHER_REPORT_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(600);
        let mut tick = tokio::time::interval(Duration::from_secs(every));
        tick.tick().await;
        loop {
            tick.tick().await;
            reporter.report();
        }
    });

    let mut notifications = client.notifications();
    loop {
        tokio::select! {
            n = notifications.next() => {
                let Some(n) = n else { break };
                if let ClientNotification::Message { relay_url, message } = &n {
                    if let RelayMessage::Closed { subscription_id, message } = message.as_ref() {
                        if **subscription_id == subscription.id {
                            eprintln!("relay {relay_url} closed the subscription, asking again: {message}");
                            subscription.closed();
                        }
                    }
                }
                if let ClientNotification::Event { event, .. } = n {
                    if event.kind == Kind::Custom(request::KIND) && pusher.first_sighting(event.id) {
                        if pusher.pending.fetch_add(1, Ordering::Relaxed) >= QUEUE_LIMIT {
                            pusher.pending.fetch_sub(1, Ordering::Relaxed);
                            pusher.stats.overflow.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                        let pusher = pusher.clone();
                        tokio::spawn(async move {
                            pusher.handle(*event).await;
                            pusher.pending.fetch_sub(1, Ordering::Relaxed);
                        });
                    }
                }
            }
            _ = tokio::time::sleep_until(subscription.due) => subscription.renew().await,
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    pusher.report();
}

/// The standing request for what is addressed to us.
struct Subscription {
    client: Client,
    me: PublicKey,
    /// Anything older than the relay's short memory is gone anyway. It never moves: a relay holds
    /// live events to it too, and an app's clock may be behind.
    since: Timestamp,
    id: SubscriptionId,
    due: tokio::time::Instant,
    /// How long after the next close to ask again.
    wait: Duration,
    refused: bool,
    asked: bool,
}

impl Subscription {
    fn new(client: Client, me: PublicKey) -> Self {
        let since = Timestamp::from_secs(Timestamp::now().as_secs().saturating_sub(120));
        Subscription { client, me, since, id: SubscriptionId::generate(), due: tokio::time::Instant::now(), wait: REASK, refused: false, asked: false }
    }

    /// Under a fresh name every time: the relay pool sends nothing for a name it still holds.
    async fn renew(&mut self) {
        // Closes are forgotten once a whole round passes without one.
        if !std::mem::take(&mut self.refused) {
            self.wait = REASK;
        }
        self.due = tokio::time::Instant::now() + RENEW;
        let old = std::mem::replace(&mut self.id, SubscriptionId::generate());
        let mut filter = Filter::new().kind(Kind::Custom(request::KIND)).pubkey(self.me).since(self.since);
        // Asking again is for what comes next: what a relay kept has been handled.
        if std::mem::replace(&mut self.asked, true) {
            filter = filter.limit(0);
        }
        match self.client.subscribe(filter).with_id(self.id.clone()).await {
            Ok(out) => out.failed.iter().for_each(|(relay, why)| eprintln!("subscribe {relay}: {why}")),
            Err(e) => eprintln!("subscribe: {e}"),
        }
        // After the new one, so nothing falls between them.
        let _ = self.client.unsubscribe(&old).await;
    }

    /// A relay closed it: ask again soon, and less often each time it keeps happening.
    fn closed(&mut self) {
        self.due = self.due.min(tokio::time::Instant::now() + self.wait);
        self.wait = (self.wait * 2).min(RENEW);
        self.refused = true;
    }
}

impl Pusher {
    /// The same request arrives once per relay it was published to.
    fn first_sighting(&self, id: EventId) -> bool {
        let mut seen = self.seen.lock().unwrap();
        if !seen.0.insert(id) {
            return false;
        }
        seen.1.push_back(id);
        if seen.1.len() > 20_000 {
            if let Some(old) = seen.1.pop_front() {
                seen.0.remove(&old);
            }
        }
        true
    }

    async fn handle(&self, event: Event) {
        // The relay pool has checked its ID and signature before handing it over.
        let shared = wire::Conversation::new(self.keys.secret_key(), &event.pubkey);
        let opened = shared.and_then(|shared| Incoming::open_with(&shared, &event).map(|what| (shared, what)));
        let req = match opened {
            Ok((_, Incoming::Push(req))) => req,
            Ok((_, Incoming::Control(ctl))) => return self.control(ctl.ctl),
            Ok((shared, Incoming::Bell(ops))) => return self.bell(&shared, event.pubkey, ops).await,
            Err(_) => {
                self.stats.rejected.fetch_add(1, Ordering::Relaxed);
                return;
            }
        };
        let Some((cap, body, ttl)) = self.open(req) else {
            self.stats.rejected.fetch_add(1, Ordering::Relaxed);
            return;
        };
        if self.is_held(&cap.cap) {
            self.stats.held.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if self.is_gone(&cap.endpoint) {
            self.stats.gone.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if !self.take_token(&cap.cap) || !self.take_token(&cap.endpoint) {
            self.stats.limited.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let started = Instant::now();
        for (attempt, wait) in std::iter::once(0).chain(RETRY_AFTER).enumerate() {
            if attempt > 0 {
                self.stats.retried.fetch_add(1, Ordering::Relaxed);
                tokio::time::sleep(Duration::from_secs(wait)).await;
            }
            let Ok(_slot) = self.slots.acquire().await else { return };
            let tried = self.attempt(&Push { endpoint: &cap.endpoint, vapid: &cap.vapid, body: &body, ttl, wait: None, keep: false }).await;
            drop(_slot);
            match tried {
                Outcome::Delivered => {
                    self.stats.delivered.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                Outcome::Gone => {
                    self.gone.lock().unwrap().insert(cap.endpoint, Instant::now());
                    self.stats.gone.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                Outcome::Silent if started.elapsed().as_secs() >= u64::from(ttl) => break,
                Outcome::Silent => {}
                Outcome::Retry(asked) => {
                    // The service named its own wait: take it, then let the loop's own wait stack on top.
                    if let Some(secs) = asked {
                        tokio::time::sleep(Duration::from_secs(secs.min(MAX_RETRY_WAIT))).await;
                    }
                    if started.elapsed().as_secs() >= u64::from(ttl) {
                        break;
                    }
                }
                Outcome::Failed(why) => {
                    eprintln!("push failed: {why}");
                    self.stats.failed.fetch_add(1, Ordering::Relaxed);
                    return;
                }
            }
        }
        eprintln!("push given up after retries");
        self.stats.failed.fetch_add(1, Ordering::Relaxed);
    }

    /// Hand a request to the bells, and publish what they answer to the key that asked.
    async fn bell(&self, shared: &wire::Conversation, from: PublicKey, ops: Vec<Op>) {
        let Some(bells) = &self.bells else { return };
        let (tx, rx) = tokio::sync::oneshot::channel();
        if self.bell_pending.fetch_add(1, Ordering::Relaxed) >= BELL_LIMIT || bells.send(bells::Job::Handle(ops, tx)).is_err() {
            self.bell_pending.fetch_sub(1, Ordering::Relaxed);
            self.stats.overflow.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let done = rx.await.unwrap_or_default();
        self.bell_pending.fetch_sub(1, Ordering::Relaxed);
        let long = done.answers.len() > bells::LONG;
        // A lone short one needs no relay's word, and `send_event` would check our own signature.
        let brief = done.answers.len() == 1 && done.answers[0].answers.iter().all(|(_, a)| !matches!(a, Answer::List { .. }));
        for a in done.answers {
            let _turn = if long { self.lists.acquire().await.ok() } else { None };
            let Ok(event) = wire::answer_with(shared, &self.keys, &from, &a) else { continue };
            if brief {
                // No more at once than a relay's queue holds, or the rest are dropped.
                let _turn = self.answering.acquire().await;
                let _ = self.client.send_msg(ClientMessage::event(event)).wait_until_sent(ANSWER_WAIT).await;
            } else {
                // Paced by the relay's word that each part arrived.
                let _ = tokio::time::timeout(ANSWER_WAIT, self.client.send_event(&event)).await;
            }
        }
    }

    /// Encrypt and send bells as they fall due, everyone's turn coming round.
    fn deliver(self: &Arc<Self>, mut due: tokio::sync::mpsc::UnboundedReceiver<Ready>) {
        let me = self.clone();
        tokio::spawn(async move {
            while let Some(r) = due.recv().await {
                me.queue(Try { ready: r, tries: 0 });
            }
        });
        let pools = [(Pool::Known, BELLS_IN_FLIGHT), (Pool::Proven, PROVEN_IN_FLIGHT), (Pool::Untried, UNTRIED_IN_FLIGHT)];
        for pool in pools.into_iter().flat_map(|(p, n)| std::iter::repeat_n(p, n)) {
            let me = self.clone();
            tokio::spawn(async move {
                let turns = me.turns(pool);
                loop {
                    let t = turns.next().await;
                    let beside = t.ready.beside;
                    let silent = me.push_bell(t).await;
                    turns.done(&beside, silent && pool != Pool::Known);
                }
            });
        }
    }

    fn turns(&self, pool: Pool) -> &deliver::Turns {
        match pool {
            Pool::Known => &self.known,
            Pool::Proven => &self.proven,
            Pool::Untried => &self.untried,
        }
    }

    fn queue(&self, t: Try) {
        if !self.turns(t.ready.pool).push(t) {
            self.bell_stats.failed.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Whether its service never answered.
    async fn push_bell(self: &Arc<Self>, t: Try) -> bool {
        let r = &t.ready;
        let end = r.end();
        let tell = |job| self.bells.as_ref().is_some_and(|b| b.send(job).is_ok());
        if !r.usable() {
            tell(bells::Job::Gone(r.hand.dev));
            return false;
        }
        let wait = (r.pool == Pool::Untried).then_some(UNTRIED_WAIT);
        let tried = match r.body() {
            Ok(body) => self.attempt(&Push { endpoint: &end.url, vapid: &end.vapid, body: &body, ttl: BELL_TTL, wait, keep: true }).await,
            Err(e) => Outcome::Failed(e.to_string()),
        };
        let silent = matches!(tried, Outcome::Silent);
        match tried {
            Outcome::Delivered => {
                self.bell_stats.pushed.fetch_add(1, Ordering::Relaxed);
                tell(bells::Job::Took { url: end.url.clone(), ok: true });
            }
            Outcome::Gone => {
                self.bell_stats.gone.fetch_add(1, Ordering::Relaxed);
                tell(bells::Job::Gone(r.hand.dev));
            }
            Outcome::Retry(_) | Outcome::Silent => {
                if silent {
                    tell(bells::Job::Took { url: end.url.clone(), ok: false });
                }
                let asked = if let Outcome::Retry(a) = tried { a } else { None };
                let wait = RETRY_AFTER.get(t.tries).map(|w| w + asked.unwrap_or(0).min(MAX_RETRY_WAIT));
                let (Some(wait), true) = (wait, self.resting.load(Ordering::Relaxed) < RESTING) else {
                    self.bell_stats.failed.fetch_add(1, Ordering::Relaxed);
                    return silent;
                };
                self.resting.fetch_add(1, Ordering::Relaxed);
                let me = self.clone();
                // Nobody's turn is spent waiting.
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                    me.resting.fetch_sub(1, Ordering::Relaxed);
                    me.queue(Try { ready: t.ready, tries: t.tries + 1 });
                });
            }
            Outcome::Failed(_) => drop(self.bell_stats.failed.fetch_add(1, Ordering::Relaxed)),
        }
        silent
    }

    async fn attempt(&self, push: &Push<'_>) -> Outcome {
        if net::is_private_literal(push.endpoint) {
            return Outcome::Failed("not a public address".into());
        }
        let signed = if push.keep {
            self.headers.authorization(push.vapid, push.endpoint, &self.subject, unix_now())
        } else {
            vapid::authorization_fast(push.vapid, push.endpoint, &self.subject, unix_now())
        };
        let auth = match signed {
            Ok(a) => a,
            Err(e) => return Outcome::Failed(e.to_string()),
        };
        let mut req = self
            .http
            .post(sink().unwrap_or(push.endpoint))
            .header("TTL", push.ttl.to_string())
            .header("Urgency", "high")
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream")
            .header("Authorization", auth)
            .body(push.body.to_vec());
        if let Some(wait) = push.wait {
            req = req.timeout(wait);
        }
        match req.send().await {
            Ok(r) => {
                let status = r.status().as_u16();
                let asked = r.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok());
                outcome(status, asked)
            }
            Err(e) if e.is_timeout() || e.is_connect() || e.is_request() => Outcome::Silent,
            Err(e) => Outcome::Failed(e.without_url().to_string()),
        }
    }

    fn open(&self, req: Request) -> Option<(ticket::Capability, Vec<u8>, u32)> {
        let body = req.body().ok()?;
        // Every honest body is exactly this size; anything else is not ours to send.
        if body.len() != webpush::BODY_LEN {
            return None;
        }
        let cap = ticket::unseal(self.keys.secret_key(), &req.s).ok()?;
        vapid::origin(&cap.endpoint)?;
        Some((cap, body, req.t.min(MAX_TTL)))
    }

    /// A device holding or releasing some of its contacts. Ids are only ever learned from a
    /// ticket's sealed part, so whoever names one owns it.
    fn control(&self, holds: Vec<vector_push::Hold>) {
        self.stats.controls.fetch_add(1, Ordering::Relaxed);
        let now = unix_now();
        let snapshot = {
            let mut map = self.holds.lock().unwrap();
            for h in holds.into_iter().take(10_000) {
                if h.c.len() != 32 || !h.c.bytes().all(|b| b.is_ascii_hexdigit()) {
                    continue;
                }
                if h.until == HOLD_FOREVER || h.until > now {
                    map.insert(h.c, h.until);
                } else {
                    map.remove(&h.c);
                }
            }
            map.retain(|_, until| *until == HOLD_FOREVER || *until > now);
            serde_json::to_string(&*map).unwrap_or_default()
        };
        let tmp = format!("{}.tmp", self.holds_file);
        if std::fs::write(&tmp, snapshot).and_then(|_| std::fs::rename(&tmp, &self.holds_file)).is_err() {
            eprintln!("holds not saved");
        }
    }

    fn is_held(&self, cap: &str) -> bool {
        self.holds.lock().unwrap().get(cap).is_some_and(|&until| until == HOLD_FOREVER || until > unix_now())
    }

    fn take_token(&self, key: &str) -> bool {
        let mut buckets = self.buckets.lock().unwrap();
        let now = Instant::now();
        if buckets.len() > 100_000 {
            buckets.retain(|_, (tokens, at)| *tokens < BURST || now.duration_since(*at) < REFILL_EVERY * 20);
        }
        let (tokens, at) = buckets.entry(key.to_string()).or_insert((BURST, now));
        *tokens = (*tokens + now.duration_since(*at).as_secs_f64() / REFILL_EVERY.as_secs_f64()).min(BURST);
        *at = now;
        if *tokens < 1.0 {
            return false;
        }
        *tokens -= 1.0;
        true
    }

    fn is_gone(&self, endpoint: &str) -> bool {
        let mut gone = self.gone.lock().unwrap();
        gone.retain(|_, at| at.elapsed() < GONE_FOR);
        gone.contains_key(endpoint)
    }

    fn report(&self) {
        let s = &self.stats;
        println!(
            "delivered {} held {} gone {} failed {} rejected {} limited {} controls {} retried {} overflow {} pending {}",
            s.delivered.load(Ordering::Relaxed),
            s.held.load(Ordering::Relaxed),
            s.gone.load(Ordering::Relaxed),
            s.failed.load(Ordering::Relaxed),
            s.rejected.load(Ordering::Relaxed),
            s.limited.load(Ordering::Relaxed),
            s.controls.load(Ordering::Relaxed),
            s.retried.load(Ordering::Relaxed),
            s.overflow.load(Ordering::Relaxed),
            self.pending.load(Ordering::Relaxed),
        );
        let b = &self.bell_stats;
        println!(
            "bells: phones {} rings {} registers {} moves {} refused {} pushed {} gone {} failed {} waiting {}",
            b.phones.load(Ordering::Relaxed),
            b.rings.load(Ordering::Relaxed),
            b.registers.load(Ordering::Relaxed),
            b.moves.load(Ordering::Relaxed),
            b.refused.load(Ordering::Relaxed),
            b.pushed.load(Ordering::Relaxed),
            b.gone.load(Ordering::Relaxed),
            b.failed.load(Ordering::Relaxed),
            b.waiting.load(Ordering::Relaxed),
        );
    }
}

fn outcome(status: u16, asked: Option<u64>) -> Outcome {
    match status {
        200..=299 => Outcome::Delivered,
        404 | 410 => Outcome::Gone,
        429 | 500..=599 => Outcome::Retry(asked),
        s => Outcome::Failed(format!("push service answered {s}")),
    }
}

fn load_keys(path: &str) -> Keys {
    if let Ok(hex) = std::fs::read_to_string(path) {
        return Keys::parse(hex.trim()).expect("unreadable pusher key");
    }
    let keys = Keys::generate();
    std::fs::write(path, keys.secret_key().to_secret_hex()).expect("cannot write pusher key");
    store::private(path.as_ref(), 0o600);
    keys
}

fn load_rest_key(path: &str) -> std::io::Result<[u8; 32]> {
    match std::fs::read_to_string(path) {
        Ok(hex) => Ok(Keys::parse(hex.trim()).map_err(|_| std::io::Error::other(format!("{path} is not a key")))?.secret_key().to_secret_bytes()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let k = Keys::generate();
            std::fs::write(path, k.secret_key().to_secret_hex())?;
            store::private(path.as_ref(), 0o600);
            Ok(k.secret_key().to_secret_bytes())
        }
        Err(e) => Err(e),
    }
}

/// Debug builds can post every push to one local address, to be read by a test.
fn sink() -> Option<&'static str> {
    static SINK: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    SINK.get_or_init(|| std::env::var("PUSHER_TEST_SINK").ok().filter(|_| cfg!(debug_assertions))).as_deref()
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Ring with the webpki roots, offering h2 before HTTP/1.1.
fn tls_config() -> rustls::ClientConfig {
    let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    let mut cfg = rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("ring supports TLS 1.2 and 1.3")
        .with_root_certificates(roots)
        .with_no_client_auth();
    cfg.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_slow_downs_and_outages_are_retried() {
        assert!(matches!(outcome(201, None), Outcome::Delivered));
        assert!(matches!(outcome(410, None), Outcome::Gone));
        assert!(matches!(outcome(429, Some(7)), Outcome::Retry(Some(7))));
        assert!(matches!(outcome(503, None), Outcome::Retry(None)));
        assert!(matches!(outcome(400, None), Outcome::Failed(_)));
        assert!(matches!(outcome(403, None), Outcome::Failed(_)), "a bad VAPID key won't fix itself");
        assert!(matches!(outcome(413, None), Outcome::Failed(_)));
    }
}

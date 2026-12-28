//! NIP-55 "offline" signer — an on-device signer app (Amber) reached over
//! local Android IPC instead of a relay.
//!
//! This is the third signer mode alongside `Local` (nsec in the `MY_SECRET_KEY`
//! vault) and `Bunker` (NIP-46 over relays, see [`crate::signer`]). A NIP-55
//! account holds **nothing secret on this device** — not even the client
//! keypair a bunker account keeps. Every signing op is a local IPC hop to the
//! signer app; no network, works offline.
//!
//! Layering:
//! - [`Nip55Backend`] is a platform hook (mirrors [`crate::traits::EventEmitter`]):
//!   the Android shell registers the concrete JNI/ContentResolver/Intent impl at
//!   startup. vector-core stays Tauri- and Android-decoupled. When no backend is
//!   registered (desktop, CLI, tests), every op returns a clean runtime error —
//!   never a compile-time platform stub, so a stray shared-call-site reference
//!   can't break the desktop build.
//! - [`Nip55Signer`] implements `VectorSigner` on top of the hook, so every
//!   existing `client.signer()` call site (DM seals, Blossom auth, Concord v2
//!   identity ops) uses it agnostically with no changes.
//!
//! Wire-identity: NIP-55 `sign_event` / `nip44_*` produce byte-identical output
//! to the local path (same NIP-01 id computation, same NIP-44 conversation key),
//! which is why an Amber account and a local account share communities without
//! forking. Fail-closed: a signer returning an event authored by the wrong
//! identity is rejected here, not silently published.

use std::sync::atomic::{AtomicU8, Ordering};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::Duration;

use nostr_sdk::prelude::*;

use crate::signer::{BoxedFuture, SignerError, SignerFault};

// ============================================================================
// Nip55Error — hook failure taxonomy
// ============================================================================

/// Failure modes of a NIP-55 signing operation, kept apart because each needs something else of
/// the person: say yes, open Vector, reinstall the signer, or nothing.
#[derive(Debug, Clone)]
pub enum Nip55Error {
    /// The person, or a remembered choice of theirs, said no.
    Declined,
    /// The signer's prompt went away unanswered: closed, or refused by the signer itself.
    Dismissed,
    /// Not remembered, and Vector isn't in front to prompt. MUST NEVER be read as a valid empty
    /// decrypt: a null cursor is an authorization signal, not data.
    NeedsForeground,
    /// No external signer resolvable: uninstalled, disabled, or no backend on this platform.
    Missing,
    /// Any other IPC / parse / transport failure. Transient.
    Ipc(String),
    /// The signer answered, with something that isn't what was asked for.
    BadReply(String),
}

impl std::fmt::Display for Nip55Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Nip55Error::Declined => write!(f, "external signer declined this operation"),
            Nip55Error::Dismissed => write!(f, "external signer was closed without an answer"),
            Nip55Error::NeedsForeground => write!(f, "external signer needs approval while the app is open"),
            Nip55Error::Missing => write!(f, "no external signer available"),
            Nip55Error::Ipc(msg) => write!(f, "external signer IPC error: {msg}"),
            Nip55Error::BadReply(msg) => write!(f, "external signer reply: {msg}"),
        }
    }
}

impl From<Nip55Error> for SignerError {
    fn from(e: Nip55Error) -> Self {
        let fault = match e {
            Nip55Error::Declined | Nip55Error::Dismissed => SignerFault::Refused,
            Nip55Error::NeedsForeground | Nip55Error::Missing | Nip55Error::Ipc(_) => SignerFault::Unavailable,
            Nip55Error::BadReply(_) => SignerFault::Failed,
        };
        SignerError::of(fault, e)
    }
}

impl std::error::Error for Nip55Error {}

// ============================================================================
// Nip55Backend — the platform hook (registered by the Android shell)
// ============================================================================

/// The Android-side transport for a NIP-55 signer. Implemented in the Tauri
/// shell (JNI + ContentResolver + Intent-for-result); registered once at
/// startup via [`set_nip55_backend`].
///
/// All methods are blocking (JNI) — [`Nip55Signer`] wraps each in
/// `spawn_blocking` behind a concurrency semaphore, so implementors may block
/// freely (including parking on an Activity-result condvar for the foreground
/// pairing/fallback path).
///
/// Hex strings are lowercase x-only pubkey hex. `current_user_hex` is always
/// the paired identity; passing it on every op lets Amber route to the right
/// account even if the user has several.
pub trait Nip55Backend: Send + Sync + 'static {
    /// Whether an external signer app is installed and resolvable. Cheap; the
    /// login screen and boot path call it to avoid offering a dead button.
    fn is_installed(&self) -> Result<bool, Nip55Error>;

    /// Pairing handshake (foreground `get_public_key` Intent). The user picks
    /// their identity and grants the remembered permission set. Returns
    /// `(user_pubkey, signer_package)`; the package is pinned for every
    /// subsequent op. Called ONCE at login — never again while signed in.
    fn get_public_key_pairing(&self, perms_json: &str) -> Result<(String, String), Nip55Error>;

    /// Fast, silent background ContentResolver op. `method` is the uppercase
    /// content-authority suffix (`SIGN_EVENT`, `NIP44_DECRYPT`, ...); `data` is
    /// the payload (event JSON / plaintext / ciphertext); `counterparty` is the
    /// other party's pubkey hex (empty for `SIGN_EVENT`). Returns a TRI-STATE
    /// the caller must not collapse (see [`Nip55ResolverOutcome`]).
    fn resolver_op(
        &self,
        method: &str,
        data: &str,
        counterparty: &str,
        current_user: &str,
    ) -> Nip55ResolverOutcome;

    /// Foreground Intent fallback (may block up to the sign timeout on user approval).
    /// Returns `(result, event)` — `result` carries sig/ciphertext/plaintext,
    /// `event` the signed event JSON for `sign_event`. Only invoked when
    /// [`is_foreground`](Self::is_foreground) is true.
    fn intent_op(
        &self,
        intent_type: &str,
        data: &str,
        counterparty: &str,
        current_user: &str,
    ) -> Result<(Option<String>, Option<String>), Nip55Error>;

    /// Whether the user can be prompted: Vector is in front, or behind a signer prompt it opened.
    /// False in the Activity-less background service, where an un-remembered op fails soft.
    fn is_foreground(&self) -> bool;
}

/// Outcome of a background ContentResolver op — three distinct meanings the
/// caller must keep apart. A null/empty cursor is NEVER a valid empty decrypt.
pub enum Nip55ResolverOutcome {
    /// Success. `result` = sig/ciphertext/plaintext; `event` = signed JSON.
    Value {
        result: Option<String>,
        event: Option<String>,
    },
    /// Not remembered (null/empty cursor) — escalate to the foreground Intent.
    RequiresApproval,
    /// Remembered reject (a `rejected` column) — surface NeedsAuth, do NOT
    /// relaunch the signer.
    Rejected,
    /// IPC / parse failure. Transient — does not flip observable state.
    Error(String),
    /// The paired signer app is gone or disabled.
    Missing,
}

static NIP55_BACKEND: OnceLock<Box<dyn Nip55Backend>> = OnceLock::new();

#[cfg(test)]
static TEST_BACKEND: Mutex<Option<&'static dyn Nip55Backend>> = Mutex::new(None);

/// Register the platform NIP-55 backend. Call once during app startup on
/// Android. No-op on desktop/CLI (nothing registers), so every op below returns
/// [`Nip55Error::Missing`] there — the runtime stub.
pub fn set_nip55_backend(backend: Box<dyn Nip55Backend>) {
    let _ = NIP55_BACKEND.set(backend);
}

/// The registered backend, if any. `None` on platforms without an external
/// signer.
#[inline]
pub fn nip55_backend() -> Option<&'static dyn Nip55Backend> {
    #[cfg(test)]
    if let Some(b) = *TEST_BACKEND.lock().unwrap_or_else(|e| e.into_inner()) {
        return Some(b);
    }
    NIP55_BACKEND.get().map(|b| b.as_ref())
}

// ----------------------------------------------------------------------------
// Concurrency bound (review W4) — scoped to the fast path only (review W1)
// ----------------------------------------------------------------------------
//
// A deep-sync backfill decrypts one gift wrap per inbound message — thousands
// of ops. An unbounded `spawn_blocking` per op would park a large slice of
// tokio's blocking pool, so the fast ContentResolver query is gated behind this
// semaphore. The permit is released BEFORE the (rare, up-to-2-minute) foreground
// Intent fallback runs, so a parked signer prompt can't head-of-line-block an
// interactive send waiting for a permit. See `Nip55Signer::run`.

const NIP55_MAX_CONCURRENT_OPS: usize = 4;

static NIP55_SEMAPHORE: LazyLock<Arc<tokio::sync::Semaphore>> =
    LazyLock::new(|| Arc::new(tokio::sync::Semaphore::new(NIP55_MAX_CONCURRENT_OPS)));

/// Serializes the foreground-Intent fallback to ONE at a time. Amber shows a
/// single approval dialog anyway, so without this a burst of un-remembered ops
/// (e.g. a foreground backfill whose kinds weren't pre-granted) would each park
/// up to the sign timeout AND stack `startActivityForResult` launches — a
/// thundering herd. Size 1 turns that into an orderly queue.
static NIP55_INTENT_SEMAPHORE: LazyLock<Arc<tokio::sync::Semaphore>> =
    LazyLock::new(|| Arc::new(tokio::sync::Semaphore::new(1)));

/// What a signer remembers a choice for: the operation, and the event kind when it signs.
type OpKey = (&'static str, Option<u16>);

/// Amber closes a prompt unseen past 5 of a kind in 30 seconds, which reads as a refusal.
const PROMPTS_PER_WINDOW: usize = 4;
const PROMPT_WINDOW: Duration = Duration::from_secs(32);

/// A retry this soon after a no is the app's own, not the person's.
pub(crate) const NO_STANDS_FOR: Duration = Duration::from_millis(if cfg!(test) { 150 } else { 2_000 });

/// When each kind of prompt last opened. The signer app counts per calling app, so this outlives
/// the account.
static PROMPTS: LazyLock<Mutex<HashMap<OpKey, VecDeque<web_time::Instant>>>> = LazyLock::new(Default::default);

/// How long until another prompt of this kind may open, taking the turn when it may now.
fn prompt_turn(key: OpKey) -> Option<Duration> {
    let mut all = locked(&PROMPTS);
    let opened = all.entry(key).or_default();
    let now = web_time::Instant::now();
    while opened.front().is_some_and(|at| now.duration_since(*at) >= PROMPT_WINDOW) {
        opened.pop_front();
    }
    if opened.len() >= PROMPTS_PER_WINDOW {
        return opened.front().map(|at| PROMPT_WINDOW - now.duration_since(*at));
    }
    opened.push_back(now);
    None
}

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default, Clone, Copy)]
struct Refusals {
    count: u64,
    last: Option<web_time::Instant>,
}

/// What the paired signer has let this account do so far.
#[derive(Default)]
struct Consent {
    /// Operations it has done without a prompt.
    silent: Mutex<HashSet<OpKey>>,
    /// Operations waiting on the person: refused, or needing a prompt nobody could see.
    blocked: Mutex<HashMap<OpKey, bool>>,
    /// Prompts refused per operation, so one no answers everything queued behind it.
    refusals: Mutex<HashMap<OpKey, Refusals>>,
}

// ============================================================================
// Permissions requested at pairing
// ============================================================================

/// Encryption/decryption permissions Vector requests at pairing. These are
/// granted blanket (no `kind`) because Amber only drops a `kind`-less
/// permission when its type is `sign_event`/`nip` — nip04/nip44 with a null
/// kind are kept.
pub const VECTOR_NIP55_ENCRYPT_TYPES: &[&str] = &[
    "nip44_encrypt",
    "nip44_decrypt",
    "nip04_encrypt",
    "nip04_decrypt",
];

/// Render the pairing `permissions` JSON: blanket encrypt/decrypt plus one
/// `{"type":"sign_event","kind":K}` per signed kind: Amber drops one that names no kind. Never includes
/// `get_private_key` — same policy as [`crate::signer::VECTOR_NIP46_PERMS`];
/// the whole point of an external signer is that the identity nsec never leaves
/// it.
pub fn nip55_perms_json() -> String {
    let mut arr: Vec<serde_json::Value> = VECTOR_NIP55_ENCRYPT_TYPES
        .iter()
        .map(|t| serde_json::json!({ "type": t }))
        .collect();
    for &kind in crate::signer::SIGNED_KINDS {
        arr.push(serde_json::json!({ "type": "sign_event", "kind": kind }));
    }
    serde_json::Value::Array(arr).to_string()
}

// ============================================================================
// Nip55State — observable pairing lifecycle (mirror BunkerConnectionState)
// ============================================================================

/// Observable state of the NIP-55 pairing. Backed by an atomic for hot-path
/// reads; transitions fan out to the frontend as `nip55_state` events.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Nip55State {
    /// No active NIP-55 session (local/bunker account, or between login and
    /// first op).
    Idle = 0,
    /// Signer reachable and pre-authorized; ops succeed silently.
    Ready = 1,
    /// A background op came back `rejected` — the user must reopen the signer
    /// and re-grant. Inbound decryption defers to a foreground prompt.
    NeedsAuth = 2,
    /// The signer app is gone (uninstalled). The account can't sign until it's
    /// reinstalled and re-paired.
    Missing = 3,
}

impl Nip55State {
    /// User-facing label, mirrored to the frontend in `nip55_state` events.
    pub fn as_label(self) -> &'static str {
        match self {
            Nip55State::Idle => "idle",
            Nip55State::Ready => "ready",
            Nip55State::NeedsAuth => "needs_auth",
            Nip55State::Missing => "missing",
        }
    }
}

static NIP55_STATE: AtomicU8 = AtomicU8::new(Nip55State::Idle as u8);

/// Read the live NIP-55 pairing state. Backed by an atomic; cheap to call.
#[inline]
pub fn nip55_state() -> Nip55State {
    match NIP55_STATE.load(Ordering::Acquire) {
        1 => Nip55State::Ready,
        2 => Nip55State::NeedsAuth,
        3 => Nip55State::Missing,
        _ => Nip55State::Idle,
    }
}

/// Install a new state and fan out a `nip55_state` event. No-op if unchanged,
/// so per-op confirmation of an already-known state doesn't spam the UI.
pub fn set_nip55_state(new_state: Nip55State) {
    let prev = NIP55_STATE.swap(new_state as u8, Ordering::AcqRel);
    if prev == new_state as u8 {
        return;
    }
    crate::traits::emit_event_json(
        "nip55_state",
        serde_json::json!({ "state": new_state.as_label() }),
    );
}

/// Reset NIP-55 observable state to Idle. Called by `reset_session()` on swap
/// so a stale state from the previous account doesn't leak onto the new one.
/// (The Android shell separately cancels any stranded Intent waiters.)
pub fn drain_nip55_state() {
    set_nip55_state(Nip55State::Idle);
}

// ============================================================================
// Nip55Signer — VectorSigner over the platform hook
// ============================================================================

/// `(result, event)`: the signature, ciphertext or plaintext, and the signed event.
type Answer = (Option<String>, Option<String>);

struct Op {
    method: &'static str,
    key: OpKey,
    data: String,
    counterparty: String,
    current_user: String,
}

/// A `VectorSigner` that routes every identity op to an external NIP-55 signer
/// over the platform hook. Cheap to clone (just a pubkey + a session
/// generation snapshot).
///
/// Captures a [`std::sync::Arc<crate::db::Session>`](std::sync::Arc<crate::db::Session>) at construction:
/// state flips after an account swap are suppressed so an in-flight op
/// resolving against the previous account can't leak `nip55_state` onto the new
/// one. Wrong-key is impossible regardless — every op is bound to
/// `user_pubkey` and passes it as `current_user`, so a stale op still signs as
/// the correct (old) identity; it just must not narrate onto the new session.
#[derive(Debug, Clone)]
pub struct Nip55Signer {
    user_pubkey: PublicKey,
    session: std::sync::Arc<crate::db::Session>,
}

impl Nip55Signer {
    /// Build a signer for the paired identity. Capture happens now so the guard
    /// is bound to the session that installed this signer.
    pub fn new(user_pubkey: PublicKey) -> Self {
        Self {
            user_pubkey,
            session: crate::db::current_session(),
        }
    }

    /// The paired identity pubkey.
    #[inline]
    pub fn user_pubkey(&self) -> PublicKey {
        self.user_pubkey
    }

    /// Flip observable state only while the captured session is still active.
    #[inline]
    fn flip(&self, state: Nip55State) {
        if self.session.is_live() {
            set_nip55_state(state);
        }
    }

    fn consent(&self) -> Arc<Consent> {
        self.session.scoped::<Consent, _>()
    }

    /// `key` was done: it no longer waits on anyone.
    fn allowed(&self, key: OpKey) {
        let consent = self.consent();
        let (unblocked, state) = {
            let mut blocked = locked(&consent.blocked);
            let unblocked = blocked.remove(&key).is_some();
            (unblocked, if !blocked.values().any(|unasked| *unasked) { Nip55State::Ready } else { Nip55State::NeedsAuth })
        };
        self.flip(state);
        if unblocked && key.0 == "nip44_decrypt" && self.session.is_live() {
            crate::signer::signer_back(false);
        }
    }

    /// `key` waits on the person. `unasked`: they never saw it, so the signer has to allow more;
    /// after a no they know.
    fn blocked(&self, key: OpKey, unasked: bool) {
        locked(&self.consent().blocked).insert(key, unasked);
        if unasked {
            self.flip(Nip55State::NeedsAuth);
        }
    }

    async fn resolve(&self, backend: &'static dyn Nip55Backend, op: &Arc<Op>) -> Result<Nip55ResolverOutcome, SignerError> {
        let permit = NIP55_SEMAPHORE.clone().acquire_owned().await.map_err(SignerError::unavailable)?;
        let op = op.clone();
        crate::rt::spawn_blocking(move || {
            let _permit = permit;
            backend.resolver_op(op.method, &op.data, &op.counterparty, &op.current_user)
        })
        .await
        .map_err(|e| Nip55Error::Ipc(format!("nip55 worker join error: {e}")).into())
    }

    /// The silent answer, when there is one: `None` needs a prompt.
    async fn ask_silently(&self, backend: &'static dyn Nip55Backend, op: &Arc<Op>) -> Result<Option<Answer>, SignerError> {
        match self.resolve(backend, op).await? {
            Nip55ResolverOutcome::Value { result, event } => {
                locked(&self.consent().silent).insert(op.key);
                self.allowed(op.key);
                Ok(Some((result, event)))
            }
            Nip55ResolverOutcome::RequiresApproval => Ok(None),
            Nip55ResolverOutcome::Rejected => {
                self.blocked(op.key, true);
                Err(Nip55Error::Declined.into())
            }
            Nip55ResolverOutcome::Missing => {
                self.flip(Nip55State::Missing);
                Err(Nip55Error::Missing.into())
            }
            Nip55ResolverOutcome::Error(e) => Err(Nip55Error::Ipc(e).into()),
        }
    }

    /// Ask silently first, then with a prompt. The silent path is bounded on its own, so a
    /// parked prompt never holds up signing that needs none. Returns `(result, event)`.
    async fn run(
        &self,
        method: &'static str,
        key: OpKey,
        data: String,
        counterparty: String,
    ) -> Result<Answer, SignerError> {
        let Some(backend) = nip55_backend() else {
            self.flip(Nip55State::Missing);
            return Err(Nip55Error::Missing.into());
        };
        let op = Arc::new(Op { method, key, data, counterparty, current_user: self.user_pubkey.to_hex() });
        let refused_before = self.refusals(key).count;
        if let Some(answer) = self.ask_silently(backend, &op).await? {
            return Ok(answer);
        }
        // A signer killed mid-query answers like one that was never allowed.
        if locked(&self.consent().silent).contains(&key) {
            crate::rt::time::sleep(Duration::from_millis(400)).await;
            if let Some(answer) = self.ask_silently(backend, &op).await? {
                return Ok(answer);
            }
        }
        if !crate::signer::may_prompt() {
            return Err(Nip55Error::NeedsForeground.into());
        }
        self.prompt(backend, op, refused_before).await
    }

    fn refusals(&self, key: OpKey) -> Refusals {
        locked(&self.consent().refusals).get(&key).copied().unwrap_or_default()
    }

    /// `refused_before`: refusals of this operation when it was asked for. One since then was an
    /// answer to this one too.
    async fn prompt(&self, backend: &'static dyn Nip55Backend, op: Arc<Op>, refused_before: u64) -> Result<Answer, SignerError> {
        let key = op.key;
        if !backend.is_foreground() {
            self.blocked(key, true);
            return Err(Nip55Error::NeedsForeground.into());
        }
        // One prompt at a time: the signer shows one, and Android one at a time for us.
        let (permit, waited) = match NIP55_INTENT_SEMAPHORE.clone().try_acquire_owned() {
            Ok(permit) => (permit, false),
            Err(_) => (NIP55_INTENT_SEMAPHORE.clone().acquire_owned().await.map_err(SignerError::unavailable)?, true),
        };
        let refused = self.refusals(key);
        if refused.count != refused_before || refused.last.is_some_and(|at| at.elapsed() < NO_STANDS_FOR) {
            return Err(Nip55Error::Declined.into());
        }
        if waited {
            // The prompt ahead of this one may have been remembered for both.
            if let Some(answer) = self.ask_silently(backend, &op).await? {
                return Ok(answer);
            }
        }
        while let Some(wait) = prompt_turn(key) {
            crate::rt::time::sleep(wait).await;
        }
        if !self.session.is_live() {
            return Err(SignerError::unavailable("account changed"));
        }
        if !backend.is_foreground() {
            self.blocked(key, true);
            return Err(Nip55Error::NeedsForeground.into());
        }
        let consent = self.consent();
        let answer = crate::rt::spawn_blocking(move || {
            // Held until the prompt is really gone, even once the caller stops waiting, and its
            // answer is on record for the next in line.
            let _permit = permit;
            let answer = backend.intent_op(op.key.0, &op.data, &op.counterparty, &op.current_user);
            if matches!(answer, Err(Nip55Error::Declined | Nip55Error::Dismissed)) {
                let mut refusals = locked(&consent.refusals);
                let refused = refusals.entry(key).or_default();
                refused.count += 1;
                refused.last = Some(web_time::Instant::now());
            }
            answer
        })
        .await
        .map_err(|e| Nip55Error::Ipc(format!("nip55 worker join error: {e}")))?;
        match &answer {
            Ok(_) => self.allowed(key),
            Err(Nip55Error::Declined | Nip55Error::Dismissed) => self.blocked(key, false),
            Err(Nip55Error::NeedsForeground) => self.blocked(key, true),
            Err(Nip55Error::Missing) => self.flip(Nip55State::Missing),
            Err(_) => {}
        }
        Ok(answer?)
    }

    /// An encrypt or decrypt with `other`.
    async fn cipher(&self, method: &'static str, intent_type: &'static str, other: &PublicKey, content: &str) -> Result<String, SignerError> {
        let (result, _) = self.run(method, (intent_type, None), content.to_string(), other.to_hex()).await?;
        match result {
            // Amber's answer when it can't, in place of an error.
            Some(r) if r == "Could not decrypt the message" => Err(Nip55Error::BadReply(r).into()),
            Some(r) => Ok(r),
            None => Err(Nip55Error::BadReply("no result".to_string()).into()),
        }
    }

    /// Test-only view onto the captured guard so a test can assert the wrapper
    /// is bound to the session generation at construction.
    #[cfg(test)]
    pub(crate) fn session_id_for_test(&self) -> u64 {
        self.session.id()
    }
}

impl AsyncGetPublicKey for Nip55Signer {
    type Error = SignerError;

    fn get_public_key_async(&self) -> BoxedFuture<'_, Result<PublicKey, Self::Error>> {
        // Cached (review W6): NIP-55 `get_public_key` is a pairing-time Intent,
        // never a per-call hop. `my_pk` is resolved constantly on the hot path;
        // an IPC round-trip here would be catastrophic.
        Box::pin(async move { Ok(self.user_pubkey) })
    }

}

impl AsyncSignEvent for Nip55Signer {
    type Error = SignerError;

    fn sign_event_async(&self, unsigned: UnsignedEvent) -> BoxedFuture<'_, Result<Event, Self::Error>> {
        Box::pin(async move {
            let key = ("sign_event", Some(unsigned.kind.as_u16()));
            let (signature, signed) = self.run("SIGN_EVENT", key, unsigned.as_json(), String::new()).await?;
            let bad = |e: &dyn std::fmt::Display| SignerError::from(Nip55Error::BadReply(e.to_string()));
            let signed = match (signed, signature) {
                (Some(json), _) => crate::event_json::event(&json).map_err(|e| bad(&e))?,
                // Some signers answer with the signature alone.
                (None, Some(sig)) => {
                    let sig = Signature::from_hex(&sig).map_err(|e| bad(&e))?;
                    unsigned.clone().add_signature(sig).map_err(|e| bad(&e))?
                }
                (None, None) => return Err(bad(&"no signed event")),
            };
            crate::signer::accept_signed(&unsigned, self.user_pubkey, signed)
        })
    }
}

impl AsyncNip04 for Nip55Signer {
    type Error = SignerError;

    fn nip04_encrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(self.cipher("NIP04_ENCRYPT", "nip04_encrypt", public_key, content))
    }

    fn nip04_decrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(self.cipher("NIP04_DECRYPT", "nip04_decrypt", public_key, content))
    }

}

impl AsyncNip44 for Nip55Signer {
    type Error = SignerError;

    fn nip44_encrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(self.cipher("NIP44_ENCRYPT", "nip44_encrypt", public_key, content))
    }

    fn nip44_decrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(self.cipher("NIP44_DECRYPT", "nip44_decrypt", public_key, content))
    }
}

// ============================================================================
// Pairing + availability helpers (login-flow entry points)
// ============================================================================

/// Whether an external signer is installed. Returns `Ok(false)` on platforms
/// without a registered backend (desktop) rather than erroring — the login
/// screen treats "not installed" and "not supported" the same (hide the
/// button).
pub fn nip55_is_installed() -> Result<bool, String> {
    match nip55_backend() {
        Some(b) => b.is_installed().map_err(|e| e.to_string()),
        None => Ok(false),
    }
}

/// Run the pairing handshake: fire the `get_public_key` Intent with Vector's
/// remembered permission set and return the discovered identity pubkey plus the
/// signer's package name. Blocking (Activity round-trip) — wrapped in
/// `spawn_blocking`.
pub async fn nip55_pair() -> Result<(PublicKey, String), String> {
    let perms = nip55_perms_json();
    let backend = nip55_backend().ok_or("no external signer available on this platform")?;
    let (pk_str, package) =
        crate::rt::spawn_blocking(move || backend.get_public_key_pairing(&perms))
            .await
            .map_err(|e| format!("pairing worker join error: {e}"))?
            .map_err(|e| e.to_string())?;
    // Amber returns the identity as npub (bech32); `parse` also accepts hex.
    let pk = PublicKey::parse(&pk_str)
        .map_err(|e| format!("external signer returned an invalid pubkey: {e}"))?;
    Ok((pk, package))
}

/// A signer app for the tests: holds `keys`, remembers choices, and answers prompts from a list.
#[cfg(test)]
pub(crate) mod fake {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize};

    #[derive(Clone, Copy, PartialEq, Debug)]
    pub(crate) enum Tap {
        Allow,
        AllowAlways,
        Decline,
        Dismiss,
    }

    pub(crate) struct Fake {
        pub keys: Keys,
        pub foreground: AtomicBool,
        pub always: Mutex<HashSet<OpKey>>,
        /// How the next prompts are answered, the last answer standing for the rest.
        pub taps: Mutex<VecDeque<Tap>>,
        pub prompts: Mutex<Vec<OpKey>>,
        pub asked: AtomicUsize,
        /// Silent queries that come back empty although the operation is allowed.
        pub drops: AtomicUsize,
        pub uninstalled: AtomicBool,
    }

    impl Fake {
        /// Sign in with a fresh fake as this process's signer app.
        pub(crate) fn sign_in(taps: &[Tap]) -> &'static Self {
            let fake: &'static Self = Box::leak(Box::new(Self {
                keys: Keys::generate(),
                foreground: AtomicBool::new(true),
                always: Mutex::default(),
                taps: Mutex::new(taps.iter().copied().collect()),
                prompts: Mutex::default(),
                asked: AtomicUsize::new(0),
                drops: AtomicUsize::new(0),
                uninstalled: AtomicBool::new(false),
            }));
            *locked(&TEST_BACKEND) = Some(fake);
            locked(&PROMPTS).clear();
            crate::signer::set_signer_kind(crate::signer::SignerKind::Nip55);
            crate::state::set_my_public_key(fake.keys.public_key());
            fake
        }

        pub(crate) fn allow_all(&self) {
            let mut always = locked(&self.always);
            always.extend(VECTOR_NIP55_ENCRYPT_TYPES.iter().map(|t| (*t, None)));
            always.extend(crate::signer::SIGNED_KINDS.iter().map(|k| ("sign_event", Some(*k))));
        }

        pub(crate) fn prompted(&self) -> usize {
            locked(&self.prompts).len()
        }

        fn key(op: &str, data: &str) -> OpKey {
            let op = ["sign_event", "nip44_encrypt", "nip44_decrypt", "nip04_encrypt", "nip04_decrypt"].into_iter().find(|t| *t == op).unwrap();
            let kind = (op == "sign_event").then(|| UnsignedEvent::from_json(data).unwrap().kind.as_u16());
            (op, kind)
        }

        fn act(&self, op: &str, data: &str, other: &str) -> (Option<String>, Option<String>) {
            let secret = self.keys.secret_key();
            match op {
                "sign_event" => {
                    let event = UnsignedEvent::from_json(data).unwrap().finalize(&self.keys).unwrap();
                    (Some(event.sig.to_string()), Some(event.as_json()))
                }
                "nip44_encrypt" => (Some(nip44::encrypt(secret, &PublicKey::from_hex(other).unwrap(), data, nip44::Version::V2).unwrap()), None),
                "nip44_decrypt" => {
                    let plain = nip44::decrypt(secret, &PublicKey::from_hex(other).unwrap(), data);
                    (Some(plain.unwrap_or_else(|_| "Could not decrypt the message".into())), None)
                }
                _ => unreachable!(),
            }
        }
    }

    impl Nip55Backend for Fake {
        fn is_installed(&self) -> Result<bool, Nip55Error> {
            Ok(true)
        }

        fn get_public_key_pairing(&self, _perms_json: &str) -> Result<(String, String), Nip55Error> {
            Ok((self.keys.public_key().to_hex(), "fake".into()))
        }

        fn resolver_op(&self, method: &str, data: &str, counterparty: &str, _current_user: &str) -> Nip55ResolverOutcome {
            self.asked.fetch_add(1, Ordering::SeqCst);
            if self.uninstalled.load(Ordering::SeqCst) {
                return Nip55ResolverOutcome::Missing;
            }
            let op = method.to_ascii_lowercase();
            let dropped = self.drops.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1)).is_ok();
            if dropped || !locked(&self.always).contains(&Self::key(&op, data)) {
                return Nip55ResolverOutcome::RequiresApproval;
            }
            let (result, event) = self.act(&op, data, counterparty);
            Nip55ResolverOutcome::Value { result, event }
        }

        fn intent_op(&self, op: &str, data: &str, counterparty: &str, _current_user: &str) -> Result<Answer, Nip55Error> {
            assert!(self.is_foreground(), "a prompt nobody could see");
            let key = Self::key(op, data);
            locked(&self.prompts).push(key);
            std::thread::sleep(Duration::from_millis(30));
            let tap = {
                let mut taps = locked(&self.taps);
                if taps.len() > 1 { taps.pop_front() } else { taps.front().copied() }
            };
            match tap.expect("no prompt was expected") {
                Tap::Decline => return Err(Nip55Error::Declined),
                Tap::Dismiss => return Err(Nip55Error::Dismissed),
                Tap::Allow => {}
                Tap::AllowAlways => drop(locked(&self.always).insert(key)),
            }
            Ok(self.act(op, data, counterparty))
        }

        fn is_foreground(&self) -> bool {
            self.foreground.load(Ordering::SeqCst)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::{Fake, Tap};

    fn seal(fake: &Fake, text: &str) -> UnsignedEvent {
        EventBuilder::new(Kind::Seal, text).finalize_unsigned(fake.keys.public_key())
    }

    async fn sign_many(fake: &'static Fake, n: usize) -> Vec<Result<Event, SignerError>> {
        let signer = Nip55Signer::new(fake.keys.public_key());
        futures_util::future::join_all((0..n).map(|i| signer.sign_event_async(seal(fake, &i.to_string())))).await
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn what_was_allowed_at_pairing_never_prompts() {
        let fake = Fake::sign_in(&[]);
        fake.allow_all();
        for (i, signed) in sign_many(fake, 30).await.into_iter().enumerate() {
            assert_eq!(signed.unwrap().content, i.to_string());
        }
        assert_eq!(fake.prompted(), 0);
        assert_eq!(nip55_state(), Nip55State::Ready);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn one_remembered_yes_answers_everything_queued_behind_it() {
        let fake = Fake::sign_in(&[Tap::AllowAlways]);
        assert!(sign_many(fake, 20).await.iter().all(Result::is_ok));
        assert_eq!(fake.prompted(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn one_no_answers_everything_queued_behind_it() {
        for no in [Tap::Decline, Tap::Dismiss] {
            let fake = Fake::sign_in(&[no]);
            let got = sign_many(fake, 20).await;
            assert!(got.iter().all(|r| r.as_ref().is_err_and(|e| e.undecided())));
            assert_eq!(fake.prompted(), 1);
            assert_ne!(nip55_state(), Nip55State::NeedsAuth, "they know, and aren't told to allow more");
            // Retried by the app at once, it stays refused; asked for again later, it may prompt.
            assert!(sign_many(fake, 1).await[0].is_err());
            assert_eq!(fake.prompted(), 1);
            tokio::time::sleep(NO_STANDS_FOR).await;
            *locked(&fake.taps) = [Tap::Allow].into();
            assert!(sign_many(fake, 1).await[0].is_ok());
            assert_eq!(nip55_state(), Nip55State::Ready);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn what_nobody_asked_for_never_prompts() {
        let fake = Fake::sign_in(&[Tap::Allow]);
        let got = crate::signer::unprompted(sign_many(fake, 5)).await;
        assert!(got.iter().all(|r| r.as_ref().is_err_and(|e| e.undecided())));
        assert_eq!(fake.prompted(), 0);
        assert_ne!(nip55_state(), Nip55State::NeedsAuth);
        fake.allow_all();
        assert!(crate::signer::unprompted(sign_many(fake, 5)).await.iter().all(Result::is_ok));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn nothing_prompts_from_the_background() {
        let fake = Fake::sign_in(&[Tap::AllowAlways]);
        fake.foreground.store(false, Ordering::SeqCst);
        assert_eq!(sign_many(fake, 3).await[0].as_ref().unwrap_err().fault(), SignerFault::Unavailable);
        assert_eq!((fake.prompted(), nip55_state()), (0, Nip55State::NeedsAuth));
        fake.foreground.store(true, Ordering::SeqCst);
        assert!(sign_many(fake, 1).await[0].is_ok());
        assert_eq!(nip55_state(), Nip55State::Ready);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_signer_killed_mid_query_is_asked_again_before_it_prompts() {
        let fake = Fake::sign_in(&[]);
        fake.allow_all();
        assert!(sign_many(fake, 1).await[0].is_ok());
        fake.drops.store(1, Ordering::SeqCst);
        assert!(sign_many(fake, 1).await[0].is_ok());
        assert_eq!(fake.prompted(), 0);
    }

    #[test]
    fn prompts_of_a_kind_are_paced_under_the_signers_limit() {
        let _fake = Fake::sign_in(&[]);
        let (a, b) = (("sign_event", Some(13)), ("sign_event", Some(5)));
        for _ in 0..PROMPTS_PER_WINDOW {
            assert_eq!(prompt_turn(a), None);
        }
        assert!(prompt_turn(a).is_some_and(|wait| wait <= PROMPT_WINDOW));
        assert_eq!(prompt_turn(b), None, "each kind has its own count");
    }

    use crate::event_ext::FinalizeUnsignedWithId;
    use super::*;

    #[test]
    fn perms_exclude_private_key_and_enumerate_sign_kinds() {
        let json = nip55_perms_json();
        // The identity nsec must never leave the signer.
        assert!(!json.contains("private_key"), "perms leaked private-key access: {json}");
        // Blanket encrypt/decrypt (kind-less, which Amber keeps).
        for t in VECTOR_NIP55_ENCRYPT_TYPES {
            assert!(json.contains(t), "perms JSON missing '{t}': {json}");
        }
        // The DM-seal hot-path kind must be pre-granted.
        assert!(json.contains("\"kind\":13"), "seal kind 13 must be pre-granted: {json}");

        // EVERY sign_event permission must carry an explicit kind — Amber drops
        // a bare (kind-less) sign_event at pairing, so a blanket grant would
        // silently pre-authorize nothing.
        let v: serde_json::Value = serde_json::from_str(&json).expect("perms json parses");
        let mut saw_sign = false;
        for entry in v.as_array().expect("perms is an array") {
            if entry.get("type").and_then(|t| t.as_str()) == Some("sign_event") {
                saw_sign = true;
                assert!(
                    entry.get("kind").and_then(|k| k.as_u64()).is_some(),
                    "bare sign_event perm would be dropped by Amber: {entry}"
                );
            }
        }
        assert!(saw_sign, "perms must request sign_event for at least one kind: {json}");
    }

    #[test]
    fn state_label_covers_all_variants() {
        // A new Nip55State without a label would ship an unlabelled event to
        // the frontend listener. Force the match here.
        assert_eq!(Nip55State::Idle.as_label(), "idle");
        assert_eq!(Nip55State::Ready.as_label(), "ready");
        assert_eq!(Nip55State::NeedsAuth.as_label(), "needs_auth");
        assert_eq!(Nip55State::Missing.as_label(), "missing");
    }

    #[tokio::test]
    async fn get_public_key_is_cached_and_needs_no_backend() {
        // No backend is registered in pure vector-core tests, yet get_public_key
        // must still resolve — it returns the cached identity, never an IPC hop.
        let keys = Keys::generate();
        let signer = Nip55Signer::new(keys.public_key());
        let pk = signer.get_public_key_async().await.expect("cached pubkey resolves");
        assert_eq!(pk, keys.public_key());
    }

    // NIP55_STATE is process-wide. Cargo runs #[test]
    // functions in parallel, so every mutation of NIP55_STATE is bundled into
    // THIS single test to keep the sequence deterministic — mirrors
    // `atomic_state_round_trips_and_drains` / `watched_signer_session_gate...`
    // in signer.rs.
    #[tokio::test]
    #[allow(clippy::await_holding_lock)]
    async fn global_state_session_gate_and_missing_backend() {
        // It swaps the live session, which every transport test reads.
        let _db = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());

        // Defensive reset (a prior panic could have left state dirty).
        set_nip55_state(Nip55State::Idle);

        // State roundtrip.
        set_nip55_state(Nip55State::Ready);
        assert_eq!(nip55_state(), Nip55State::Ready);
        set_nip55_state(Nip55State::NeedsAuth);
        assert_eq!(nip55_state(), Nip55State::NeedsAuth);
        set_nip55_state(Nip55State::Missing);
        assert_eq!(nip55_state(), Nip55State::Missing);
        drain_nip55_state();
        assert_eq!(nip55_state(), Nip55State::Idle);

        // Session gate: a signer flips state only while its captured generation
        // is live.
        let keys = Keys::generate();
        let gen_before = crate::db::current_session_id();
        let signer = Nip55Signer::new(keys.public_key());
        assert_eq!(
            signer.session_id_for_test(),
            gen_before,
            "signer must capture the live session generation at construction"
        );
        // Valid session flips (tolerate a concurrent bump from a sibling test).
        if signer.session_id_for_test() == crate::db::current_session_id() {
            signer.flip(Nip55State::Ready);
            assert_eq!(nip55_state(), Nip55State::Ready, "valid-session flip must apply");
        }
        // After a swap the guard is stale; flips are no-ops so a leftover op
        // can't leak state onto the new account.
        set_nip55_state(Nip55State::Ready);
        crate::db::close_database();
        signer.flip(Nip55State::Missing);
        assert_eq!(nip55_state(), Nip55State::Ready, "stale-session flip must be a no-op");

        // Missing backend: a FRESH signer (guard valid post-bump) signing with
        // no registered backend fails `Missing` and flips the state.
        set_nip55_state(Nip55State::Idle);
        let fresh = Nip55Signer::new(keys.public_key());
        let unsigned = EventBuilder::new(Kind::TextNote, "hi")
            .finalize_unsigned_with_id(keys.public_key());
        let err = fresh.sign_event_async(unsigned).await;
        assert!(err.is_err(), "no backend registered => sign must fail");
        assert_eq!(
            nip55_state(),
            Nip55State::Missing,
            "missing-backend op must surface Missing state"
        );

        // nip55_is_installed with no backend registered is a clean false.
        assert_eq!(nip55_is_installed().unwrap(), false);

        // Cleanup for sibling tests / reruns.
        drain_nip55_state();
    }
}

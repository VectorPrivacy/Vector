//! Polymorphic signer — local key vault, NIP-46 remote bunker, or an
//! external signer (NIP-55 app, NIP-07 browser extension).
//!
//! Vector supports two signer modes per account:
//!
//! - **Local** — the user's nsec lives in `MY_SECRET_KEY` (GuardedKey vault)
//!   on this device. Signing is local; the key materialises in plaintext only
//!   for microseconds per operation.
//! - **Bunker** — the user's nsec lives on a remote NIP-46 signer (Amber,
//!   nsec.app, ...). Vector holds only a *client keypair* (in `MY_SECRET_KEY`)
//!   used to RPC the bunker. Every signing request takes a round-trip; the
//!   user's identity key never touches this device.
//!
//! The discriminator is persisted in the per-account settings DB
//! (`signer_type` key) and materialised into the `SIGNER_KIND` atomic at
//! login. Hot paths read the atomic; cold paths read the DB directly.
//!
//! Storage layout for bunker accounts (see `db::settings`):
//! - `signer_type = "bunker"`
//! - `bunker_url`  = the `bunker://<remote_pubkey>?relay=...&secret=...`
//!   string, encrypted-at-rest if the account uses pin/pass encryption (same
//!   path as `pkey`).
//! - `bunker_remote_pubkey` = the signer's pubkey, plaintext (routing only).
//! - `pkey` = the NIP-46 client keypair (encrypted-at-rest under the same
//!   path as local accounts). Reusing the existing vault avoids a second
//!   GuardedKey slot; see the "Client-keypair storage note" section below.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{LazyLock, RwLock};
use std::time::Duration;

use nostr_sdk::prelude::*;

use crate::nip46::RemoteSigner;

// ============================================================================
// SignerError + VectorSigner — the capability-trait bundle
// ============================================================================

/// Boxed future returned by every async signer capability.
///
/// nostr 0.45.0 inlined this shape into its trait signatures and stopped
/// exporting an alias, so Vector owns the name.
pub type BoxedFuture<'a, T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// Error from any signing backend.
///
/// nostr 0.45 deleted `NostrSigner` and split it into per-capability traits,
/// each carrying its own associated `Error`. Vector normalises all four onto
/// this one type so the polymorphic seam stays a single trait bound and callers
/// keep one error to handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignerError {
    fault: SignerFault,
    message: String,
}

/// Why a signer didn't do what was asked, which decides whether asking again can help.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignerFault {
    /// No answer: out of reach, timed out, no window to ask in, or the account changed.
    Unavailable,
    /// The person or the signer's own policy said no.
    Refused,
    /// The signer answered, and couldn't do it.
    Failed,
    /// What was asked about is bad by this device's own check, whoever is asked.
    Invalid,
}

impl SignerError {
    /// Wrap a backend error (bunker RPC, NIP-55 IPC, local crypto).
    #[inline]
    pub fn backend<E>(e: E) -> Self
    where
        E: core::fmt::Display,
    {
        Self::of(SignerFault::Failed, e)
    }

    /// An error of a known kind.
    pub fn of(fault: SignerFault, e: impl core::fmt::Display) -> Self {
        Self { fault, message: e.to_string() }
    }

    pub fn unavailable(e: impl core::fmt::Display) -> Self {
        Self::of(SignerFault::Unavailable, e)
    }

    pub fn fault(&self) -> SignerFault {
        self.fault
    }

    /// Whether the signer never judged the request, so the same one may succeed later.
    pub fn undecided(&self) -> bool {
        matches!(self.fault, SignerFault::Unavailable | SignerFault::Refused)
    }

    /// Whether to send the same request again without the person asking for it. Not after a no:
    /// a signer that asks each time would show them the prompt they just closed.
    pub fn worth_repeating(&self) -> bool {
        self.fault == SignerFault::Unavailable && crate::nip55::nip55_state() != crate::nip55::Nip55State::Missing
    }
}

impl core::fmt::Display for SignerError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for SignerError {}

impl From<&str> for SignerError {
    #[inline]
    fn from(s: &str) -> Self {
        Self::backend(s)
    }
}

impl From<String> for SignerError {
    #[inline]
    fn from(s: String) -> Self {
        Self { fault: SignerFault::Failed, message: s }
    }
}

impl From<SignerError> for String {
    #[inline]
    fn from(e: SignerError) -> Self {
        e.message
    }
}

/// Every capability Vector's polymorphic signing paths need, in one bound.
///
/// Pinning `Error = SignerError` is what makes the bundle usable as a single
/// bound; it's viable because the concrete-`Keys` paths have their own
/// non-generic overloads (`build_list_event` vs `build_list_event_signed`), so
/// bare `Keys` is never passed here.
pub trait VectorSigner:
    AsyncGetPublicKey<Error = SignerError>
    + AsyncSignEvent<Error = SignerError>
    + AsyncNip04<Error = SignerError>
    + AsyncNip44<Error = SignerError>
{
}

impl<T> VectorSigner for T
where
    T: ?Sized
        + AsyncGetPublicKey<Error = SignerError>
        + AsyncSignEvent<Error = SignerError>
        + AsyncNip04<Error = SignerError>
        + AsyncNip44<Error = SignerError>,
{
}

// ============================================================================
// ActiveSigner — the session's signer, resolved on demand
// ============================================================================

/// The signer for the active session.
///
/// nostr 0.45 removed `ClientBuilder::signer` / `Client::signer`: events are
/// built and signed outside the client now, so Vector owns this dispatch.
///
/// A concrete enum rather than `Arc<dyn ...>` on purpose. 0.45 ships no blanket
/// capability impls for `Arc<T>`, and the orphan rule forbids adding them, so a
/// trait object would force every call site to deref. This also keeps dispatch
/// static.
///
/// Deliberately NOT cached in a static: [`active_signer`] rebuilds it per call
/// from state that is already swap-managed (`SIGNER_KIND`, `BUNKER_SIGNER`,
/// `MY_PUBLIC_KEY`). A cached signer would be one more per-account global to
/// invalidate on `reset_session`, and a stale one signs the new account's events
/// under the old identity.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)] // boxing a public variant's payload is an API break
pub enum ActiveSigner {
    /// Local key from the GuardedKey vault.
    Local(crate::crypto::GuardedSigner),
    /// Remote NIP-46 bunker, with reachability reporting.
    Bunker(WatchedBunkerSigner),
    /// On-device NIP-55 signer app reached over Android IPC.
    Nip55(crate::nip55::Nip55Signer),
    /// NIP-07 browser extension in the page hosting a web build.
    Nip07(crate::nip07::Nip07Signer),
    /// Raw keys a caller holds itself (tests). The vault's own key always resolves to
    /// `Local`, which reads it per operation.
    Keys(Keys),
}

tokio::task_local! {
    static UNPROMPTED: ();
}

/// Do `work`, which nobody asked for and can be done without: a signer app that would have to
/// prompt for any of it is left alone. A task spawned inside is not covered.
pub async fn unprompted<F: std::future::Future>(work: F) -> F::Output {
    UNPROMPTED.scope((), work).await
}

pub(crate) fn may_prompt() -> bool {
    UNPROMPTED.try_with(|_| ()).is_err()
}

macro_rules! dispatch {
    ($self:ident, $method:ident $(, $arg:expr)*) => {
        match $self {
            ActiveSigner::Local(s) => s.$method($($arg),*).await,
            ActiveSigner::Bunker(s) => s.$method($($arg),*).await,
            ActiveSigner::Nip55(s) => s.$method($($arg),*).await,
            ActiveSigner::Nip07(s) => s.$method($($arg),*).await,
            ActiveSigner::Keys(s) => s.$method($($arg),*).await.map_err(SignerError::backend),
        }
    };
}

impl AsyncGetPublicKey for ActiveSigner {
    type Error = SignerError;

    fn get_public_key_async(&self) -> BoxedFuture<'_, Result<PublicKey, Self::Error>> {
        Box::pin(async move { dispatch!(self, get_public_key_async) })
    }
}

impl AsyncSignEvent for ActiveSigner {
    type Error = SignerError;

    fn sign_event_async(&self, unsigned: UnsignedEvent) -> BoxedFuture<'_, Result<Event, Self::Error>> {
        #[cfg(test)]
        assert!(SIGNED_KINDS.contains(&unsigned.kind.as_u16()), "kind {} is missing from SIGNED_KINDS", unsigned.kind);
        // Before any backend sees it: a remote signer signs exactly what it is sent.
        let unsigned = crate::clock::restamp(unsigned);
        Box::pin(async move { dispatch!(self, sign_event_async, unsigned) })
    }
}

impl AsyncNip04 for ActiveSigner {
    type Error = SignerError;

    fn nip04_encrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move { dispatch!(self, nip04_encrypt_async, public_key, content) })
    }

    fn nip04_decrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        encrypted_content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move { dispatch!(self, nip04_decrypt_async, public_key, encrypted_content) })
    }
}

impl AsyncNip44 for ActiveSigner {
    type Error = SignerError;

    fn nip44_encrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move { dispatch!(self, nip44_encrypt_async, public_key, content) })
    }

    fn nip44_decrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        payload: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move { dispatch!(self, nip44_decrypt_async, public_key, payload) })
    }
}

/// Take an event a signer elsewhere handed back only if it is exactly the one asked for, by our
/// identity. Fails closed: another account's signature, or an edited event, would fork the wire
/// under an id nothing downstream expects.
pub(crate) fn accept_signed(unsigned: &UnsignedEvent, me: PublicKey, signed: Event) -> Result<Event, SignerError> {
    if signed.pubkey != me {
        return Err(SignerError::from(format!("signer signed as {} (expected {})", signed.pubkey.to_hex(), me.to_hex())));
    }
    if signed.kind != unsigned.kind
        || signed.created_at != unsigned.created_at
        || signed.content != unsigned.content
        || signed.tags != unsigned.tags
    {
        return Err(SignerError::from("signer altered the event it signed"));
    }
    signed.verify().map_err(SignerError::backend)?;
    Ok(signed)
}

/// Test-only signer override consulted by [`active_signer`].
#[cfg(test)]
static TEST_SIGNER: LazyLock<RwLock<Option<ActiveSigner>>> =
    LazyLock::new(|| RwLock::new(None));

/// Install (or clear) the test signer override.
#[cfg(test)]
pub(crate) fn set_test_signer(signer: Option<ActiveSigner>) {
    if let Ok(mut g) = TEST_SIGNER.write() {
        *g = signer;
    }
}

/// Whether the vault's own key signs for this session.
fn signs_locally() -> bool {
    #[cfg(test)]
    if TEST_SIGNER.read().is_ok_and(|g| g.is_some()) {
        return false;
    }
    signer_kind() == SignerKind::Local
}

/// A local key's failure is final unless the vault was empty: the bytes are bad.
fn judged_locally(e: SignerError) -> SignerError {
    if e.fault() == SignerFault::Unavailable { e } else { SignerError::of(SignerFault::Invalid, e) }
}

/// Unwrap a NIP-59 gift wrap with the active session's signer. A local key opens it
/// under one vault read; remote signers go through their round-trips.
pub async fn unwrap_gift_wrap(gift_wrap: &Event) -> Result<UnwrappedGift, SignerError> {
    if signs_locally() {
        return crate::crypto::GuardedSigner::unwrap_gift_wrap(gift_wrap).map_err(judged_locally);
    }
    if let Some(rumor) = own_copies().lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(id, _)| *id == gift_wrap.id).map(|(_, r)| r.clone()) {
        return Ok(UnwrappedGift { sender: rumor.pubkey, rumor });
    }
    let signer = active_signer().map_err(SignerError::unavailable)?;
    unwrap_remotely(&signer, gift_wrap).await
}

const OWN_COPIES: usize = 32;

/// The latest wraps this device addressed to its own account, with what is inside: relays send
/// each straight back, and asking the signer to open it would be two prompts for nothing.
struct OwnCopies;

fn own_copies() -> std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<(EventId, UnsignedEvent)>>> {
    crate::db::current_session().scoped::<OwnCopies, _>()
}

/// Remember a wrap built for this account's own inbox. A local key opens its own for free.
pub(crate) fn remember_own_copy(wrap: EventId, recipient: &PublicKey, rumor: impl FnOnce() -> UnsignedEvent) {
    if signs_locally() || crate::state::my_public_key() != Some(*recipient) {
        return;
    }
    let rumor = rumor();
    if rumor.pubkey != *recipient {
        return;
    }
    let copies = own_copies();
    let mut copies = copies.lock().unwrap_or_else(|e| e.into_inner());
    if copies.len() == OWN_COPIES {
        copies.pop_front();
    }
    copies.push_back((wrap, rumor));
}

/// Whether `payload` has the shape of NIP-44 v2, so a signer is only asked about what it
/// could open.
fn looks_like_nip44(payload: &str) -> bool {
    (132..=crate::crypto::nip44::MAX_ENCODED_PAYLOAD_SIZE).contains(&(payload.len() as u64)) && payload.starts_with('A') && payload.is_ascii()
}

/// NIP-59 unwrap by round-trips, telling a signer that didn't answer apart from a wrap that
/// is no good.
async fn unwrap_remotely(signer: &ActiveSigner, gift_wrap: &Event) -> Result<UnwrappedGift, SignerError> {
    let invalid = |e: &dyn core::fmt::Display| SignerError::of(SignerFault::Invalid, e);
    if gift_wrap.kind != Kind::GiftWrap {
        return Err(invalid(&"not a gift wrap"));
    }
    if !looks_like_nip44(&gift_wrap.content) {
        return Err(invalid(&"not a nip44 payload"));
    }
    let seal = signer.nip44_decrypt_async(&gift_wrap.pubkey, &gift_wrap.content).await?;
    // Some signers answer a failed decrypt with a sentence instead of an error.
    let seal = crate::event_json::event(&seal).map_err(SignerError::backend)?;
    seal.verify().map_err(|e| invalid(&e))?;
    if !looks_like_nip44(&seal.content) {
        return Err(invalid(&"not a nip44 payload"));
    }
    let rumor = signer.nip44_decrypt_async(&seal.pubkey, &seal.content).await?;
    let rumor = crate::event_json::unsigned(&rumor).map_err(SignerError::backend)?;
    if rumor.pubkey != seal.pubkey {
        return Err(invalid(&"sender mismatch"));
    }
    Ok(UnwrappedGift { sender: seal.pubkey, rumor })
}

/// Seal a rumor for `receiver` with the active session's signer. A local key seals under
/// one vault read; remote signers go through their round-trips.
pub async fn seal_rumor(mut rumor: UnsignedEvent, receiver: &PublicKey) -> Result<Event, SignerError> {
    let identity = crate::state::my_public_key();
    if let Some(identity) = identity.filter(|_| signs_locally()) {
        return crate::crypto::GuardedSigner::seal(&identity, rumor, receiver);
    }
    let signer = active_signer().map_err(SignerError::unavailable)?;
    // By hand: the library's builder keeps only the words of a signer's error.
    rumor.ensure_id();
    let sealed = signer.nip44_encrypt_async(receiver, &rumor.as_json()).await?;
    let seal = EventBuilder::new(Kind::Seal, sealed)
        .custom_created_at(crate::sending::tweaked_timestamp())
        .finalize_unsigned(identity.unwrap_or(rumor.pubkey));
    signer.sign_event_async(seal).await
}

/// Seal and gift-wrap a rumor for `receiver` with the active session's signer. A local
/// key does both under one vault read.
pub async fn gift_wrap(
    receiver: &PublicKey,
    rumor: UnsignedEvent,
    extra_tags: impl IntoIterator<Item = Tag>,
) -> Result<Event, String> {
    crate::event_size::check_rumor(&rumor)?;
    let extra_tags: Vec<Tag> = extra_tags.into_iter().collect();
    let local = if signs_locally() { crate::state::my_public_key() } else { None };
    let wrap = match local {
        Some(identity) => crate::crypto::GuardedSigner::gift_wrap(&identity, receiver, rumor, extra_tags).map_err(|e| e.to_string())?,
        None => GiftWrapBuilder::new(*receiver, rumor)
            .extra_tags(extra_tags)
            .finalize_async(&active_signer()?)
            .await
            .map_err(|e| e.to_string())?,
    };
    crate::event_size::check(&wrap)?;
    Ok(wrap)
}

/// Wraps asked about at once of a signer that isn't on this device's own key.
const UNWRAPS_IN_FLIGHT: usize = 8;

/// [`unwrap_gift_wrap`] for many wraps, one result per wrap in order. A local key opens
/// the whole batch under one vault read. Another signer is asked about several at once, and
/// once it goes quiet or says no, about no more of them.
pub async fn unwrap_gift_wraps(gift_wraps: &[&Event]) -> Vec<Result<UnwrappedGift, SignerError>> {
    use futures_util::StreamExt;
    if signs_locally() {
        return crate::crypto::GuardedSigner::unwrap_batch(gift_wraps)
            .into_iter()
            .map(|r| r.map_err(judged_locally))
            .collect();
    }
    let stopped: std::sync::Mutex<Option<SignerError>> = std::sync::Mutex::new(None);
    let mut asks: Vec<BoxedFuture<'_, Result<UnwrappedGift, SignerError>>> = Vec::with_capacity(gift_wraps.len());
    for &wrap in gift_wraps {
        let stopped = &stopped;
        asks.push(Box::pin(async move {
            if let Some(e) = stopped.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                return Err(e);
            }
            let opened = unwrap_gift_wrap(wrap).await;
            if let Err(e) = &opened {
                if e.undecided() {
                    stopped.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| e.clone());
                }
            }
            opened
        }));
    }
    futures_util::stream::iter(asks).buffered(UNWRAPS_IN_FLIGHT).collect().await
}

/// Who the local vault key belongs to, remembered against the vault's write count: resolving
/// the signer checks it with an atomic load and an uncontended lock, and a set() or clear() of
/// any vault key makes the next resolve derive it again. Holds a public key only.
static LOCAL_KEY_OWNER: std::sync::Mutex<Option<(usize, PublicKey)>> = std::sync::Mutex::new(None);

fn local_key_owner() -> Option<PublicKey> {
    let count = crate::crypto::guarded_key::write_count();
    let settled = count & 1 == 0;
    if settled {
        if let Some((at, pk)) = *LOCAL_KEY_OWNER.lock().unwrap_or_else(|e| e.into_inner()) {
            if at == count {
                return Some(pk);
            }
        }
    }
    let Some(pk) = crate::state::MY_SECRET_KEY.with_keys(|keys| keys.public_key()) else {
        *LOCAL_KEY_OWNER.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return None;
    };
    // Kept only if no write landed while it was derived, so it is this count's key.
    if settled && crate::crypto::guarded_key::write_count() == count {
        *LOCAL_KEY_OWNER.lock().unwrap_or_else(|e| e.into_inner()) = Some((count, pk));
    }
    Some(pk)
}

/// Resolve the active session's signer.
///
/// Fails CLOSED on identity mismatch: a remote-signer account's vault holds its
/// *client* keypair, whose pubkey is not the identity. Signing with it emits
/// wrong-identity events that self-reject on every reader (AuthorMismatch). A
/// local signer is checked here against the vault key's cached owner, which costs
/// no vault read unless the key changed, and again at sign/encrypt time.
pub fn active_signer() -> Result<ActiveSigner, String> {
    // Tests model a remote-signer account (identity signable, local vault empty),
    // which production resolves from `BUNKER_SIGNER`. There's no such handle to
    // fabricate in-process, so tests inject the signer directly.
    #[cfg(test)]
    if let Some(s) = TEST_SIGNER.read().ok().and_then(|g| g.clone()) {
        return Ok(s);
    }
    match signer_kind() {
        SignerKind::Bunker => {
            let inner = match bunker_signer() {
                Some(b) => b,
                None if bunker_suspended() => return Err("Your signer isn't connected yet.".into()),
                None => return Err("bunker account has no live signer (not yet connected)".into()),
            };
            Ok(ActiveSigner::Bunker(WatchedBunkerSigner::new(inner)))
        }
        SignerKind::Nip55 => {
            let pk = crate::state::my_public_key().ok_or("no active identity")?;
            Ok(ActiveSigner::Nip55(crate::nip55::Nip55Signer::new(pk)))
        }
        SignerKind::Nip07 => {
            let pk = crate::state::my_public_key().ok_or("no active identity")?;
            Ok(ActiveSigner::Nip07(crate::nip07::Nip07Signer::new(pk)))
        }
        SignerKind::Local => {
            if !crate::state::MY_SECRET_KEY.has_key() {
                return Err("no signer available (no local key)".to_string());
            }
            if let Some(pk) = crate::state::my_public_key() {
                // Refused here, before a caller starts work it can't finish; GuardedSigner
                // checks again at use, on the key it actually signs with.
                if local_key_owner() != Some(pk) {
                    return Err("local key does not match the active identity (remote-signer account with no live signer)".to_string());
                }
                return Ok(ActiveSigner::Local(crate::crypto::GuardedSigner::new(pk)));
            }
            // No bound identity (headless/CLI consumers and tests): the vault key is the identity.
            let pk = local_key_owner().ok_or("no signer available (no local key)")?;
            Ok(ActiveSigner::Local(crate::crypto::GuardedSigner::new(pk)))
        }
    }
}

// ============================================================================
// SignerKind — discriminator
// ============================================================================

/// Which signer backs the active account.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum SignerKind {
    /// The user's nsec lives in `MY_SECRET_KEY` on this device.
    Local = 0,
    /// The user's nsec lives on a remote NIP-46 signer; we only hold the
    /// client keypair used to RPC it.
    Bunker = 1,
    /// The user's nsec lives in an on-device NIP-55 signer app (Amber) reached
    /// over local Android IPC. Nothing secret is stored on this device at all
    /// (not even a client keypair). Android-only.
    Nip55 = 2,
    /// The user's nsec lives in a NIP-07 browser extension. Web-only; keyless
    /// like NIP-55.
    Nip07 = 3,
}

impl SignerKind {
    /// Persisted form used by the per-account settings KV.
    #[inline]
    pub fn as_setting_str(self) -> &'static str {
        match self {
            SignerKind::Local => "local",
            SignerKind::Bunker => "bunker",
            SignerKind::Nip55 => "nip55",
            SignerKind::Nip07 => "nip07",
        }
    }

    /// Parse from the on-disk setting string. Unknown values fall back to
    /// `Local` so an upgrade path from pre-NIP-46 accounts (which have no
    /// `signer_type` row) is the obvious default.
    #[inline]
    pub fn from_setting_str(s: &str) -> Self {
        match s {
            "bunker" => SignerKind::Bunker,
            "nip55" => SignerKind::Nip55,
            "nip07" => SignerKind::Nip07,
            _ => SignerKind::Local,
        }
    }
}

static SIGNER_KIND: AtomicU8 = AtomicU8::new(SignerKind::Local as u8);

/// The signer kind for the active session. Cheap to read; backed by an atomic.
#[inline]
pub fn signer_kind() -> SignerKind {
    match SIGNER_KIND.load(Ordering::Acquire) {
        1 => SignerKind::Bunker,
        2 => SignerKind::Nip55,
        3 => SignerKind::Nip07,
        _ => SignerKind::Local,
    }
}

/// Install the signer kind for the active session. Call at login after the
/// settings row has been read, and on swap before any signing work runs.
#[inline]
pub fn set_signer_kind(kind: SignerKind) {
    SIGNER_KIND.store(kind as u8, Ordering::Release);
}

/// `true` iff the active account signs via a remote NIP-46 bunker. Hot-path
/// helper for code that needs to branch on signer mode (e.g. parallelising
/// gift-wrap signing harder when each call pays a round-trip).
///
/// Reserve this for genuinely NIP-46-relay-specific logic. For "we don't hold
/// the identity key on this device" gates (key export refusal, keyless-account
/// feature availability) use `is_keyless()` instead — a NIP-55 account is
/// keyless but not a bunker.
#[inline]
pub fn is_bunker() -> bool {
    signer_kind() == SignerKind::Bunker
}

/// `true` iff the identity key is NOT held on this device — i.e. any remote /
/// external signer (NIP-46 bunker or NIP-55 Amber). The local `MY_SECRET_KEY`
/// vault does not hold the signing identity for these accounts, so anything
/// that reads or exports the raw nsec must gate on this and route through
/// `client.signer()` instead.
#[inline]
pub fn is_keyless() -> bool {
    signer_kind() != SignerKind::Local
}

// ============================================================================
// Client-keypair storage note
// ============================================================================
//
// The NIP-46 client keypair (used to RPC the bunker — not the user's
// identity) lives in the existing `MY_SECRET_KEY` vault for bunker accounts.
// This is intentional: every existing call site that loads "the active
// signing key" gets the client key, which is what the NIP-46 layer wants for
// its RPC envelope. For events the *user* sends, the path goes through
// `client.signer()` → `RemoteSigner`, which tunnels to the bunker — so user
// events are signed by the user's identity, RPC envelopes by the client key.
//
// This avoids needing a second GuardedKey vault and the slot-coordination
// problem that comes with it. The trade-off: bunker accounts share the same
// memory-protection footprint as local accounts (the user's identity isn't
// on this device at all).

// ============================================================================
// BUNKER_SIGNER — live NIP-46 handle
// ============================================================================

/// The active remote signer. `None` for local-signer sessions. Clones share one connection.
pub static BUNKER_SIGNER: LazyLock<RwLock<Option<RemoteSigner>>> =
    LazyLock::new(|| RwLock::new(None));

/// Snapshot the active bunker handle. Returns `None` for local-signer sessions.
#[inline]
pub fn bunker_signer() -> Option<RemoteSigner> {
    BUNKER_SIGNER.read().ok().and_then(|g| g.as_ref().cloned())
}

/// Install the bunker handle for the active session. Replaces any prior handle
/// without shutting it down — callers swapping should `take_bunker_signer()`
/// first and `.shutdown().await` the old one to drain its relay pool cleanly.
#[inline]
pub fn set_bunker_signer(signer: RemoteSigner) {
    if let Ok(mut g) = BUNKER_SIGNER.write() {
        *g = Some(signer);
    }
}

/// Atomically remove the bunker handle. Used by session teardown so the
/// caller can `.shutdown()` it without racing readers.
#[inline]
pub fn take_bunker_signer() -> Option<RemoteSigner> {
    BUNKER_SIGNER.write().ok().and_then(|mut g| g.take())
}

// ============================================================================
// Construction helpers
// ============================================================================

/// Parse a `bunker://` URL and return the relay URLs it lists. Used by the
/// Settings UI to render `"Connected via <relay>"` without re-bootstrapping.
/// Returns an empty Vec on any parse failure — the caller treats this as a
/// display-only signal and renders a generic fallback instead of erroring.
pub fn parse_bunker_relays(bunker_url: &str) -> Vec<String> {
    match NostrConnectUri::parse(bunker_url) {
        Ok(NostrConnectUri::Bunker { relays, .. }) => {
            relays.into_iter().map(|r| r.to_string()).collect()
        }
        _ => Vec::new(),
    }
}

/// Inspect a `bunker://` URL without bootstrapping: returns the remote
/// signer's pubkey (hex). Used by login flows to check whether a re-submitted
/// URL points at the same bunker as the active session (idempotent re-login)
/// versus a different bunker (which requires logout first). Cheap — no
/// network.
pub fn parse_bunker_remote_pubkey(bunker_url: &str) -> Result<String, String> {
    let uri = NostrConnectUri::parse(bunker_url)
        .map_err(|e| format!("Invalid bunker URL: {}", e))?;
    match uri {
        NostrConnectUri::Bunker { remote_signer_public_key, .. } => {
            // Force lowercase. `to_hex()` already returns lowercase per
            // nostr-sdk, but normalising here lets callers compare hex
            // forms with `==` without worrying about a future upstream
            // shift to mixed-case.
            Ok(remote_signer_public_key.to_hex().to_ascii_lowercase())
        }
        // Client-initiated URIs aren't supported as login entry points in v1;
        // they're for the reverse direction (we hand a URL to the signer).
        NostrConnectUri::Client { .. } => {
            Err("Client-initiated URIs not supported here; use a bunker:// URL".into())
        }
    }
}

// ============================================================================
// Vector app identity — surfaced to remote signers via NIP-46 metadata
// ============================================================================

/// Application name shown to the user by the remote signer when approving the
/// connection (e.g. on Amber's pairing screen).
pub const VECTOR_APP_NAME: &str = "Vector";

/// Marketing site — surfaced as the signer's "More info" link.
pub const VECTOR_APP_URL: &str = "https://vectorapp.io";

/// Icon shown by the signer alongside the app name. PNG, served from the
/// public GitHub mirror so the URL stays valid even if vectorapp.io changes
/// its asset layout. Signers cache by URL, so a stable target avoids
/// re-fetches on every pairing.
pub const VECTOR_APP_ICON: &str = "https://raw.githubusercontent.com/VectorPrivacy/Vector/master/crates/vector-app/shared/icons/icon.png";

/// Every event kind Vector asks an account's signer to sign, requested at pairing so none of them
/// prompts. `sign_event_async` holds the test suite to it.
pub const SIGNED_KINDS: &[u16] = &[
    0, 5, 13, 10030, 10050, 10063, 10304, 13303, 20013, 20014, 22242, 24242, 30030, 30078, 30315, 30316, 33302,
];

/// The kinds signed many times a day: what a pairing QR has room for.
const HOT_KINDS: &[u16] = &[0, 5, 13, 10050, 20013, 20014, 22242, 24242, 30078, 33302];

/// What Vector asks a NIP-46 signer to allow. Never `get_private_key`: the point of a remote
/// signer is that the identity key stays on it.
pub const VECTOR_NIP46_PERMS: &[&str] = &[
    "get_public_key",
    "sign_event",
    "nip04_encrypt",
    "nip04_decrypt",
    "nip44_encrypt",
    "nip44_decrypt",
];

fn perms_with(kinds: &[u16]) -> String {
    // Amber drops a `sign_event` that names no kind, others take it for all of them: send both.
    let kinds = kinds.iter().map(|k| format!("sign_event:{k}"));
    VECTOR_NIP46_PERMS.iter().map(|p| p.to_string()).chain(kinds).collect::<Vec<_>>().join(",")
}

const PERMS_ASKED: &str = "signer_perms";

fn perms_key() -> String {
    SIGNED_KINDS.iter().map(u16::to_string).collect::<Vec<_>>().join(",")
}

/// This account was paired asking for everything Vector signs now.
pub fn permissions_asked() {
    if let Err(e) = crate::db::set_sql_setting(PERMS_ASKED.into(), perms_key()) {
        crate::log_warn!("[Signer] {e}");
    }
}

/// Paired before Vector asked for all it signs, so its signer may prompt, or refuse unseen, where
/// a new pairing wouldn't. Pairing again settles it.
pub fn permissions_outdated() -> bool {
    matches!(signer_kind(), SignerKind::Bunker | SignerKind::Nip55)
        && crate::db::get_sql_setting(PERMS_ASKED.into()).is_ok_and(|asked| asked != Some(perms_key()))
}

/// [`permissions_outdated`], the first time it is asked for this list.
pub fn permissions_outdated_news() -> bool {
    const TOLD: &str = "signer_perms_told";
    permissions_outdated()
        && crate::db::get_sql_setting(TOLD.into()).is_ok_and(|told| told != Some(perms_key()))
        && crate::db::set_sql_setting(TOLD.into(), perms_key()).is_ok()
}

/// The full NIP-46 `perms` list.
pub(crate) fn nip46_perms() -> String {
    perms_with(SIGNED_KINDS)
}

/// How Vector introduces itself in a `bunker://` pairing, as `connect`'s metadata.
pub(crate) fn nip46_metadata() -> String {
    serde_json::json!({ "name": VECTOR_APP_NAME, "url": VECTOR_APP_URL, "image": VECTOR_APP_ICON }).to_string()
}

/// Build the NIP-46 metadata payload Vector advertises in client-initiated
/// `nostrconnect://` URIs. The signer reads this to render the approval
/// prompt — name and icon are the bits the user actually sees.
pub fn vector_metadata() -> NostrConnectMetadata {
    let mut md = NostrConnectMetadata::new(VECTOR_APP_NAME);
    if let Ok(url) = Url::parse(VECTOR_APP_URL) {
        md = md.url(url);
    }
    if let Ok(icon) = Url::parse(VECTOR_APP_ICON) {
        md = md.icons(vec![icon]);
    }
    md
}

/// Build a client-initiated `nostrconnect://` URI. The user copies this URL
/// into their signer app (or scans the QR rendering of it); the signer
/// initiates the connection back to the listed relays.
///
/// Multi-relay by design — single-relay connect URIs are a centralisation
/// trap: if that one relay goes down, the user can't reconnect to their own
/// account. Pass the live trusted-relay list from `state::TRUSTED_RELAYS`.
pub fn build_nostrconnect_uri(
    client_pubkey: PublicKey,
    relays: Vec<RelayUrl>,
) -> NostrConnectUri {
    NostrConnectUri::Client {
        public_key: client_pubkey,
        relays,
        metadata: vector_metadata(),
        secret: random_connect_secret(),
    }
}

/// Fresh NIP-46 pairing secret. The signer echoes it in the `connect` response;
/// a mismatch means someone else answered, so it must be unguessable per session.
fn random_connect_secret() -> String {
    use ::rand::RngCore;
    let mut bytes = [0u8; 16];
    ::rand::rngs::OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A client-initiated pairing: the signer that waits for it, and the `nostrconnect://` link to
/// show. Nothing connects until the signer is first asked something.
pub fn build_nostrconnect_session(
    client_keys: Keys,
    relays: Vec<RelayUrl>,
    timeout: Duration,
) -> Result<(RemoteSigner, String), String> {
    let uri = build_nostrconnect_uri(client_keys.public_key(), relays);
    let link = format!("{uri}&perms={}", perms_with(SIGNED_KINDS));
    let signer = RemoteSigner::new(uri, client_keys, timeout)?;
    Ok((signer, link))
}

/// `link` with only the hot permissions: a QR that carries every kind is too dense to scan.
pub fn nostrconnect_qr(link: &str) -> String {
    link.replace(&perms_with(SIGNED_KINDS), &perms_with(HOT_KINDS))
}

/// The signer behind a `bunker://` link, not contacted yet. `timeout` is how long it may show no
/// sign of life; one that does is given as long as a person needs.
pub fn build_bunker_signer(
    bunker_url: &str,
    client_keys: Keys,
    timeout: Duration,
) -> Result<RemoteSigner, String> {
    let uri = NostrConnectUri::parse(bunker_url)
        .map_err(|e| format!("Invalid bunker URL: {}", e))?;
    RemoteSigner::new(uri, client_keys, timeout)
}

/// Meet the signer and learn whose it is.
///
/// The signer's own pubkey (the one in its link) is NOT the user's for signers like Amber:
/// taking it for the identity produces events signed under the wrong key.
pub async fn prewarm_bunker(signer: &RemoteSigner) -> Result<PublicKey, String> {
    signer.user().await.map_err(|e| format!("Bunker prewarm failed: {}", e))
}

// ============================================================================
// BunkerConnectionState — observable connection lifecycle
// ============================================================================

/// Observable state of the bunker connection. The atomic backs hot-path reads
/// (e.g. send paths checking "is it safe to issue a sign call?"); state changes
/// also fan out to the frontend via `EventEmitter` so the UI can show a banner.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum BunkerConnectionState {
    /// No active bunker session. Either we're on a local account, or we're
    /// between login and the first successful bootstrap.
    Idle = 0,
    /// Currently bootstrapping (relay connect + remote-pubkey discovery).
    Connecting = 1,
    /// Bunker is reachable; signing calls should succeed.
    Online = 2,
    /// Bunker is unreachable. It is looked for in the background until it answers.
    Offline = 3,
    /// The signer answers, but no longer knows this app or signs for someone else: only pairing
    /// again helps.
    Unpaired = 4,
}

impl BunkerConnectionState {
    /// User-facing label, mirrored to the frontend in `bunker_state` events.
    pub fn as_label(self) -> &'static str {
        match self {
            BunkerConnectionState::Idle => "idle",
            BunkerConnectionState::Connecting => "connecting",
            BunkerConnectionState::Online => "online",
            BunkerConnectionState::Offline => "offline",
            BunkerConnectionState::Unpaired => "unpaired",
        }
    }
}

static BUNKER_STATE: AtomicU8 = AtomicU8::new(BunkerConnectionState::Idle as u8);

/// Read the live bunker connection state. Backed by an atomic; cheap to call.
#[inline]
pub fn bunker_state() -> BunkerConnectionState {
    match BUNKER_STATE.load(Ordering::Acquire) {
        1 => BunkerConnectionState::Connecting,
        2 => BunkerConnectionState::Online,
        3 => BunkerConnectionState::Offline,
        4 => BunkerConnectionState::Unpaired,
        _ => BunkerConnectionState::Idle,
    }
}

/// Install a new bunker state and fan out a `bunker_state` event to the
/// frontend. No-op if the state didn't change — avoids spamming the UI with
/// duplicate transitions when a signing call confirms what's already known.
pub fn set_bunker_state(new_state: BunkerConnectionState) {
    let prev = BUNKER_STATE.swap(new_state as u8, Ordering::AcqRel);
    if prev == new_state as u8 {
        return;
    }
    crate::traits::emit_event_json(
        "bunker_state",
        serde_json::json!({ "state": new_state.as_label() }),
    );
}

// ============================================================================
// WatchedBunkerSigner — a RemoteSigner with bunker_state observability
// ============================================================================

/// `VectorSigner` over the remote signer that keeps `BUNKER_STATE` honest: a signer that answers
/// is online, whatever it answered; only one that doesn't is offline, and is then looked for.
///
/// Bound to the session it was made in, so an operation that ends after an account swap changes
/// nothing for the account now on screen.
#[derive(Debug, Clone)]
pub struct WatchedBunkerSigner {
    inner: RemoteSigner,
    session: std::sync::Arc<crate::db::Session>,
}

impl WatchedBunkerSigner {
    pub fn new(inner: RemoteSigner) -> Self {
        Self { inner, session: crate::db::current_session() }
    }

    /// Flip state only when the captured session is still active.
    #[inline]
    fn flip(&self, state: BunkerConnectionState) {
        if self.session.is_live() {
            set_bunker_state(state);
        }
    }

    /// Test-only view onto the captured guard so a test can assert the
    /// wrapper is bound to the session generation at construction.
    #[cfg(test)]
    pub(crate) fn session_id_for_test(&self) -> u64 {
        self.session.id()
    }

    /// Record what an outcome says about the signer.
    fn watch<T>(&self, res: Result<T, SignerError>) -> Result<T, SignerError> {
        match &res {
            Err(e) if crate::nip46::unpaired(e) => self.flip(BunkerConnectionState::Unpaired),
            Err(e) if e.fault() == SignerFault::Unavailable => {
                self.flip(BunkerConnectionState::Offline);
                if self.session.is_live() {
                    look_for_signer();
                }
            }
            _ => {
                let back = bunker_state() == BunkerConnectionState::Offline;
                self.flip(BunkerConnectionState::Online);
                if back && self.session.is_live() {
                    signer_back(false);
                }
            }
        }
        res
    }
}

#[derive(Default)]
struct AuthMissed(std::sync::atomic::AtomicBool);

/// A relay asked who we are and the signer couldn't say.
pub(crate) fn relay_auth_missed() {
    crate::db::current_session().scoped::<AuthMissed, AuthMissed>().0.store(true, Ordering::Release);
}

static ON_RETURN: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// What a client reads again when the signer it opened without turns up.
pub fn set_on_return(read_again: fn()) {
    let _ = ON_RETURN.set(read_again);
}

/// The signer answers again: open what waited for it. `missed_boot` when it was away as the
/// account opened, so what boot reads with it has to be read again.
pub fn signer_back(missed_boot: bool) {
    crate::parked::wake();
    let unread = crate::db::current_session().scoped::<AuthMissed, AuthMissed>().0.swap(false, Ordering::AcqRel);
    if missed_boot {
        if let Some(read_again) = ON_RETURN.get() {
            read_again();
        }
    }
    if unread || missed_boot {
        crate::db::spawn_bound(crate::transport::cycle::cycle_circuits());
    }
}

/// Between looks for a signer that went quiet, doubling up to the longest.
const FIRST_LOOK: Duration = Duration::from_secs(5);
const LONGEST_LOOK: Duration = Duration::from_secs(5 * 60);

#[derive(Default)]
struct Looking {
    on: std::sync::atomic::AtomicBool,
    again: tokio::sync::Notify,
}

fn looking() -> std::sync::Arc<Looking> {
    crate::db::current_session().scoped::<Looking, _>()
}

/// Look for the account's signer until it answers, then let what waited for it go on.
pub fn look_for_signer() {
    let looking = looking();
    if looking.on.swap(true, Ordering::AcqRel) {
        return;
    }
    crate::db::spawn_bound(async move {
        let mut wait = Duration::ZERO;
        let mut missed_boot = false;
        while crate::db::session_is_live() {
            let _ = crate::rt::time::timeout(wait, looking.again.notified()).await;
            wait = (wait * 2).clamp(FIRST_LOOK, LONGEST_LOOK);
            let Some(signer) = bunker_signer() else {
                // Closed for a network switch, it is put back once the network is up.
                if bunker_suspended() { continue } else { break }
            };
            let met = if signer.is_met() { signer.is_there().await } else { signer.user().await.map(drop) };
            if !crate::db::session_is_live() {
                break;
            }
            match met {
                Err(e) if e.fault() == SignerFault::Unavailable && !crate::nip46::unpaired(&e) => {
                    missed_boot |= !signer.is_met();
                    // A closed client was replaced meanwhile, and says nothing of the new one.
                    if !signer.is_closed() {
                        set_bunker_state(BunkerConnectionState::Offline);
                    }
                }
                Err(e) => {
                    crate::log_warn!("[Signer] {e}");
                    set_bunker_state(if crate::nip46::unpaired(&e) { BunkerConnectionState::Unpaired } else { BunkerConnectionState::Online });
                    break;
                }
                Ok(()) => {
                    set_bunker_state(BunkerConnectionState::Online);
                    signer_back(missed_boot);
                    let moved = signer.follow_relays().await;
                    if let Some(link) = moved.filter(|_| crate::db::session_is_live()) {
                        if let Err(e) = crate::db::set_bunker_url(&link.to_string()).await {
                            crate::log_warn!("[Signer] its new relays were not kept: {e}");
                        }
                    }
                    break;
                }
            }
        }
        looking.on.store(false, Ordering::Release);
    });
}

/// The app came to the front or the network came back: look for a missing signer now.
pub fn look_again() {
    if is_bunker() && bunker_state() == BunkerConnectionState::Offline {
        looking().again.notify_one();
        look_for_signer();
    }
}

/// Put the signer of a paired account in its slot without waiting for it: `link` is its stored
/// link, `user` the identity on record. It is met in the background.
pub fn install_paired(link: &str, client_keys: Keys, user: PublicKey) -> Result<Option<RemoteSigner>, String> {
    let NostrConnectUri::Bunker { remote_signer_public_key, relays, .. } =
        NostrConnectUri::parse(link).map_err(|e| format!("Invalid bunker URL: {e}"))?
    else {
        return Err("the stored signer link is not a bunker link".into());
    };
    let signer = RemoteSigner::known(remote_signer_public_key, relays, client_keys, Some(user), PATIENCE);
    let old = take_bunker_signer();
    *SUSPENDED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    set_bunker_signer(signer);
    set_bunker_state(BunkerConnectionState::Connecting);
    Ok(old)
}

/// `link` without its pairing secret, which works once and is a credential until then.
pub fn without_secret(link: &str) -> String {
    match NostrConnectUri::parse(link) {
        Ok(NostrConnectUri::Bunker { remote_signer_public_key, relays, secret: Some(_) }) => {
            NostrConnectUri::Bunker { remote_signer_public_key, relays, secret: None }.to_string()
        }
        _ => link.to_string(),
    }
}

/// How long a paired signer may show no sign of life before a request gives up on it.
const PATIENCE: Duration = Duration::from_secs(45);

impl AsyncGetPublicKey for WatchedBunkerSigner {
    type Error = SignerError;

    fn get_public_key_async(&self) -> BoxedFuture<'_, Result<PublicKey, Self::Error>> {
        Box::pin(async move { self.watch(self.inner.user().await) })
    }
}

impl AsyncSignEvent for WatchedBunkerSigner {
    type Error = SignerError;

    fn sign_event_async(&self, unsigned: UnsignedEvent) -> BoxedFuture<'_, Result<Event, Self::Error>> {
        Box::pin(async move { self.watch(self.inner.sign_event(unsigned).await) })
    }
}

impl AsyncNip04 for WatchedBunkerSigner {
    type Error = SignerError;

    fn nip04_encrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move { self.watch(self.inner.cipher("nip04_encrypt", public_key, content).await) })
    }

    fn nip04_decrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        encrypted_content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move {
            self.watch(self.inner.cipher("nip04_decrypt", public_key, encrypted_content).await)
        })
    }
}

impl AsyncNip44 for WatchedBunkerSigner {
    type Error = SignerError;

    fn nip44_encrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        content: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move { self.watch(self.inner.cipher("nip44_encrypt", public_key, content).await) })
    }

    fn nip44_decrypt_async<'a>(
        &'a self,
        public_key: &'a PublicKey,
        payload: &'a str,
    ) -> BoxedFuture<'a, Result<String, Self::Error>> {
        Box::pin(async move { self.watch(self.inner.cipher("nip44_decrypt", public_key, payload).await) })
    }
}

// ============================================================================
// attempt_bunker_login — end-to-end: build → prewarm → install
// ============================================================================

/// Pair with the signer behind a `bunker://` link and install it as the active one. Returns the
/// identity it signs for.
///
/// Emits `bunker_state` transitions: Connecting → Online (on success) or
/// Connecting → Offline (on failure). The caller is expected to update the
/// account-level discriminator (`signer_kind`) separately — this helper deals
/// only with the live connection.
pub async fn attempt_bunker_login(
    bunker_url: &str,
    client_keys: Keys,
    timeout: Duration,
) -> Result<PublicKey, String> {
    set_bunker_state(BunkerConnectionState::Connecting);

    let nc = match build_bunker_signer(bunker_url, client_keys, timeout) {
        Ok(nc) => nc,
        Err(e) => {
            set_bunker_state(BunkerConnectionState::Offline);
            return Err(e);
        }
    };
    let pairing = track_pairing(&nc);

    match prewarm_bunker(&nc).await {
        Ok(remote_pk) => match pairing.install(nc) {
            Ok(old) => {
                // A prior signer (retry-after-blip path) drains in the background:
                // repeated calls would otherwise leak relay pools fighting for slots.
                if let Some(old) = old {
                    // spawn-detached: drains the replaced signer's relay pool; it holds no
                    // account state and must finish even if the account swaps meanwhile.
                    crate::rt::spawn(async move { let _ = old.shutdown().await; });
                }
                set_bunker_state(BunkerConnectionState::Online);
                Ok(remote_pk)
            }
            Err(PairingAborted) => {
                set_bunker_state(BunkerConnectionState::Offline);
                Err(NETWORK_CHANGED.into())
            }
        },
        Err(e) => {
            set_bunker_state(BunkerConnectionState::Offline);
            Err(if pairing.aborted() { NETWORK_CHANGED.into() } else { e })
        }
    }
}

// ============================================================================
// Network switches
// ============================================================================

/// A bunker closed for a network switch: what rebuilds it once the new network is ready.
struct Suspended {
    uri: NostrConnectUri,
    keys: Keys,
    user: Option<PublicKey>,
}

static SUSPENDED: std::sync::Mutex<Option<Suspended>> = std::sync::Mutex::new(None);

/// What a pairing that a network switch cut off reports.
pub const NETWORK_CHANGED: &str = "The network changed. Try again.";

// A NIP-46 client between its build and its install sits in no slot, where a
// network switch would miss it: every one is registered here until it is installed or dropped.
struct Pairing {
    id: u64,
    nc: RemoteSigner,
    aborted: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

static PAIRINGS: std::sync::Mutex<Vec<Pairing>> = std::sync::Mutex::new(Vec::new());
static PAIRING_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// A network switch cut the pairing off before it could be installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairingAborted;

/// Held while a NIP-46 client pairs outside the signer slot. A network switch shuts the client
/// down and marks the pairing aborted; dropping the guard forgets it.
#[must_use = "the pairing is forgotten when the guard drops"]
pub struct PairingGuard {
    id: u64,
    aborted: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl PairingGuard {
    /// A network switch cut this pairing off: its sockets are closed and it must not be used.
    pub fn aborted(&self) -> bool {
        self.aborted.load(Ordering::Acquire)
    }

    /// Install the paired client, returning the signer it replaces. Atomic against a switch: the
    /// switch either finds it in the slot or has already aborted (and shut down) the pairing.
    pub fn install(self, nc: RemoteSigner) -> Result<Option<RemoteSigner>, PairingAborted> {
        let mut pairings = PAIRINGS.lock().unwrap_or_else(|e| e.into_inner());
        if self.aborted() {
            return Err(PairingAborted);
        }
        pairings.retain(|p| p.id != self.id);
        let old = take_bunker_signer();
        set_bunker_signer(nc);
        // A freshly paired signer supersedes one a switch suspended.
        *SUSPENDED.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(old)
    }
}

impl Drop for PairingGuard {
    fn drop(&mut self) {
        PAIRINGS.lock().unwrap_or_else(|e| e.into_inner()).retain(|p| p.id != self.id);
    }
}

/// Register a NIP-46 client that is not in the signer slot yet.
pub fn track_pairing(nc: &RemoteSigner) -> PairingGuard {
    let id = PAIRING_SEQ.fetch_add(1, Ordering::Relaxed);
    let aborted = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    PAIRINGS.lock().unwrap_or_else(|e| e.into_inner()).push(Pairing { id, nc: nc.clone(), aborted: aborted.clone() });
    PairingGuard { id, aborted }
}

fn abort_pairings() -> Vec<RemoteSigner> {
    PAIRINGS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .drain(..)
        .map(|p| {
            p.aborted.store(true, Ordering::Release);
            p.nc
        })
        .collect()
}

/// Close the signer for a network switch, with every pairing in flight, keeping what rebuilds it.
pub async fn suspend_bunker() {
    for nc in abort_pairings() {
        nc.shutdown().await;
    }
    let Some(nc) = bunker_signer() else { return };
    if !nc.is_open() {
        return;
    }
    let Some(nc) = take_bunker_signer() else { return };
    match nc.known_uri() {
        Some(uri) => {
            let user = crate::state::my_public_key();
            *SUSPENDED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Suspended { uri, keys: nc.local_keys().clone(), user });
            set_bunker_state(BunkerConnectionState::Connecting);
        }
        // A signer pairing still waiting for its approval: nothing to rebuild, it starts over.
        None => set_bunker_state(BunkerConnectionState::Offline),
    }
    nc.shutdown().await;
}

/// Put a suspended signer back on the network now in use. A no-op unless one was suspended.
pub async fn resume_bunker() {
    if bunker_signer().is_some() {
        return look_again();
    }
    let Some(Suspended { uri, keys, user }) = SUSPENDED.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let NostrConnectUri::Bunker { remote_signer_public_key, relays, .. } = uri else { return };
    set_bunker_signer(RemoteSigner::known(remote_signer_public_key, relays, keys, user, PATIENCE));
    looking().again.notify_one();
    look_for_signer();
}

/// Whether a bunker is suspended until the network is ready.
pub fn bunker_suspended() -> bool {
    SUSPENDED.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// A signer pairing is still waiting for its approval, in the slot or outside it.
pub fn pairing_pending() -> bool {
    (bunker_signer().is_some() && bunker_state() == BunkerConnectionState::Connecting)
        || !PAIRINGS.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

// ============================================================================
// Teardown
// ============================================================================

/// Clear all bunker-specific state. Called by `reset_session()` so a swap
/// from bunker → local (or between two bunker accounts) leaves no stale
/// keying material, relay-pool handles, or stale connection-state observed
/// by the frontend. The caller is responsible for `.shutdown().await`-ing
/// the returned signer outside the lock.
pub fn drain_bunker_state() -> Option<RemoteSigner> {
    // Resets SIGNER_KIND for EVERY signer kind, not just bunker — `reset_session`
    // calls this unconditionally, so a NIP-55 (or any) → local swap lands the
    // discriminator back at Local before the next account's login re-reads its
    // own signer_type. Do NOT make this bunker-conditional or is_keyless() gets
    // stuck across swaps.
    set_signer_kind(SignerKind::Local);
    set_bunker_state(BunkerConnectionState::Idle);
    *SUSPENDED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    take_bunker_signer()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A signer other than the vault (here the test stand-in for a remote one) seals and wraps
    /// through its own signing, never the vault's key.
    #[tokio::test]
    async fn a_signer_that_is_not_the_vault_seals_and_wraps_itself() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let (vault_key, remote, peer) = (Keys::generate(), Keys::generate(), Keys::generate());
        crate::state::MY_SECRET_KEY.store_from_keys(&vault_key, &[]);
        set_test_signer(Some(ActiveSigner::Keys(remote.clone())));
        let rumor = EventBuilder::new(Kind::PrivateDirectMessage, "x").finalize_unsigned(remote.public_key());
        let seal = seal_rumor(rumor.clone(), &peer.public_key()).await;
        let wrap = gift_wrap(&peer.public_key(), rumor, []).await;
        set_test_signer(None);
        crate::state::MY_SECRET_KEY.clear(&[]);
        assert_eq!(seal.unwrap().pubkey, remote.public_key(), "sealed by the signer");
        let opened = UnwrappedGift::from_gift_wrap(&peer, &wrap.unwrap()).unwrap();
        assert_eq!(opened.sender, remote.public_key(), "wrapped by the signer");
    }

    #[test]
    fn resolving_a_local_signer_refuses_a_vault_key_that_is_not_the_identity() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        set_signer_kind(SignerKind::Local);
        let (me, other) = (Keys::generate(), Keys::generate());
        crate::state::set_my_public_key(me.public_key());
        crate::state::MY_SECRET_KEY.store_from_keys(&other, &[]);
        let refused = active_signer().is_err();
        crate::state::MY_SECRET_KEY.store_from_keys(&me, &[]);
        let accepted = matches!(active_signer(), Ok(ActiveSigner::Local(_)));
        crate::state::MY_SECRET_KEY.clear(&[]);
        crate::state::clear_my_public_key();
        assert!(refused, "a key that isn't the identity is refused before any work");
        assert!(accepted, "the identity's own key resolves");
    }

    #[test]
    fn the_vault_keys_owner_follows_every_set_and_clear() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let (me, other) = (Keys::generate(), Keys::generate());
        crate::state::MY_SECRET_KEY.store_from_keys(&me, &[]);
        assert_eq!(local_key_owner(), Some(me.public_key()));
        assert_eq!(local_key_owner(), Some(me.public_key()), "answered again from the cache");
        crate::state::MY_SECRET_KEY.store_from_keys(&other, &[]);
        assert_eq!(local_key_owner(), Some(other.public_key()), "a set is never answered from a stale cache");
        // Another key's write moves the count too, and the owner is derived again, unchanged.
        crate::state::ENCRYPTION_KEY.set([7u8; 32], &[&crate::state::MY_SECRET_KEY]);
        assert_eq!(local_key_owner(), Some(other.public_key()));
        crate::state::ENCRYPTION_KEY.clear(&[&crate::state::MY_SECRET_KEY]);
        crate::state::MY_SECRET_KEY.clear(&[]);
        assert_eq!(local_key_owner(), None);
    }

    #[test]
    fn setting_roundtrip() {
        assert_eq!(SignerKind::from_setting_str("local"), SignerKind::Local);
        assert_eq!(SignerKind::from_setting_str("bunker"), SignerKind::Bunker);
        assert_eq!(SignerKind::from_setting_str("nip55"), SignerKind::Nip55);
        assert_eq!(SignerKind::from_setting_str("nip07"), SignerKind::Nip07);
        assert_eq!(SignerKind::Nip07.as_setting_str(), "nip07");
        assert_eq!(SignerKind::Local.as_setting_str(), "local");
        assert_eq!(SignerKind::Bunker.as_setting_str(), "bunker");
        assert_eq!(SignerKind::Nip55.as_setting_str(), "nip55");
        // Unknown values fall back to Local — upgrade path for pre-NIP-46 rows.
        assert_eq!(SignerKind::from_setting_str(""), SignerKind::Local);
        assert_eq!(SignerKind::from_setting_str("garbage"), SignerKind::Local);
    }

    // SIGNER_KIND + BUNKER_SIGNER + BUNKER_STATE are process-wide atomics /
    // locks. Cargo runs `#[test]` functions in parallel, so any pair of
    // tests that mutate the same global races and produces flaky failures.
    // Bundled into one test function so the sequence is deterministic —
    // mirrors `session_helpers_round_trip_and_clear` in state.rs which
    // does the same for `MY_PUBLIC_KEY` / `PENDING_INVITE`.
    #[test]
    fn atomic_state_round_trips_and_drains() {
        // Held so tests that resolve a Local signer never see the kind flipped mid-test.
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        // Defensive cleanup: a previous test panic could have left a non-
        // default value behind.
        set_signer_kind(SignerKind::Local);
        set_bunker_state(BunkerConnectionState::Idle);

        // atomic kind roundtrip
        set_signer_kind(SignerKind::Bunker);
        assert_eq!(signer_kind(), SignerKind::Bunker);
        assert!(is_bunker());
        assert!(is_keyless());
        set_signer_kind(SignerKind::Local);
        assert_eq!(signer_kind(), SignerKind::Local);
        assert!(!is_bunker());
        assert!(!is_keyless());

        // NIP-55 is keyless but NOT a bunker — the two gates must not conflate.
        set_signer_kind(SignerKind::Nip55);
        assert_eq!(signer_kind(), SignerKind::Nip55);
        assert!(!is_bunker());
        assert!(is_keyless());
        set_signer_kind(SignerKind::Local);

        // drain resets discriminator + state and returns the (absent) signer
        set_signer_kind(SignerKind::Bunker);
        set_bunker_state(BunkerConnectionState::Online);
        let drained = drain_bunker_state();
        assert!(drained.is_none());
        assert_eq!(signer_kind(), SignerKind::Local);
        assert_eq!(bunker_state(), BunkerConnectionState::Idle);

        // drain is idempotent — running again on already-cleared state is
        // safe (no panic, no spurious event), and leaves things clean.
        let drained_again = drain_bunker_state();
        assert!(drained_again.is_none());
        assert_eq!(signer_kind(), SignerKind::Local);
        assert_eq!(bunker_state(), BunkerConnectionState::Idle);
    }

    #[test]
    fn bunker_state_label_covers_all_variants() {
        // Whenever a new BunkerConnectionState is added, this test forces a
        // matching label so the frontend's `bunker_state` listener never sees
        // an unlabelled discriminant.
        assert_eq!(BunkerConnectionState::Idle.as_label(), "idle");
        assert_eq!(BunkerConnectionState::Connecting.as_label(), "connecting");
        assert_eq!(BunkerConnectionState::Online.as_label(), "online");
        assert_eq!(BunkerConnectionState::Offline.as_label(), "offline");
    }

    #[test]
    fn parse_bunker_relays_returns_relays_from_bunker_uri() {
        let signer_keys = Keys::generate();
        let r1 = RelayUrl::parse("wss://relay1.example").unwrap();
        let r2 = RelayUrl::parse("wss://relay2.example").unwrap();
        let uri = NostrConnectUri::Bunker {
            remote_signer_public_key: signer_keys.public_key(),
            relays: vec![r1.clone(), r2.clone()],
            secret: None,
        };
        let relays = parse_bunker_relays(&uri.to_string());
        assert_eq!(relays.len(), 2);
        assert!(relays.iter().any(|r| r.contains("relay1.example")));
        assert!(relays.iter().any(|r| r.contains("relay2.example")));
    }

    #[test]
    fn parse_bunker_relays_returns_empty_on_invalid_input() {
        // Display-only signal; never panics, never errors. Bad input collapses
        // to "no relays known" so the Security panel falls back to "unknown"
        // instead of crashing.
        assert!(parse_bunker_relays("").is_empty());
        assert!(parse_bunker_relays("not a url").is_empty());
        assert!(parse_bunker_relays("http://example.com").is_empty());

        // Client-initiated URIs also return empty — they're not the bunker
        // form we want to surface relays for.
        let client_keys = Keys::generate();
        let relay = RelayUrl::parse("wss://relay.example").unwrap();
        let client_uri = build_nostrconnect_uri(client_keys.public_key(), vec![relay]);
        assert!(parse_bunker_relays(&client_uri.to_string()).is_empty(),
            "client URI must not surface as a bunker relay list");
    }

    #[test]
    fn parse_bunker_remote_pubkey_invalid_url() {
        assert!(parse_bunker_remote_pubkey("not a url").is_err());
        assert!(parse_bunker_remote_pubkey("").is_err());
        assert!(parse_bunker_remote_pubkey("http://example.com").is_err());
    }

    #[test]
    fn parse_bunker_remote_pubkey_rejects_client_uri() {
        // A client-initiated `nostrconnect://` URI is not a login entry point;
        // accepting it would let a hostile clipboard string register an
        // attacker-controlled client pubkey as "the remote signer".
        let client_keys = Keys::generate();
        let relay = RelayUrl::parse("wss://relay.example").unwrap();
        let uri = build_nostrconnect_uri(client_keys.public_key(), vec![relay]);
        let err = parse_bunker_remote_pubkey(&uri.to_string())
            .expect_err("client URI must be rejected");
        assert!(err.contains("Client-initiated"), "unexpected error: {}", err);
    }

    #[test]
    fn parse_bunker_remote_pubkey_normalizes_lowercase() {
        // Build a valid bunker URI with a known pubkey and verify the parse
        // result is forced to lowercase regardless of upstream casing choice.
        let signer_keys = Keys::generate();
        let relay = RelayUrl::parse("wss://relay.example").unwrap();
        let uri = NostrConnectUri::Bunker {
            remote_signer_public_key: signer_keys.public_key(),
            relays: vec![relay],
            secret: None,
        };
        let parsed = parse_bunker_remote_pubkey(&uri.to_string())
            .expect("valid bunker URI");
        assert_eq!(parsed, signer_keys.public_key().to_hex().to_ascii_lowercase());
        assert_eq!(parsed, parsed.to_ascii_lowercase(),
            "callers may compare with == — output must already be lowercase");
    }

    #[test]
    fn vector_metadata_carries_app_name_and_icon() {
        let md = vector_metadata();
        let json = serde_json::to_string(&md).expect("metadata serializes");
        assert!(json.contains(VECTOR_APP_NAME),
            "metadata must include app name for the signer's approval prompt; got {}", json);
        assert!(json.contains("vectorapp.io"),
            "metadata must reference the app URL for the signer's 'More info' link");
    }

    #[test]
    fn nip46_perms_list_excludes_get_private_key() {
        // The whole point of a Remote Signer is keeping the identity nsec on
        // the signer device. Adding `get_private_key` to the requested perms
        // would invite the signer to expose it back to Vector and defeat the
        // threat model. This test fails loudly if a future edit re-adds it.
        for perm in VECTOR_NIP46_PERMS {
            assert!(!perm.contains("get_private_key"),
                "VECTOR_NIP46_PERMS must never include get_private_key (found: {})", perm);
            assert!(!perm.contains("private_key"),
                "perm string looks dangerous: {}", perm);
        }
    }

    #[test]
    fn build_nostrconnect_session_appends_perms_query_param() {
        let client_keys = Keys::generate();
        let relay = RelayUrl::parse("wss://relay.example").unwrap();
        let (_nc, uri) = build_nostrconnect_session(
            client_keys,
            vec![relay],
            std::time::Duration::from_secs(1),
        ).expect("session builds");
        assert!(uri.contains("perms="),
            "URI must carry perms query param so signers can scope the pairing; got: {}", uri);
        // Every permission we DO ask for must appear in the URI.
        for perm in VECTOR_NIP46_PERMS {
            assert!(uri.contains(perm),
                "URI missing permission '{}': {}", perm, uri);
        }
        // And get_private_key must NOT.
        assert!(!uri.contains("get_private_key"),
            "URI must never request get_private_key: {}", uri);
    }

    #[test]
    fn a_pairing_asks_for_every_kind_and_its_qr_for_the_common_ones() {
        let relays = ["wss://relay.one.example", "wss://relay.two.example"].map(|r| RelayUrl::parse(r).unwrap()).to_vec();
        let (_nc, link) = build_nostrconnect_session(Keys::generate(), relays, Duration::from_secs(1)).unwrap();
        for kind in SIGNED_KINDS {
            assert!(link.split([',', '=', '&']).any(|p| p == format!("sign_event:{kind}")), "{kind} in {link}");
        }
        let qr = nostrconnect_qr(&link);
        assert!(qr.len() < link.len());
        for kind in HOT_KINDS {
            assert!(SIGNED_KINDS.contains(kind));
            assert!(qr.split([',', '=', '&']).any(|p| p == format!("sign_event:{kind}")), "{kind} in {qr}");
        }
        assert_eq!(NostrConnectUri::parse(&link).unwrap(), NostrConnectUri::parse(&qr).unwrap());
    }

    #[test]
    fn a_stored_link_loses_its_secret_and_nothing_else() {
        let pk = Keys::generate().public_key();
        let link = format!("bunker://{pk}?relay=wss%3A%2F%2Frelay.one.example&relay=wss%3A%2F%2Frelay.two.example&secret=once");
        let kept = without_secret(&link);
        assert!(!kept.contains("once"), "{kept}");
        assert_eq!(parse_bunker_relays(&kept), parse_bunker_relays(&link));
        assert_eq!(parse_bunker_remote_pubkey(&kept), parse_bunker_remote_pubkey(&link));
        assert_eq!(without_secret(&kept), kept);
        assert_eq!(without_secret("not a link"), "not a link");
    }

    // Combined into one #[test] to serialise mutation of process-wide globals
    // (BUNKER_STATE, BUNKER_SIGNER). See the rationale on
    // `atomic_state_round_trips_and_drains` above.
    #[test]
    fn watched_signer_session_gate_and_state_transitions() {
        // It swaps the live session, which every transport test reads.
        let _db = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());

        let relay = RelayUrl::parse("wss://relay.example").unwrap();
        let nc = RemoteSigner::known(Keys::generate().public_key(), vec![relay], Keys::generate(), None, PATIENCE);

        let gen_before = crate::db::current_session_id();
        let watched = WatchedBunkerSigner::new(nc);
        assert_eq!(watched.session_id_for_test(), gen_before,
            "WatchedBunkerSigner must capture the live session generation at construction");

        // Pre-swap: flip emits because the captured guard matches.
        set_bunker_state(BunkerConnectionState::Idle);
        watched.flip(BunkerConnectionState::Online);
        assert_eq!(bunker_state(), BunkerConnectionState::Online,
            "flip with valid session must update bunker_state");

        // Simulate a session swap (logout / account swap). The captured
        // guard goes stale; subsequent flips must be ignored so a leftover
        // in-flight signing call from the previous account can't leak
        // bunker_state changes into the new session.
        crate::db::close_database();
        set_bunker_state(BunkerConnectionState::Online);
        watched.flip(BunkerConnectionState::Offline);
        assert_eq!(bunker_state(), BunkerConnectionState::Online,
            "flip with stale session must be a no-op");

        // Cleanup so subsequent test runs / siblings see a sane state.
        set_bunker_state(BunkerConnectionState::Idle);
    }
}

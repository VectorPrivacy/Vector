//! Message sending — NIP-17 gift-wrapped DMs (text and file attachments).
//!
//! This is the core send pipeline used by all Vector interfaces (GUI, CLI, SDK).
//! Clients provide a `SendCallback` for status notifications (pending/sent/failed/progress)
//! and a `SendConfig` for retry/cancel behavior.

use crate::event_ext::FinalizeUnsignedWithId;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use nostr_sdk::prelude::*;

/// NIP-59's gift-wrap backdating window (0 to 2 days).
///
/// nostr 0.45 made its own copy of this private, but the wrap timestamps we mint
/// must stay inside the window readers expect, so it's pinned here rather than
/// re-guessed per call site.
pub const NIP59_RANDOM_TIMESTAMP_TWEAK: Range<u64> = 0..172_800;

/// `crate::clock::timestamp()` backdated by a random offset inside the NIP-59 window.
///
/// 0.45.0 removed `Timestamp::tweaked`; this mirrors what nip59 does internally.
pub fn tweaked_timestamp() -> Timestamp {
    use ::rand::Rng;
    let secs: u64 = ::rand::thread_rng().gen_range(NIP59_RANDOM_TIMESTAMP_TWEAK);
    Timestamp::from_secs(crate::clock::timestamp().as_secs().saturating_sub(secs))
}

use crate::state::{nostr_client, my_public_key, STATE};
use crate::types::{Message, Attachment};
use crate::crypto;

// ============================================================================
// SendCallback — Client notification trait
// ============================================================================

/// Callbacks invoked during the DM send pipeline.
///
/// Each method has a default no-op so simple callers (CLI, bots, tests)
/// implement only what they need. Methods are synchronous and non-fallible
/// by design — they should never block the send pipeline.
///
/// Exception: `on_upload_progress` returns `Result` — return `Err` to cancel.
pub trait SendCallback: Send + Sync {
    /// Message created and added to STATE as pending.
    fn on_pending(&self, _chat_id: &str, _msg: &Message) {}

    /// The flag a cancel flips for this pending message, if the client keeps one.
    /// The uploader polls it between progress ticks, so a cancel lands at once
    /// even while nothing is moving.
    fn cancel_token(&self, _pending_id: &str) -> Option<Arc<AtomicBool>> {
        None
    }

    /// File upload progress. Return Err("...") to cancel the upload.
    fn on_upload_progress(
        &self,
        _pending_id: &str,
        _percentage: u8,
        _bytes_sent: u64,
    ) -> Result<(), String> {
        Ok(())
    }

    /// Upload complete, attachment URL now available.
    fn on_upload_complete(&self, _chat_id: &str, _pending_id: &str, _attachment_id: &str, _url: &str) {}
    /// What an upload is doing before its bytes move: sealing (`"encrypting"`, with its
    /// percentage when it is streamed) or getting underway (`"starting"`).
    fn on_upload_stage(&self, _pending_id: &str, _stage: &str, _pct: Option<u8>) {}

    /// Message successfully delivered to at least one relay.
    /// `old_id` is the pending ID, `msg` has the real event ID.
    fn on_sent(&self, _chat_id: &str, _old_id: &str, _msg: &Message) {}

    /// Message delivery failed after all retry attempts.
    fn on_failed(&self, _chat_id: &str, _old_id: &str, _msg: &Message) {}

    /// The network in use refuses every relay the recipient reads (I2P-Only and clearnet inbox
    /// relays, say): the send fails at once, before `on_failed`, with this one-line reason.
    fn on_refused(&self, _chat_id: &str, _old_id: &str, _reason: &str) {}

    /// Why the send failed, in one line the user can act on: called right before `on_failed`.
    fn on_failed_reason(&self, _chat_id: &str, _old_id: &str, _reason: &str) {}

    /// Persist message to database. Default is no-op.
    /// Tauri implements this to call save_message + save_slim_chat.
    fn on_persist(&self, _chat_id: &str, _msg: &Message) {}

    /// Whether a DM is saved while still pending, so a quit mid-send leaves it to retry.
    fn keeps_pending(&self) -> bool { false }
}

/// No-op callback for headless/CLI/test use.
pub struct NoOpSendCallback;
impl SendCallback for NoOpSendCallback {}

// ============================================================================
// SendConfig — Per-call configuration
// ============================================================================

/// Configuration for a send operation.
pub struct SendConfig {
    /// Max gift-wrap send attempts (default: 1).
    pub max_send_attempts: u32,
    /// Delay between send retries (default: 5 seconds).
    pub retry_delay: std::time::Duration,
    /// Send copy to own inbox for recovery/sync (default: false).
    pub self_send: bool,
    /// Cancel token for file uploads — set to true to abort.
    pub cancel_token: Option<Arc<AtomicBool>>,
    /// Max Blossom upload retries per server (default: 3).
    pub upload_retries: u32,
    /// Delay between upload retries (default: 2 seconds).
    pub upload_retry_delay: std::time::Duration,
    /// NIP-40 self-destruct expiry (unix secs) to stamp on the outgoing rumor
    /// and mirror onto the outer wrap. None = permanent. Resolved per-chat by
    /// the caller (the "Self-Destruct Timer" setting).
    pub expiration: Option<u64>,
    /// A self-destruct LIFESPAN (secs) resolved at publish instead: a file send
    /// stamps `now + lifespan` once its upload is done, so a slow upload does not
    /// eat into the message's life. Takes precedence over `expiration` there.
    pub self_destruct_secs: Option<u64>,
    /// A bot's embeds and components, carried in the text message's `vc` tag.
    pub components: Option<crate::components::Wire>,
}

impl Default for SendConfig {
    fn default() -> Self {
        Self {
            max_send_attempts: 1,
            retry_delay: std::time::Duration::from_secs(5),
            self_send: false,
            cancel_token: None,
            upload_retries: 3,
            upload_retry_delay: std::time::Duration::from_secs(2),
            expiration: None,
            self_destruct_secs: None,
            components: None,
        }
    }
}

impl SendConfig {
    /// Preset for GUI clients (12 retries, self-send enabled).
    pub fn gui() -> Self {
        Self {
            max_send_attempts: 12,
            self_send: true,
            ..Default::default()
        }
    }

    /// Preset for headless/background mode (3 retries, self-send enabled).
    pub fn headless() -> Self {
        Self {
            max_send_attempts: 3,
            self_send: true,
            ..Default::default()
        }
    }
}

// ============================================================================
// SendResult
// ============================================================================

/// Result of sending a message.
#[derive(serde::Serialize, Clone, Debug)]
pub struct SendResult {
    /// The pending ID used while sending
    pub pending_id: String,
    /// The real event ID after successful send (None if failed)
    pub event_id: Option<String>,
    /// The chat ID (receiver npub for DMs)
    pub chat_id: String,
}

// ============================================================================
// Late-OK confirmation registry
// ============================================================================
//
// A relay's OK can outlive the per-attempt wait: slow links push the
// round-trip past nostr-sdk's OK timeout, and mobile handovers drop the
// socket after the EVENT frame was already delivered. The wrap is then
// on the relay while the sender believes it failed — the user re-sends
// and the recipient sees a double-post.
//
// Every wrap publish registers here before its first attempt. Hosts feed
// relay OKs back via `note_relay_ok` from their notification loop; an
// accepted OK counts as delivery no matter how late it arrives — it wakes
// the in-flight retry loop early, or rescues a message already marked
// Failed back to Sent.

struct WrapConfirm {
    wrap_id: EventId,
    chat_id: String,
    pending_id: String,
    /// Inner rumor id — the message's final id after finalization.
    rumor_event_id: String,
    rumor: UnsignedEvent,
    callback: Arc<dyn SendCallback>,
    self_send: bool,
    confirmed: AtomicBool,
    /// Claimed by whichever path (retry loop or note_relay_ok) performs
    /// the failed→sent rescue, so it happens exactly once.
    rescued: AtomicBool,
    /// Set once the retry loop has exited after marking the message
    /// failed — from then on `note_relay_ok` performs the rescue itself.
    loop_exited: AtomicBool,
    notify: tokio::sync::Notify,
    /// Weak: the entry lives in this session's own scoped map, so a strong
    /// reference would keep a swapped-out account alive forever.
    session: std::sync::Weak<crate::db::Session>,
    registered_at: web_time::Instant,
}

/// Entries carry this account's chat and message ids, so a late OK must only
/// ever rescue a message in the account that sent it.
struct WrapConfirms;

fn wrap_confirms() -> Arc<std::sync::Mutex<std::collections::HashMap<EventId, Arc<WrapConfirm>>>> {
    crate::db::current_session().scoped::<WrapConfirms, _>()
}

/// An OK this long after the last publish attempt is a ghost — drop the
/// entry rather than resurrect a message the user has moved past.
const WRAP_CONFIRM_TTL: std::time::Duration = std::time::Duration::from_secs(15 * 60);

fn register_wrap_confirm(entry: Arc<WrapConfirm>) {
    let owner = wrap_confirms();
    let mut map = owner.lock().unwrap();
    map.retain(|_, e| e.registered_at.elapsed() < WRAP_CONFIRM_TTL);
    map.insert(entry.wrap_id, entry);
}

fn remove_wrap_confirm(wrap_id: &EventId) {
    wrap_confirms().lock().unwrap().remove(wrap_id);
}

/// Feed a relay `OK` for an outbound event back into the send pipeline.
///
/// Hosts call this from their notification loop for every
/// `RelayMessage::Ok`. Ids that aren't in-flight wraps miss the registry
/// and return immediately.
pub fn note_relay_ok(event_id: &EventId, accepted: bool) {
    if !accepted {
        return;
    }
    let entry = {
        let owner = wrap_confirms();
        let map = owner.lock().unwrap();
        map.get(event_id).cloned()
    };
    let Some(entry) = entry else { return };
    entry.confirmed.store(true, Ordering::SeqCst);
    entry.notify.notify_one();
    if !entry.loop_exited.load(Ordering::SeqCst)
        || entry.rescued.swap(true, Ordering::SeqCst)
    {
        return;
    }
    if !entry.session.upgrade().is_some_and(|s| s.is_live()) {
        remove_wrap_confirm(&entry.wrap_id);
        return;
    }
    crate::db::spawn_bound(async move {
        rescue_failed_as_sent(&entry).await;
        remove_wrap_confirm(&entry.wrap_id);
    });
}

/// Our own rumor `rumor_id` has come back from a relay while its send is still in flight, as a
/// note to ourselves does before the relay's OK. That counts as the OK, and the send's own
/// pending message is the one that becomes it: the echo knows nothing of what the send holds.
pub(crate) fn settle_own_echo(rumor_id: &str) -> bool {
    let wrap_id = {
        let owner = wrap_confirms();
        let map = owner.lock().unwrap();
        map.values().find(|e| e.rumor_event_id == rumor_id).map(|e| e.wrap_id)
    };
    let Some(wrap_id) = wrap_id else { return false };
    note_relay_ok(&wrap_id, true);
    true
}

/// Flip an already-failed message back to Sent — a late relay OK proved
/// the wrap was delivered.
async fn rescue_failed_as_sent(entry: &WrapConfirm) {
    let finalized = {
        let mut state = STATE.lock().await;
        state.update_message(&entry.pending_id, |msg| {
            msg.set_failed(false);
        });
        state.finalize_pending_message(&entry.chat_id, &entry.pending_id, &entry.rumor_event_id)
    };
    let Some((_old_id, ref msg)) = finalized else { return };
    settle_pending(entry.callback.as_ref(), &entry.chat_id, &entry.pending_id, Some(msg)).await;
    crate::log_info!(
        "[Send] late relay OK confirmed wrap {} — message {} rescued to sent",
        entry.wrap_id,
        entry.rumor_event_id,
    );
    entry.callback.on_sent(&entry.chat_id, &entry.pending_id, msg);
    entry.callback.on_persist(&entry.chat_id, msg);
    if let Ok(Some(kept)) = crate::db::nip17_keys::get_resend_payload_by_pending(&entry.pending_id) {
        crate::wrap_outbox::owe(&kept.wrap_event, &kept.relay_urls, &[], Vec::new());
    }
    // A late OK proved delivery — drop the retained resend body.
    if let Some(rid) = entry.rumor.id {
        let _ = crate::db::nip17_keys::clear_resend_payload(&rid);
    }
    if entry.self_send {
        if let (Some(client), Some(my_pk)) = (nostr_client(), my_public_key()) {
            spawn_self_send(client, my_pk, entry.rumor.clone());
        }
    }
    crate::push::after_delivery(&entry.chat_id, &entry.rumor);
}

/// Fire-and-forget the self-send recovery copy + persist its wrap key.
fn spawn_self_send(client: Client, my_pk: PublicKey, rumor: UnsignedEvent) {
    let rid_for_self = rumor.id;
    crate::db::spawn_bound(async move {
        match crate::inbox_relays::send_gift_wrap_retained(
            &client, &my_pk, rumor, [],
        ).await {
            Ok(self_outcome) if !self_outcome.output.success.is_empty() => {
                if let Some(rid) = rid_for_self {
                    if let Err(e) = crate::db::nip17_keys::store_wrap_key(
                        &self_outcome.wrap_event_id,
                        &rid,
                        &my_pk,
                        crate::db::nip17_keys::WrapRole::SelfSend,
                        &self_outcome.wrap_secret,
                        &self_outcome.targeted_relays,
                    ) {
                        eprintln!("[NIP-17] failed to persist self-wrap key: {}", e);
                    }
                }
            }
            _ => {}
        }
    });
}

// ============================================================================
// Internal: retry gift-wrap send
// ============================================================================

/// Shared tail of send_dm / send_file_dm / send_rumor_dm:
/// gift-wrap → retry loop → finalize/fail → self-send.
///
/// The wrap is built ONCE and the identical event republished on every
/// attempt: a relay that already stored it answers the resend with
/// OK-true "duplicate", so a lost OK becomes a delivery confirmation on
/// the next attempt instead of an unconfirmed extra copy. The wrap's
/// ephemeral key is persisted via `db::nip17_keys::store_wrap_key`
/// BEFORE the first publish — a wrap can land without us ever seeing
/// the OK, and the user must still be able to NIP-09 it later.
#[allow(clippy::too_many_arguments)]
async fn retry_send_gift_wrap(
    client: &Client,
    receiver: &PublicKey,
    receiver_npub: &str,
    pending_id: &str,
    rumor: UnsignedEvent,
    event_id: &str,
    config: &SendConfig,
    callback: Arc<dyn SendCallback>,
    // Manual retry injects the retained wrap so the EXACT same event
    // republishes (relay dedups the duplicate). `None` = a fresh send that
    // builds + retains the wrap in-loop.
    prebuilt: Option<crate::inbox_relays::BuiltGiftWrap>,
) -> Result<SendResult, String> {
    let my_pk = my_public_key().ok_or("Public key not set")?;
    let inner_rumor_id = rumor.id;

    // A resend already holds a persisted wrap key + retained body — don't
    // re-store either (that would reset the row's clock and re-stash bytes).
    let is_resend = prebuilt.is_some();
    // Built lazily in-loop so transient signer failures (NIP-46 bunker
    // round-trips) still get the full retry schedule; a resend seeds it.
    let mut built: Option<crate::inbox_relays::BuiltGiftWrap> = prebuilt;
    // Targets resolve once (again only after a lookup the network kept blind); transient
    // inbox connections live across the whole retry window rather than reconnecting per attempt.
    let mut targets: Option<crate::inbox_relays::GiftWrapTargets> = None;
    let mut confirm: Option<Arc<WrapConfirm>> = None;
    let mut last_error: Option<String> = None;
    // Why the last attempt had nowhere to publish: the lookup couldn't reach their relays.
    let mut unknown: Option<String> = None;
    let mut keys_stored = is_resend;
    // A cached inbox list is checked again at most once per send, after its relays all refused.
    let mut rechecked = false;

    let max_attempts = config.max_send_attempts.max(1);

    // Too large is final: no retry makes a relay take it.
    if let Err(why) = crate::event_size::check_rumor(&rumor) {
        fail_pending(&callback, receiver_npub, pending_id, &why).await;
        return Err(why);
    }

    // A network still starting is waited for once (as long as the retries would have taken, at
    // least its ready budget), so the inbox lookup can reach the relays that list it; one that
    // stays down fails the send with its reason.
    if crate::transport::blocked_reason().is_some() {
        let retries = config.retry_delay.saturating_mul(max_attempts.saturating_sub(1));
        let budget = crate::transport::budget(crate::transport::Op::ReadyWait, std::time::Duration::ZERO).max(retries);
        if let Err(why) = crate::transport::wait_ready(budget).await {
            fail_pending(&callback, receiver_npub, pending_id, &why).await;
            return Err(why);
        }
    }

    for attempt in 0..max_attempts {
        if built.is_none() {
            // Mirror any NIP-40 expiry from the rumor onto the outer wrap so
            // relays drop the gift-wrap on schedule (the inner tag is encrypted).
            let wrap_extra: Vec<Tag> = rumor.tags.iter()
                .find(|t| t.as_slice().first().map(|k| k.as_str() == "expiration").unwrap_or(false))
                .cloned()
                .into_iter()
                .collect();
            match crate::inbox_relays::build_gift_wrap_retained(
                client, receiver, rumor.clone(), wrap_extra,
            ).await {
                Ok(b) => built = Some(b),
                Err(e) => {
                    crate::log_warn!(
                        "[Send] attempt {}/{} — building gift-wrap failed: {}",
                        attempt + 1, max_attempts, e,
                    );
                    if !e.worth_repeating() {
                        let why = e.to_string();
                        fail_pending(&callback, receiver_npub, pending_id, &why).await;
                        return Err(why);
                    }
                    last_error = Some(e.to_string());
                    if attempt + 1 < max_attempts {
                        crate::rt::time::sleep(config.retry_delay).await;
                    }
                    continue;
                }
            }
        }
        let wrap = built.as_ref().unwrap();

        if confirm.is_none() {
            let entry = Arc::new(WrapConfirm {
                wrap_id: wrap.event.id,
                chat_id: receiver_npub.to_string(),
                pending_id: pending_id.to_string(),
                rumor_event_id: event_id.to_string(),
                rumor: rumor.clone(),
                callback: callback.clone(),
                self_send: config.self_send,
                confirmed: AtomicBool::new(false),
                rescued: AtomicBool::new(false),
                loop_exited: AtomicBool::new(false),
                notify: tokio::sync::Notify::new(),
                session: std::sync::Arc::downgrade(&crate::db::current_session()),
                registered_at: web_time::Instant::now(),
            });
            register_wrap_confirm(entry.clone());
            confirm = Some(entry);
        }
        let confirm_ref = confirm.as_ref().unwrap();

        if let Some(t) = targets.as_ref().filter(|t| t.unknown.is_none()) {
            crate::inbox_relays::reconnect_gift_wrap_targets(t).await;
        } else {
            let t = crate::inbox_relays::resolve_gift_wrap_targets(client, receiver).await;
            // A cached list the network refuses may be out of date: ask once before failing.
            if t.refused.is_some() && t.from_cache && !rechecked {
                rechecked = true;
                if crate::inbox_relays::recheck_after_failure(client, receiver, &t.inbox_tried).await {
                    continue;
                }
            }
            // No retry changes a policy refusal: fail now, and say why.
            if let Some(why) = t.refused.clone() {
                remove_wrap_confirm(&confirm_ref.wrap_id);
                callback.on_refused(receiver_npub, pending_id, &why);
                fail_pending(&callback, receiver_npub, pending_id, &why).await;
                return Err(why);
            }
            // Unknown is not absent: nothing is published this attempt, and the next looks again
            // rather than landing on our own relays.
            if let Some(why) = t.unknown.clone() {
                crate::log_warn!("[Send] attempt {}/{} — inbox lookup out of reach: {}", attempt + 1, max_attempts, why);
                unknown = Some(why);
                targets = None;
                if attempt + 1 < max_attempts {
                    crate::rt::time::sleep(config.retry_delay).await;
                }
                continue;
            }
            unknown = None;
            // First send only: persist the wrap key (NIP-09 delete) AND retain
            // the exact wrap event + rumor (byte-identical resend on manual
            // retry). A resend already holds both.
            if !keys_stored {
                keys_stored = true;
                if let Some(rid) = inner_rumor_id {
                    if let Err(e) = crate::db::nip17_keys::store_wrap_key(
                        &wrap.event.id,
                        &rid,
                        receiver,
                        crate::db::nip17_keys::WrapRole::Recipient,
                        &wrap.secret,
                        &t.targeted_relays,
                    ) {
                        eprintln!("[NIP-17] failed to persist wrap key: {}", e);
                    }
                    if let Err(e) = crate::db::nip17_keys::stash_resend_payload(
                        &wrap.event.id, pending_id, &wrap.event, &rumor,
                    ) {
                        eprintln!("[NIP-17] failed to retain resend payload: {}", e);
                    }
                }
            }
            // A resend, or targets swapped after a re-check: a later delete must reach these too.
            if keys_stored && (is_resend || rechecked) {
                if let Err(e) = crate::db::nip17_keys::add_wrap_relays(&wrap.event.id, &t.targeted_relays) {
                    eprintln!("[NIP-17] failed to note the new wrap relays: {}", e);
                }
            }
            targets = Some(t);
        }
        let targets_ref = targets.as_ref().unwrap();
        let from_cache = targets_ref.from_cache;
        let inbox_tried = targets_ref.inbox_tried.clone();

        match crate::inbox_relays::publish_gift_wrap_to_targets(
            client, targets_ref, &wrap.event,
        ).await {
            Ok(output) if !output.success.is_empty() => {
                return Ok(finalize_gift_wrap_sent(
                    client, my_pk, receiver_npub, pending_id, event_id,
                    &rumor, config, &callback, confirm_ref, targets_ref,
                ).await);
            }
            Ok(output) => {
                // The publish round-trip ran but no targeted relay confirmed
                // (auth required, kind filter, rate-limit, timed-out OK,
                // etc.). Surface the per-relay failure reasons so the user
                // can see WHY their DMs aren't being accepted.
                let failures: Vec<String> = output.failed.iter()
                    .map(|(url, err)| format!("{}: {}", url, err))
                    .collect();
                crate::log_warn!(
                    "[Send] attempt {}/{} — 0 of {} relays accepted (targeted: {}). Per-relay errors: {}",
                    attempt + 1,
                    max_attempts,
                    targets_ref.targeted_relays.len(),
                    targets_ref.targeted_relays.join(", "),
                    if failures.is_empty() {
                        "(none reported — likely all timed out before responding)".to_string()
                    } else {
                        failures.join(" | ")
                    },
                );
                last_error = None;
            }
            Err(e) => {
                crate::log_warn!(
                    "[Send] attempt {}/{} — publish errored: {}",
                    attempt + 1, max_attempts, e,
                );
                last_error = Some(e);
            }
        }

        // A late OK for an earlier attempt may have arrived while this one
        // was publishing.
        if confirm_ref.confirmed.load(Ordering::SeqCst) {
            crate::wrap_outbox::owe(&wrap.event, &targets_ref.targeted_relays, &[], Vec::new());
            return Ok(finalize_gift_wrap_sent(
                client, my_pk, receiver_npub, pending_id, event_id,
                &rumor, config, &callback, confirm_ref, targets_ref,
            ).await);
        }

        // Every relay refused a list the cache served, which may be out of date: ask again, and
        // if it changed, the next attempt goes to the new one at once.
        if from_cache && !rechecked && attempt + 1 < max_attempts {
            rechecked = true;
            if crate::inbox_relays::recheck_after_failure(client, receiver, &inbox_tried).await {
                crate::log_info!("[Send] {}'s inbox relays changed; sending to the new ones", receiver_npub);
                if let Some(old) = targets.take() {
                    crate::inbox_relays::teardown_gift_wrap_targets(client, &old).await;
                }
                continue;
            }
        }

        if attempt + 1 < max_attempts {
            // Sleep out the retry delay, waking instantly on a late OK
            // (notify_one stores a permit, so an OK landing before this
            // line still wakes us).
            let _ = crate::rt::time::timeout(
                config.retry_delay,
                confirm_ref.notify.notified(),
            ).await;
            if confirm_ref.confirmed.load(Ordering::SeqCst) {
                crate::wrap_outbox::owe(&wrap.event, &targets_ref.targeted_relays, &[], Vec::new());
                return Ok(finalize_gift_wrap_sent(
                    client, my_pk, receiver_npub, pending_id, event_id,
                    &rumor, config, &callback, confirm_ref, targets_ref,
                ).await);
            }
        }
    }

    // No OK is no proof it didn't land: a relay seen holding the wrap is proof it did.
    if let (Some(wrap), Some(t), Some(entry)) = (built.as_ref(), targets.as_ref(), confirm.as_ref()) {
        if wrap_on_relays(client, &wrap.event, receiver, t).await {
            crate::wrap_outbox::owe(&wrap.event, &t.targeted_relays, &[], Vec::new());
            return Ok(finalize_gift_wrap_sent(
                client, my_pk, receiver_npub, pending_id, event_id,
                &rumor, config, &callback, entry, t,
            ).await);
        }
    }

    // Exhausted every attempt with no OK observed. Mark failed, but leave
    // the confirmation entry armed: a straggler OK can still rescue this
    // message to Sent (see note_relay_ok).
    if let Some(t) = targets.as_ref() {
        crate::inbox_relays::teardown_gift_wrap_targets(client, t).await;
    }
    let why = crate::transport::blocked_reason()
        .or_else(|| unknown.clone())
        .or_else(|| built.is_none().then(|| last_error.clone()).flatten())
        .unwrap_or_else(|| "No relay accepted the message.".to_string());
    fail_pending(&callback, receiver_npub, pending_id, &why).await;
    if let Some(entry) = confirm.as_ref() {
        entry.loop_exited.store(true, Ordering::SeqCst);
        // An OK that landed between the last attempt and loop_exited going
        // up would see loop_exited=false and skip its rescue — catch it here.
        if entry.confirmed.load(Ordering::SeqCst)
            && !entry.rescued.swap(true, Ordering::SeqCst)
        {
            rescue_failed_as_sent(entry).await;
            remove_wrap_confirm(&entry.wrap_id);
            return Ok(SendResult {
                pending_id: pending_id.to_string(),
                event_id: Some(event_id.to_string()),
                chat_id: receiver_npub.to_string(),
            });
        }
    }
    match last_error {
        Some(e) => Err(format!("Failed to send DM after {} attempts: {}", max_attempts, e)),
        None => Err(format!(
            "Failed to send DM after {} attempts (no relays accepted the gift-wrap)",
            max_attempts
        )),
    }
}

/// Whether any targeted relay holds `wrap`. One that serves gift wraps only to their
/// recipient can't say, so silence here is no verdict.
async fn wrap_on_relays(
    client: &Client,
    wrap: &Event,
    receiver: &PublicKey,
    targets: &crate::inbox_relays::GiftWrapTargets,
) -> bool {
    use futures_util::stream::{FuturesUnordered, StreamExt};
    let filter = Filter::new().id(wrap.id).kind(Kind::GiftWrap).pubkey(*receiver);
    let budget = crate::relay_request_timeout(std::time::Duration::from_secs(8));
    let mut checks: FuturesUnordered<_> = targets
        .resolved
        .iter()
        .map(|(url, _)| crate::community::transport::fetch_relay_eose_filters(client, url.as_str(), vec![filter.clone()], budget))
        .collect();
    while let Some(found) = checks.next().await {
        if found.is_ok_and(|events| events.iter().any(|e| e.id == wrap.id)) {
            return true;
        }
    }
    false
}

/// Pending rows this process saved: their sends are still running, whoever is logged in now.
static SENDING: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<String>>> = std::sync::LazyLock::new(Default::default);

/// Marks a row saved while pending; its value is the time the message is signed with.
fn unsent_key(pending_id: &str) -> String {
    format!("unsent:{pending_id}")
}

/// The rumor a Channel send was signed as, which its row may not be filed under yet.
fn unsent_rumor_key(channel: &str, at_ms: u64) -> String {
    format!("unsent_rumor:{channel}:{at_ms}")
}

/// Records a Channel send's rumor for [`recover_unsent`], when a pending row waits on it.
pub(crate) fn link_rumor(channel: &str, at_ms: u64, rumor_id: &str) {
    let key = unsent_rumor_key(channel, at_ms);
    if SENDING.lock().unwrap_or_else(|e| e.into_inner()).contains(&key) {
        let _ = crate::db::set_sql_setting(key, rumor_id.to_string());
    }
}

fn expect_rumor(chat_id: &str, at_ms: u64) {
    if !chat_id.starts_with("npub1") {
        SENDING.lock().unwrap_or_else(|e| e.into_inner()).insert(unsent_rumor_key(chat_id, at_ms));
    }
}

/// Saves a pending message before anything is published.
pub async fn keep_pending(callback: &dyn SendCallback, chat_id: &str, msg: &Message) {
    if !callback.keeps_pending() {
        return;
    }
    SENDING.lock().unwrap_or_else(|e| e.into_inner()).insert(msg.id.clone());
    expect_rumor(chat_id, msg.at);
    let saved = match crate::db::events::save_message(chat_id, msg).await {
        Ok(()) => crate::db::set_sql_setting(unsent_key(&msg.id), msg.at.to_string()),
        Err(e) => Err(e),
    };
    if let Err(e) = saved {
        crate::log_warn!("[Send] failed to keep the pending message: {}", e);
    }
}

/// For a Channel message signed later than its row is dated (its files upload first).
pub fn publishing_at(callback: &dyn SendCallback, chat_id: &str, pending_id: &str, at_ms: u64) {
    if callback.keeps_pending() {
        expect_rumor(chat_id, at_ms);
        let _ = crate::db::set_sql_setting(unsent_key(pending_id), at_ms.to_string());
    }
}

/// Saves what a pending row became, then drops the row if that has another id: a quit between
/// leaves both, which [`recover_unsent`] tells apart, never neither.
pub async fn settle_pending(callback: &dyn SendCallback, chat_id: &str, pending_id: &str, settled: Option<&Message>) {
    if !callback.keeps_pending() {
        return;
    }
    if let Some(msg) = settled {
        if let Err(e) = crate::db::events::save_message(chat_id, msg).await {
            crate::log_warn!("[Send] failed to save the sent message: {}", e);
            return;
        }
    }
    if pending_id.starts_with("pending-") && settled.is_none_or(|m| m.id != pending_id) {
        let _ = crate::db::events::delete_event(pending_id).await;
    }
    forget_pending(chat_id, pending_id);
}

/// The row is settled or gone: nothing to recover.
pub fn forget_pending(chat_id: &str, pending_id: &str) {
    let key = unsent_key(pending_id);
    if let Ok(Some(at_ms)) = crate::db::get_sql_setting(key.clone()) {
        if let Ok(at_ms) = at_ms.parse() {
            let _ = crate::db::remove_setting(&unsent_rumor_key(chat_id, at_ms));
        }
        let _ = crate::db::remove_setting(&key);
    }
}

/// Turns sends an earlier run never finished into failed messages, to be retried: call before
/// the chats load. One that did go out before the quit is only dropped.
pub async fn recover_unsent() -> Result<(), String> {
    let ids: Vec<String> = {
        let conn = crate::db::get_db_connection_guard_static()?;
        let mut stmt = conn
            .prepare("SELECT substr(key, 8) FROM settings WHERE key >= 'unsent:' AND key < 'unsent;'")
            .map_err(|e| format!("Failed to look for unsent messages: {}", e))?; // i18n-exempt: developer error
        let rows = stmt.query_map([], |row| row.get(0)).map_err(|e| format!("Failed to look for unsent messages: {}", e))?; // i18n-exempt: developer error
        rows.filter_map(Result::ok).collect()
    };
    for id in ids {
        if SENDING.lock().unwrap_or_else(|e| e.into_inner()).contains(&id) {
            continue;
        }
        match crate::db::events::get_message_by_id(&id).await? {
            Some((chat_id, msg)) if msg.pending && msg.mine => {
                recover_one(&chat_id, msg).await?;
                forget_pending(&chat_id, &id);
            }
            Some((chat_id, _)) => forget_pending(&chat_id, &id),
            None => {
                let _ = crate::db::remove_setting(&unsent_key(&id));
            }
        }
    }
    Ok(())
}

async fn recover_one(chat_id: &str, mut msg: Message) -> Result<(), String> {
    let id = msg.id.clone();
    (msg.pending, msg.failed) = (false, true);
    if chat_id.starts_with("npub1") {
        let sent = crate::db::nip17_keys::get_resend_payload_by_pending(&id)?
            .and_then(|kept| kept.rumor.id)
            .is_some_and(|rumor| crate::db::events::event_exists(&rumor.to_hex()).unwrap_or(false));
        if sent {
            #[cfg(not(target_arch = "wasm32"))]
            msg.attachments.iter().for_each(discard_retry_copy);
            return crate::db::events::delete_event(&id).await;
        }
    } else {
        let at_ms = crate::db::get_sql_setting(unsent_key(&id))?.and_then(|v| v.parse().ok()).unwrap_or(msg.at);
        if let Some(rumor) = crate::db::get_sql_setting(unsent_rumor_key(chat_id, at_ms))? {
            if !crate::community::v2::service::is_unconfirmed(&rumor) {
                // A relay took it: it shows as sent, or comes back from there.
                #[cfg(not(target_arch = "wasm32"))]
                msg.attachments.iter().for_each(discard_retry_copy);
                if id != rumor {
                    return crate::db::events::delete_event(&id).await;
                }
                msg.failed = false;
            } else if id != rumor {
                // It goes on as the message it was signed as, so nothing posts twice.
                if !crate::db::events::event_exists(&rumor)? {
                    msg.id = rumor;
                    crate::db::events::save_message(chat_id, &msg).await?;
                }
                return crate::db::events::delete_event(&id).await;
            }
        }
    }
    crate::db::events::save_message(chat_id, &msg).await
}

/// Success epilogue shared by every confirmed path in the retry loop:
/// finalize the pending message, notify, persist, fire the self-send.
#[allow(clippy::too_many_arguments)]
async fn finalize_gift_wrap_sent(
    client: &Client,
    my_pk: PublicKey,
    receiver_npub: &str,
    pending_id: &str,
    event_id: &str,
    rumor: &UnsignedEvent,
    config: &SendConfig,
    callback: &Arc<dyn SendCallback>,
    confirm: &Arc<WrapConfirm>,
    targets: &crate::inbox_relays::GiftWrapTargets,
) -> SendResult {
    crate::inbox_relays::teardown_gift_wrap_targets(client, targets).await;

    let finalized = {
        let mut state = STATE.lock().await;
        state.finalize_pending_message(receiver_npub, pending_id, event_id)
    };
    // Only now: until the message holds its real id, an echo of it must still find the send.
    remove_wrap_confirm(&confirm.wrap_id);
    settle_pending(callback.as_ref(), receiver_npub, pending_id, finalized.as_ref().map(|(_, m)| m)).await;
    if let Some((_old_id, ref finalized_msg)) = finalized {
        callback.on_sent(receiver_npub, pending_id, finalized_msg);
        callback.on_persist(receiver_npub, finalized_msg);
    }

    // Delivery confirmed — drop the retained resend body (the key row stays for
    // NIP-09). Steady-state, only genuinely-unsent messages carry a body.
    if let Some(rid) = rumor.id {
        let _ = crate::db::nip17_keys::clear_resend_payload(&rid);
    }

    if config.self_send {
        spawn_self_send(client.clone(), my_pk, rumor.clone());
    }
    crate::push::after_delivery(receiver_npub, rumor);

    SendResult {
        pending_id: pending_id.to_string(),
        event_id: Some(event_id.to_string()),
        chat_id: receiver_npub.to_string(),
    }
}

// ============================================================================
// send_dm — Text DMs
// ============================================================================

/// Send a NIP-17 gift-wrapped text DM.
///
/// Flow: pending msg → callback.on_pending → build Kind 14 rumor →
/// gift-wrap with retry → finalize → callback.on_sent → optional self-send.
/// Our pending message into its chat. A send answers a DM request, so the pictures and
/// wallpaper held while it waited come down now.
pub async fn add_pending(receiver_npub: &str, msg: &Message) {
    let answered = {
        let mut state = STATE.lock().await;
        let unanswered = crate::requests::shielded() && state.dm_unanswered(receiver_npub);
        state.add_message_to_participant(receiver_npub, msg);
        unanswered
    };
    if answered {
        let npub = receiver_npub.to_string();
        crate::db::spawn_bound(async move {
            crate::wallpaper::release_held(&npub).await;
            crate::dm_shared::release_held(&npub).await;
        });
        crate::profile::sync::queue_profile_sync(receiver_npub.to_string(), crate::profile::sync::SyncPriority::Critical, true);
    }
}

pub async fn send_dm(
    receiver_npub: &str,
    content: &str,
    reply_to: Option<&str>,
    config: &SendConfig,
    callback: Arc<dyn SendCallback>,
) -> Result<SendResult, String> {
    let client = nostr_client().ok_or("Not logged in")?;
    let my_pk = my_public_key().ok_or("Public key not set")?;

    // device-clock: a local id, never compared with a time.
    let pending_id = format!("pending-{}", web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap().as_nanos());
    // Stamped by the corrected clock, so a fast device never dates a message ahead of everyone.
    let now = std::time::Duration::from_millis(crate::clock::now_ms());

    let receiver = PublicKey::from_bech32(receiver_npub)
        .map_err(|e| format!("Invalid npub: {}", e))?;

    let (plain, text_spans) = crate::text_spans::extract_own(content);
    let content = plain.as_str();

    // NIP-30: resolve any `:shortcode:` in the outbound text against the
    // user's subscribed packs so the rumor carries `["emoji", ...]` tags.
    // Recipients without the pack subscribed still render correctly, and
    // our own-view echo populates `emoji_tags` for the renderer.
    let emoji_tags = crate::emoji_packs::resolve_outbound_emoji_tags(content);

    // The chat's timer holds for every client, whether or not its caller resolved it.
    let expiration = config.expiration.or_else(|| crate::self_destruct::resolve_send_expiry(receiver_npub));

    // Build pending message and add to state
    let mut msg = Message {
        id: pending_id.clone(),
        content: content.to_string(),
        replied_to: reply_to.unwrap_or("").to_string(),
        at: now.as_millis() as u64,
        pending: true,
        mine: true,
        npub: my_pk.to_bech32().ok(),
        emoji_tags: emoji_tags.clone(),
        text_spans: text_spans.clone(),
        expiration,
        components: config.components.clone(),
        ..Default::default()
    };
    // The quote rides the message itself: the parent may be nowhere in the UI's memory.
    let _ = crate::db::events::populate_reply_context(&mut msg).await;

    add_pending(receiver_npub, &msg).await;

    callback.on_pending(receiver_npub, &msg);
    keep_pending(callback.as_ref(), receiver_npub, &msg).await;

    // Build the rumor
    let milliseconds = now.as_millis() % 1000;
    // NIP-17 rumor: kind 14 + recipient p-tag (upstream's `make_rumor` is private).
    let mut rumor = EventBuilder::new(Kind::PrivateDirectMessage, content)
        .custom_created_at(Timestamp::from_secs(now.as_secs()))
        .tag(Tag::public_key(receiver));

    if let Some(reply_id) = reply_to {
        if !reply_id.is_empty() {
            rumor = rumor.tag(Tag::custom(
                "e",
                [reply_id.to_string(), String::new(), "reply".to_string()],
            ));
        }
    }

    let mut rumor = rumor.tag(Tag::custom("ms", [milliseconds.to_string()]));
    for et in &emoji_tags {
        rumor = rumor.tag(Tag::custom(
            "emoji",
            [et.shortcode.clone(), et.url.clone()],
        ));
    }
    rumor = rumor.tags(crate::text_spans::to_nostr_tags(&text_spans));
    if let Some(wire) = &config.components {
        rumor = rumor.tag(wire.nostr_tag());
    }
    // NIP-40 self-destruct: stamp the rumor so compliant receivers honor the
    // expiry; retry_send_gift_wrap mirrors it onto the outer wrap for relays.
    if let Some(exp) = expiration {
        rumor = rumor.tag(Tag::expiration(Timestamp::from_secs(exp)));
    }
    let built_rumor = rumor.finalize_unsigned_with_id(my_pk);
    let event_id = built_rumor.id.ok_or("Rumor has no id")?.to_hex();

    // Send via gift-wrap with retry
    retry_send_gift_wrap(
        &client, &receiver, receiver_npub, &pending_id,
        built_rumor, &event_id, config, callback, None,
    ).await
}

// ============================================================================
// send_rumor_dm — Pre-built rumor (custom events)
// ============================================================================

/// Send a pre-built rumor via NIP-17 gift-wrap.
///
/// Used when the caller has already built the rumor. Skips encryption/upload.
pub async fn send_rumor_dm(
    receiver_npub: &str,
    pending_id: &str,
    rumor: UnsignedEvent,
    config: &SendConfig,
    callback: Arc<dyn SendCallback>,
) -> Result<SendResult, String> {
    let client = nostr_client().ok_or("Not logged in")?;

    let receiver = PublicKey::from_bech32(receiver_npub)
        .map_err(|e| format!("Invalid npub: {}", e))?;

    let event_id = rumor.id.ok_or("Rumor has no id")?.to_hex();

    retry_send_gift_wrap(
        &client, &receiver, receiver_npub, pending_id,
        rumor, &event_id, config, callback, None,
    ).await
}

/// Manually retry a failed DM by republishing the EXACT retained recipient
/// wrap. Same outer event id → relays no-op the duplicate, so a first send
/// that silently landed can never double-post, regardless of the recipient's
/// client.
///
/// `Ok(true)`  — a retained wrap was found and the resend went through the
///               normal retry loop (message ends sent, or red again ready to
///               retry). The caller must NOT fall back.
/// `Ok(false)` — nothing retained (old/pruned message, or the first send
///               failed before a wrap was ever built, e.g. an upload error).
///               The caller falls back to a fresh send — safe, since no wrap
///               reached a relay in that case.
pub async fn resend_failed_dm(
    receiver_npub: &str,
    failed_msg_id: &str,
    config: &SendConfig,
    callback: Arc<dyn SendCallback>,
) -> Result<bool, String> {
    // Guard the read→flip→republish against a mid-tap account swap: the payload
    // is this account's; a swap before the STATE flip must abort (returning
    // "handled" so the caller never falls back to a fresh send in the WRONG
    // account). retry_send_gift_wrap re-guards its own STATE/DB writes.
    let payload = match crate::db::nip17_keys::get_resend_payload_by_pending(failed_msg_id)? {
        Some(p) => p,
        None => return Ok(false),
    };
    let client = nostr_client().ok_or("Not logged in")?;
    let receiver = PublicKey::from_bech32(receiver_npub)
        .map_err(|e| format!("Invalid npub: {}", e))?;

    // A message from an earlier run may only be on disk, and finalizing needs it in memory.
    if STATE.lock().await.find_message(failed_msg_id).is_none() {
        if let Ok(Some((_, msg))) = crate::db::events::get_message_by_id(failed_msg_id).await {
            STATE.lock().await.add_message_to_participant(receiver_npub, &msg);
        }
    }

    // Flip the red row back to "sending"; the retry loop's own fail/finalize
    // path returns it to red or promotes it to sent.
    let repending = {
        let mut state = STATE.lock().await;
        state.update_message(failed_msg_id, |msg| {
            msg.set_failed(false);
            msg.set_pending(true);
        })
    };
    if let Some((_chat_id, ref msg)) = repending {
        callback.on_pending(receiver_npub, msg);
    }

    let event_id = payload.rumor.id.ok_or("Retained rumor has no id")?.to_hex();
    let built = crate::inbox_relays::BuiltGiftWrap {
        event: payload.wrap_event,
        secret: payload.secret,
    };
    // Inject the retained wrap: the loop republishes these exact bytes.
    if let Err(e) = retry_send_gift_wrap(
        &client, &receiver, receiver_npub, failed_msg_id,
        payload.rumor, &event_id, config, callback, Some(built),
    )
    .await
    {
        // The resend was attempted — the loop already marked the row red again.
        // Still "handled": the caller must not fall back to a fresh wrap, or the
        // retained wrap that may yet be sitting on a relay would double-post.
        crate::log_warn!("[Send] idempotent resend of {} did not land: {}", failed_msg_id, e);
    }
    Ok(true)
}

// ============================================================================
// send_file_dm — File Attachment DMs
// ============================================================================

/// Send a NIP-17 gift-wrapped file attachment DM.
///
/// Flow: hash → save locally → pending → encrypt → upload → build Kind 15 rumor → gift-wrap + send.
#[allow(clippy::too_many_arguments)]
pub async fn send_file_dm(
    receiver_npub: &str,
    file_bytes: Arc<Vec<u8>>,
    filename: &str,
    extension: &str,
    content: Option<&str>,
    reply_to: Option<&str>,
    config: &SendConfig,
    callback: Arc<dyn SendCallback>,
) -> Result<SendResult, String> {
    send_file_dm_with_meta(receiver_npub, file_bytes, filename, extension, None, content, reply_to, config, callback).await
}

/// [`send_file_dm`] for a caller that already holds the image's preview metadata,
/// sparing a second full decode before the bubble can appear. `None` derives it.
#[allow(clippy::too_many_arguments)]
pub async fn send_file_dm_with_meta(
    receiver_npub: &str,
    file_bytes: Arc<Vec<u8>>,
    filename: &str,
    extension: &str,
    img_meta: Option<crate::types::ImageMetadata>,
    content: Option<&str>,
    reply_to: Option<&str>,
    config: &SendConfig,
    callback: Arc<dyn SendCallback>,
) -> Result<SendResult, String> {
    send_file_dm_from(receiver_npub, FileSource::Bytes(file_bytes), filename, extension, img_meta, content, reply_to, config, callback).await
}

/// Where an outgoing file's bytes come from.
pub enum FileSource {
    /// In memory: images the caller has already processed, pasted bytes.
    Bytes(Arc<Vec<u8>>),
    /// On disk, read a chunk at a time: a file of any size costs one chunk of memory.
    /// Its preview metadata is the caller's to give; nothing here decodes it.
    Path(std::path::PathBuf),
    /// A copy this app already saved in the download folder (a failed send's, retried):
    /// sent from where it is, since copying it again would only leave a duplicate.
    Saved(std::path::PathBuf),
    /// Our own ciphertext of an upload that failed, kept to go again as it is: the same blob,
    /// under the key and nonce it was sealed with.
    Sealed { path: std::path::PathBuf, hash: String, key: String, nonce: String, blob_sha256: String, stream: Option<String> },
}

/// Removes a file when dropped: the ciphertext of an upload that ended either way.
pub struct TempFile(std::path::PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

impl TempFile {
    /// Keep the file after all: a failed upload's ciphertext, for its retry.
    pub fn keep(self) -> std::path::PathBuf {
        let path = self.0.clone();
        std::mem::forget(self);
        path
    }
}

/// Where a send's ciphertext waits for its upload, and a failed one for its retry.
#[cfg(not(target_arch = "wasm32"))]
fn outgoing_dir() -> std::path::PathBuf {
    crate::db::current_account_dir().map(|d| d.join("outgoing")).unwrap_or_else(|_| std::env::temp_dir())
}

tokio::task_local! {
    static OFF_DISK: ();
}

struct OffDisk;

/// Files sent off disk this session, by plaintext hash: a retry of one stays off disk too.
fn off_disk_files() -> Arc<std::sync::Mutex<std::collections::HashSet<String>>> {
    crate::db::current_session().scoped::<OffDisk, _>()
}

/// Run a send whose files must leave no copy behind, as a private paste does. One cut off by the
/// app closing has nothing to retry from.
pub async fn off_disk<F: std::future::Future>(send: F) -> F::Output {
    OFF_DISK.scope((), send).await
}

#[cfg(not(target_arch = "wasm32"))]
fn may_keep(hash: &str) -> bool {
    let files = off_disk_files();
    let mut files = files.lock().unwrap_or_else(|e| e.into_inner());
    if OFF_DISK.try_with(|_| ()).is_ok() {
        files.insert(hash.to_string());
    }
    !files.contains(hash)
}

/// The ciphertext goes to disk before its first byte goes up, so an app closed mid-send can still
/// retry. Named whole or not at all.
#[cfg(not(target_arch = "wasm32"))]
async fn hold_while_sending(path: std::path::PathBuf, sealed: Arc<Vec<u8>>) -> Option<TempFile> {
    crate::rt::spawn_blocking(move || {
        std::fs::create_dir_all(path.parent()?).ok()?;
        let part = path.with_extension("part");
        let _part = TempFile(part.clone());
        std::fs::write(&part, &**sealed).and_then(|()| std::fs::rename(&part, &path))
            .inspect_err(|e| crate::log_warn!("[Send] nothing to retry from if interrupted: {e}"))
            .ok()?;
        Some(TempFile(path))
    })
    .await
    .ok()
    .flatten()
}

/// Keep a failed upload's ciphertext for its retry.
#[cfg(not(target_arch = "wasm32"))]
pub fn keep_for_retry(held: Option<TempFile>, hash: &str, key: &str, nonce: &str, mime: &str) {
    let Some(held) = held else { return };
    crate::media::pending::sealed(crate::simd::hex::hex_to_bytes_32(hash), held.keep(), key, nonce, mime);
}

/// What a failed send of `att` can go again from, best first: the sender's own file, the
/// bytes this account still holds, or the ciphertext its failed upload kept.
#[cfg(not(target_arch = "wasm32"))]
pub fn retry_source(att: &Attachment) -> Option<FileSource> {
    let hash = crate::simd::hex::hex_to_bytes_32_checked(&att.id)?;
    if let Some(path) = crate::media::pending::plain_path(&hash) {
        return Some(FileSource::Path(path));
    }
    if crate::media::ram::cache().contains(&hash) || crate::media::store::holds(&hash) {
        let src = crate::media::open(&hash)?;
        return crate::media::read_all(&*src).ok().map(|bytes| FileSource::Bytes(Arc::new(bytes)));
    }
    let prefix = format!("{}-", att.id);
    // The same file sent twice leaves copies under different keys, alike in name and size.
    std::fs::read_dir(outgoing_dir())
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix) && e.file_name().to_string_lossy().ends_with(".enc"))
        .filter(|e| e.metadata().is_ok_and(|m| m.len() == att.size))
        .find_map(|kept| {
            let seen = crypto::stream::verify_file(&kept.path(), &att.key, &att.nonce).ok()?;
            (seen.output_sha256 == att.id).then(|| FileSource::Sealed { path: kept.path(), hash: att.id.clone(), key: att.key.clone(), nonce: att.nonce.clone(), blob_sha256: seen.source_sha256, stream: att.stream.clone() })
        })
}

/// Give up on a failed send for good. Its uploads leave the media servers only once nothing
/// signed can still be read with them: no message was ever built, or its take-back is on a
/// relay. A message that failed here may have landed, or may land yet, and would point at them.
pub async fn abandon_failed_send(chat_id: &str, message_id: &str, attachments: &[Attachment]) {
    let in_community = matches!(crate::db::community::community_id_for_channel(chat_id), Ok(Some(_)));
    let unread = if in_community {
        crate::community::v2::service::discard_unconfirmed(chat_id, message_id).await
    } else {
        match crate::db::nip17_keys::get_resend_payload_by_pending(message_id) {
            Ok(None) => true,
            Ok(Some(wrapped)) => match (wrapped.rumor.id, PublicKey::from_bech32(chat_id)) {
                (Some(rumor_id), Ok(recipient)) => crate::deletion::take_back_failed_dm(&rumor_id, &recipient).await,
                _ => false,
            },
            Err(_) => false,
        }
    };
    if !unread {
        return;
    }
    let urls: Vec<String> = attachments.iter().flat_map(|a| a.all_urls().map(str::to_string)).collect();
    let urls = crate::db::attachments::urls_unreferenced_elsewhere(&urls, message_id).unwrap_or_default();
    if urls.is_empty() {
        return;
    }
    if let Ok(signer) = crate::signer::active_signer() {
        crate::blossom::delete_blobs_best_effort(signer, urls);
    }
}

/// Forget what a failed send of `att` kept to go again: its sealed copies and its bubble's source.
#[cfg(not(target_arch = "wasm32"))]
pub fn discard_retry_copy(att: &Attachment) {
    let Some(hash) = crate::simd::hex::hex_to_bytes_32_checked(&att.id) else { return };
    crate::media::pending::forget(&hash);
    let prefix = format!("{}-", att.id);
    if let Ok(entries) = std::fs::read_dir(outgoing_dir()) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(&prefix) && name.ends_with(".enc") {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

/// Ciphertext of uploads that never went again, once it's two weeks old, and plaintext working
/// copies a send left behind, once they're a day old.
#[cfg(not(target_arch = "wasm32"))]
pub fn sweep_outgoing() {
    let dir = outgoing_dir();
    sweep_older_than(&dir, std::time::Duration::from_secs(14 * 24 * 3600));
    sweep_older_than(&dir.join("work"), std::time::Duration::from_secs(24 * 3600));
}

#[cfg(not(target_arch = "wasm32"))]
fn sweep_older_than(dir: &std::path::Path, max_age: std::time::Duration) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age > max_age);
        if old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// An outgoing file laid out to stream, when it is long or large enough to be worth it.
pub struct LaidOut {
    pub source: FileSource,
    /// `Attachment::stream` for the message.
    pub stream: Option<String>,
    /// The laid-out working copy, gone when this drops.
    pub work: Option<TempFile>,
    /// The sender's own file, which the bubble plays meanwhile: the same picture and sound.
    pub shown: Option<std::path::PathBuf>,
}

/// Lays `source` out with a streaming index (`crate::streamable`): headers first, picture and
/// sound copied untouched. Anything it can't lay out goes as it is.
pub async fn lay_out(source: FileSource) -> LaidOut {
    let as_is = |source| LaidOut { source, stream: None, work: None, shown: None };
    match source {
        FileSource::Bytes(bytes) => {
            if (bytes.len() as u64) <= 1 << crate::streamable::MIN_CHUNK_LOG2 {
                return as_is(FileSource::Bytes(bytes));
            }
            let input = Arc::clone(&bytes);
            let done = crate::rt::spawn_blocking(move || {
                // Below the size threshold only long audio is laid out: most such bytes are pictures.
                let cap = if input.len() as u64 >= crate::streamable::THRESHOLD_BYTES { input.len() + (64 << 10) } else { 0 };
                let mut out = std::io::Cursor::new(Vec::with_capacity(cap));
                let r = crate::streamable::prepare(&mut std::io::Cursor::new(&input[..]), &mut out, &[]);
                r.map(|p| p.map(|p| (out.into_inner(), p)))
            })
            .await;
            match done {
                Ok(Ok(Some((laid, p)))) => LaidOut {
                    source: FileSource::Bytes(Arc::new(laid)),
                    stream: Some(crate::streamable::attachment_value(&p.stream, p.duration_ms)),
                    work: None,
                    shown: None,
                },
                Ok(Err(e)) => {
                    crate::log_warn!("[Stream] sent as it is: {e}");
                    as_is(FileSource::Bytes(bytes))
                }
                _ => as_is(FileSource::Bytes(bytes)),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        FileSource::Path(path) => lay_out_file(path, FileSource::Path).await,
        #[cfg(not(target_arch = "wasm32"))]
        FileSource::Saved(path) => lay_out_file(path, FileSource::Saved).await,
        FileSource::Sealed { path, hash, key, nonce, blob_sha256, stream } => {
            LaidOut { source: FileSource::Sealed { path, hash, key, nonce, blob_sha256, stream: None }, stream, work: None, shown: None }
        }
        #[allow(unreachable_patterns)]
        other => as_is(other),
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn lay_out_file(path: std::path::PathBuf, was: fn(std::path::PathBuf) -> FileSource) -> LaidOut {
    let as_is = |path| LaidOut { source: was(path), stream: None, work: None, shown: None };
    let Ok(meta) = std::fs::metadata(&path) else { return as_is(path) };
    if meta.len() <= 1 << crate::streamable::MIN_CHUNK_LOG2 {
        return as_is(path);
    }
    let work = outgoing_dir().join("work");
    if std::fs::create_dir_all(&work).is_err() || crate::diskspace::ensure_room(&work, meta.len() + (1 << 20)).is_err() {
        return as_is(path);
    }
    // device-clock: a file name, never compared with a time.
    let nanos = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dst = work.join(format!("stream-{nanos}"));
    let (src, target) = (path.clone(), dst.clone());
    match crate::rt::spawn_blocking(move || crate::streamable::prepare_file(&src, &target, &[])).await {
        Ok(Ok(Some(p))) => LaidOut {
            source: FileSource::Path(dst.clone()),
            stream: Some(crate::streamable::attachment_value(&p.stream, p.duration_ms)),
            work: Some(TempFile(dst)),
            shown: Some(path),
        },
        Ok(Err(e)) => {
            crate::log_warn!("[Stream] sent as it is: {e}");
            as_is(path)
        }
        _ => as_is(path),
    }
}

/// An outgoing attachment, ready for the upload.
pub enum Sealed {
    /// A live blob of these bytes already exists: the message just names it.
    Reused(crate::db::attachments::ReusableUpload),
    /// Freshly sealed. A disk body's ciphertext goes when the guard drops.
    Body(crate::blossom::UploadBody, Option<TempFile>),
}

/// Reuse a live blob of the plaintext `hash`, or seal `plain` under `key`/`nonce`,
/// reporting each stage against `pending_id`. A file seals file to file, costing no memory.
pub async fn seal_or_reuse(
    plain: FileSource,
    hash: &str,
    key: &str,
    nonce: &str,
    pending_id: &str,
    callback: Arc<dyn SendCallback>,
    cancel: Option<Arc<AtomicBool>>,
) -> Result<Sealed, String> {
    // Every verified send or download of these bytes left url+key+nonce behind. Liveness
    // is proven, never assumed: a dead or unreachable blob falls through to a fresh upload.
    if let Ok(Some(r)) = crate::db::attachments::find_reusable_by_hash(hash) {
        let served = crate::blossom::or_cancelled(cancel.as_ref(), crate::blossom::blob_is_served(&r.url, std::time::Duration::from_secs(5)))
            .await
            .ok_or_else(|| "Upload cancelled".to_string())?;
        if served {
            crate::log_info!("[SmartForward] {} reused ({}, {} KB) — no upload", &hash[..8.min(hash.len())], if r.mine { "own blob" } else { "foreign blob, mirroring in background" }, r.size / 1024);
            if let FileSource::Sealed { path, .. } = &plain {
                let _ = std::fs::remove_file(path);
            }
            return Ok(Sealed::Reused(r));
        }
    }

    let (key, nonce) = (key.to_string(), nonce.to_string());
    // Resolved here, on the task that carries the account, not on a blocking thread.
    #[cfg(not(target_arch = "wasm32"))]
    let outgoing = outgoing_dir();
    // The web never seals from a file; wasm has no temp dir to fall back on.
    #[cfg(target_arch = "wasm32")]
    let outgoing = crate::db::current_account_dir().map(|d| d.join("outgoing")).unwrap_or_default();
    // Only a streamed seal can count its progress; bytes in hand are sealed in one go.
    callback.on_upload_stage(pending_id, "encrypting", matches!(plain, FileSource::Path(_) | FileSource::Saved(_)).then_some(0));
    let sealed = match plain {
        FileSource::Bytes(bytes) => {
            let sealed = crate::rt::spawn_blocking(move || {
                crypto::encrypt_data(&bytes, &crypto::EncryptionParams { key, nonce })
            })
            .await
            .map_err(|e| format!("Encryption failed: {}", e))??;
            let sealed = Arc::new(sealed);
            #[cfg(not(target_arch = "wasm32"))]
            // Only a send that is saved while pending can be retried after a restart.
            let held = match may_keep(hash) && callback.keeps_pending() {
                true => hold_while_sending(outgoing.join(format!("{hash}-{pending_id}.enc")), sealed.clone()).await,
                false => None,
            };
            #[cfg(target_arch = "wasm32")]
            let held = None;
            Sealed::Body(crate::blossom::UploadBody::memory(sealed), held)
        }
        FileSource::Sealed { path, blob_sha256, .. } => {
            let len = std::fs::metadata(&path).map_err(|e| format!("Couldn't read the file: {e}"))?.len();
            Sealed::Body(crate::blossom::UploadBody::file(path.clone(), len, &blob_sha256)?, Some(TempFile(path)))
        }
        FileSource::Path(path) | FileSource::Saved(path) => {
            let _ = std::fs::create_dir_all(&outgoing);
            // The sealed copy sits beside the original until the upload ends.
            #[cfg(not(target_arch = "wasm32"))]
            if let Ok(meta) = std::fs::metadata(&path) {
                crate::diskspace::ensure_room(&outgoing, meta.len() + 16)?;
            }
            let out = outgoing.join(format!("{}-{}.enc", hash, pending_id));
            // Named only once whole: a half-sealed file must never pass for one to retry from.
            let target = out.with_extension("part");
            let part = TempFile(target.clone());
            let (stage_cb, pid, plain_hash) = (callback.clone(), pending_id.to_string(), hash.to_string());
            // Sealed from the sender's own file, so it must still be the bytes that were hashed.
            let (sealed_hash, len) = crate::rt::spawn_blocking(move || {
                crypto::stream::encrypt_file_matching(&path, &target, &key, &nonce, &plain_hash, &mut |pct| {
                    stage_cb.on_upload_stage(&pid, "encrypting", Some(pct));
                    // A cancel lands here, not after the whole file is sealed.
                    !cancel.as_ref().is_some_and(|c| c.load(Ordering::Relaxed))
                })
            })
            .await
            .map_err(|e| format!("Encryption failed: {}", e))??;
            std::fs::rename(&part.0, &out).map_err(|e| format!("Encryption failed: {}", e))?;
            let guard = TempFile(out.clone());
            Sealed::Body(crate::blossom::UploadBody::file(out, len, &sealed_hash)?, Some(guard))
        }
    };
    callback.on_upload_stage(pending_id, "starting", None);
    Ok(sealed)
}

/// Mark a pending message failed (in state, in the UI, on disk), saying why.
async fn fail_pending(callback: &Arc<dyn SendCallback>, receiver_npub: &str, pending_id: &str, why: &str) {
    let failed_msg = {
        let mut state = STATE.lock().await;
        state.update_message(pending_id, |msg| {
            msg.set_failed(true);
            msg.set_pending(false);
        })
    };
    if let Some((_chat_id, ref msg)) = failed_msg {
        callback.on_failed_reason(receiver_npub, pending_id, why);
        callback.on_failed(receiver_npub, pending_id, msg);
        callback.on_persist(receiver_npub, msg);
    }
}

/// The first line of a failure, as a row can show it: a list of per-server reasons is
/// summed up by its heading.
pub fn failure_line(err: &str) -> String {
    let line = err.trim().trim_start_matches("Upload failed:").trim().lines().next().unwrap_or_default().trim();
    match line.strip_suffix(':') {
        Some(head) => format!("{head}."),
        None => line.to_string(),
    }
}

/// Mark a pending file message failed (in state, in the UI, on disk) and hand back `err`.
/// Keep a sent blob in the store: the file moves in, bytes in hand are written there.
#[cfg(not(target_arch = "wasm32"))]
pub fn keep_sent(body: &crate::blossom::UploadBody, hash: &str, key: &str, nonce: &str, pt_len: u64, mime: &str) -> bool {
    use crate::media::store::{keep_bytes, keep_file, Keep};
    let keep = |blob_sha256: String| Keep {
        hash: crate::simd::hex::hex_to_bytes_32(hash), key: key.to_string(), nonce: nonce.to_string(),
        blob_sha256, pt_len, mime: mime.to_string(), origin: crate::db::media_store::Origin::Sent,
    };
    let kept = match body {
        crate::blossom::UploadBody::Memory(data, _) => keep_bytes(data, keep(body.sha256().to_string())),
        crate::blossom::UploadBody::File { path, sha256, .. } => keep_file(path, keep(sha256.to_string())),
    };
    kept.inspect_err(|e| crate::log_warn!("[Send] sent, but couldn't keep it: {e}")).is_ok()
}

/// Keep a sent blob in the web's store; it is in memory, as every web upload is.
#[cfg(target_arch = "wasm32")]
pub async fn keep_sent(body: &crate::blossom::UploadBody, hash: &str, key: &str, nonce: &str, pt_len: u64, mime: &str) -> bool {
    let crate::blossom::UploadBody::Memory(data, _) = body else { return false };
    let keep = crate::media::store::Keep {
        hash: crate::simd::hex::hex_to_bytes_32(hash), key: key.to_string(), nonce: nonce.to_string(),
        blob_sha256: body.sha256().to_string(), pt_len, mime: mime.to_string(), origin: crate::db::media_store::Origin::Sent,
    };
    crate::media::store::keep_bytes(data, keep).await.inspect_err(|e| crate::log_warn!("[Send] sent, but couldn't keep it: {e}")).is_ok()
}

async fn mark_send_failed(callback: &Arc<dyn SendCallback>, receiver_npub: &str, pending_id: &str, err: String) -> String {
    fail_pending(callback, receiver_npub, pending_id, &failure_line(&err)).await;
    err
}

/// [`send_file_dm_with_meta`] from either source.
#[allow(clippy::too_many_arguments)]
pub async fn send_file_dm_from(
    receiver_npub: &str,
    source: FileSource,
    filename: &str,
    extension: &str,
    img_meta: Option<crate::types::ImageMetadata>,
    content: Option<&str>,
    reply_to: Option<&str>,
    config: &SendConfig,
    callback: Arc<dyn SendCallback>,
) -> Result<SendResult, String> {
    let client = nostr_client().ok_or("Not logged in")?;
    let my_pk = my_public_key().ok_or("Public key not set")?;
    let reply_to = reply_to.filter(|r| !r.is_empty());
    let LaidOut { source, stream, work: _laid_out, shown } = lay_out(source).await;
    // Sign the Blossom auth event via the active client signer so bunker
    // accounts route through NostrConnect (the user's identity key lives on
    // the remote signer; MY_SECRET_KEY only holds the NIP-46 client key).
    let signer = crate::signer::active_signer()
        .map_err(|e| format!("Signer unavailable: {}", e))?;

    // device-clock: a local id, never compared with a time.
    let pending_id = format!("pending-{}", web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap().as_nanos());
    let now = std::time::Duration::from_millis(crate::clock::now_ms());
    let milliseconds = now.as_millis() % 1000;

    let receiver = PublicKey::from_bech32(receiver_npub)
        .map_err(|e| format!("Invalid npub: {}", e))?;

    let mime_type = crypto::mime_from_extension(extension);

    // The web sends from memory only, and its bubble shows the bytes in hand.
    #[cfg(target_arch = "wasm32")]
    let (file_hash, local_path_str, img_meta, plain_len) = {
        let FileSource::Bytes(bytes) = &source else {
            return Err("Vector Web sends files from memory".into());
        };
        let file_hash = crypto::sha256_hex(bytes);
        let _ = crate::media::ram::insert(crate::simd::hex::hex_to_bytes_32(&file_hash), bytes.to_vec(), mime_type);
        let img_meta = img_meta.or_else(|| crypto::generate_image_metadata(bytes));
        (file_hash, String::new(), img_meta, bytes.len() as u64)
    };
    // Hash and (if not given) read the preview metadata off the runtime: each is a full
    // pass over the bytes, and a runtime worker parked on one stalls every task queued
    // behind it. Nothing is copied: the bubble reads the sender's own bytes.
    #[cfg(not(target_arch = "wasm32"))]
    let (file_hash, local_path_str, img_meta, plain_len) = {
        let (file_hash, img_meta, plain_len) = match &source {
            FileSource::Bytes(bytes) => {
                let bytes = Arc::clone(bytes);
                crate::rt::spawn_blocking(move || {
                    let img_meta = img_meta.or_else(|| crypto::generate_image_metadata(&bytes));
                    (crypto::sha256_hex(&bytes), img_meta, bytes.len() as u64)
                })
                .await
                .map_err(|e| format!("Attachment prep failed: {}", e))?
            }
            FileSource::Path(path) | FileSource::Saved(path) => {
                let path = path.clone();
                let (hash, len) = crate::rt::spawn_blocking(move || crypto::stream::hash_file(&path))
                    .await
                    .map_err(|e| format!("Attachment prep failed: {}", e))??;
                (hash, img_meta, len)
            }
            FileSource::Sealed { path, hash, .. } => {
                let len = std::fs::metadata(path).map_err(|e| format!("Couldn't read the file: {e}"))?.len();
                (hash.clone(), img_meta, len.saturating_sub(16))
            }
        };
        let hash = crate::simd::hex::hex_to_bytes_32(&file_hash);
        match &source {
            FileSource::Bytes(bytes) => {
                let _ = crate::media::ram::insert(hash, bytes.to_vec(), mime_type);
            }
            FileSource::Path(path) | FileSource::Saved(path) => {
                crate::media::pending::plain(hash, shown.clone().unwrap_or_else(|| path.clone()), mime_type)
            }
            FileSource::Sealed { path, key, nonce, .. } => crate::media::pending::sealed(hash, path.clone(), key, nonce, mime_type),
        }
        (file_hash, String::new(), img_meta, plain_len)
    };

    // WebXDC Mini Apps: mint the realtime-channel topic at send time and carry
    // it on the rumor — locally-derived topics are asymmetric in DMs (each
    // side's chat_id is the other party's npub), splitting players onto
    // disjoint gossip topics.
    let webxdc_topic = (extension.eq_ignore_ascii_case("xdc"))
        .then(|| crate::webxdc::mint_topic_id(&file_hash, &my_pk.to_hex()));

    // The bubble goes up now, on fresh encryption parameters (a kept seal brings its own);
    // a reused blob swaps in its own below. AES-GCM appends a 16-byte tag, so the size is
    // known unencrypted.
    let params = match &source {
        FileSource::Sealed { key, nonce, .. } => crypto::EncryptionParams { key: key.clone(), nonce: nonce.clone() },
        _ => crypto::generate_encryption_params(),
    };
    let attachment = Attachment {
        id: file_hash.clone(), key: params.key.clone(), nonce: params.nonce.clone(),
        extension: extension.to_string(), name: filename.to_string(),
        url: String::new(), path: local_path_str.clone(), size: plain_len + 16,
        // No copy of its own: the bubble reads the sender's bytes until the send ends.
        img_meta: img_meta.clone(), downloading: false, downloaded: false, verified: true,
        resident: crate::media::resident(&crate::simd::hex::hex_to_bytes_32(&file_hash)),
        webxdc_topic: webxdc_topic.clone(),
        stream: stream.clone(),
        ..Default::default()
    };
    let lifespan = config.self_destruct_secs.or_else(|| {
        config.expiration.is_none().then(|| crate::self_destruct::chat_duration_secs(receiver_npub)).flatten()
    });
    let mut msg = Message {
        id: pending_id.clone(), content: content.unwrap_or("").to_string(),
        replied_to: reply_to.unwrap_or("").to_string(),
        at: now.as_millis() as u64, pending: true, mine: true,
        npub: my_pk.to_bech32().ok(), attachments: vec![attachment.clone()],
        // A lifespan is stamped after the upload; the bubble shows no clock until then.
        expiration: if lifespan.is_some() { None } else { config.expiration },
        ..Default::default()
    };
    let _ = crate::db::events::populate_reply_context(&mut msg).await;
    add_pending(receiver_npub, &msg).await;
    callback.on_pending(receiver_npub, &msg);
    keep_pending(callback.as_ref(), receiver_npub, &msg).await;
    let cancel = config.cancel_token.clone().or_else(|| callback.cancel_token(&pending_id));

    // Encrypt and upload, or reference a live blob of the same bytes and skip both.
    // A reused blob uploads nothing, so the web seals its own copy from these.
    #[cfg(target_arch = "wasm32")]
    let held = match &source {
        FileSource::Bytes(b) => Some(Arc::clone(b)),
        _ => None,
    };
    let plain = source;
    let sealed = match seal_or_reuse(plain, &file_hash, &params.key, &params.nonce, &pending_id, callback.clone(), cancel.clone()).await {
        Ok(sealed) => sealed,
        // The bubble is up: a seal that fails (or is cancelled) must say so, not stay pending.
        Err(e) => return Err(mark_send_failed(&callback, receiver_npub, &pending_id, e).await),
    };
    // Held to the end of the send, so the ciphertext goes however it ends, unless a failed
    // upload keeps it for the retry.
    #[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
    let (reused, encrypted, ciphertext_file) = match sealed {
        Sealed::Reused(r) => (Some(r), None, None),
        Sealed::Body(body, guard) => (None, Some(body), guard),
    };
    let (att_key, att_nonce, att_url, encrypted_size) = match (&reused, &encrypted) {
        (Some(r), _) => {
            let adopted = crate::compact::CompactAttachment::from_attachment(&Attachment {
                key: r.key.clone(), nonce: r.nonce.clone(), url: r.url.clone(), size: r.size,
                ..attachment.clone()
            });
            let mut state = STATE.lock().await;
            state.update_message(&pending_id, |msg| {
                if let Some(att) = msg.attachments.last_mut() {
                    *att = adopted.clone();
                }
            });
            (r.key.clone(), r.nonce.clone(), r.url.clone(), r.size)
        }
        (None, body) => (params.key.clone(), params.nonce.clone(), String::new(), body.as_ref().map_or(0, |b| b.len())),
    };

    // Upload to Blossom — bridge SendCallback.on_upload_progress to Blossom ProgressCallback
    let servers = crate::state::get_blossom_servers();
    let cb_for_progress = callback.clone();
    let pid_for_progress = pending_id.clone();
    let progress_cb: crate::blossom::ProgressCallback = Arc::new(move |percentage, bytes| {
        cb_for_progress.on_upload_progress(
            &pid_for_progress,
            percentage.unwrap_or(0),
            bytes.unwrap_or(0),
        )
    });

    // Send the original MIME even though bytes are ciphertext: many
    // Blossom servers reject `application/octet-stream` but accept the
    // same bytes under their original type.
    let (upload_url, mirror_urls) = match encrypted {
        // Reuse: the attachment already points at a live blob. No upload, no
        // fan-out — the send is just the message.
        None => {
            #[cfg(target_arch = "wasm32")]
            if let Some(plain) = held.as_deref() {
                let hash = crate::simd::hex::hex_to_bytes_32(&file_hash);
                let kept = crate::media::store::holds(&hash)
                    || crate::media::store::keep_sealed(plain, hash, mime_type, crate::db::media_store::Origin::Sent)
                        .await
                        .inspect_err(|e| crate::log_warn!("[Send] sent, but couldn't keep it: {e}"))
                        .is_ok();
                if kept {
                    STATE.lock().await.update_message(&pending_id, |msg| {
                        if let Some(att) = msg.attachments.last_mut() {
                            att.set_downloaded(true);
                        }
                    });
                }
            }
            callback.on_upload_complete(receiver_npub, &pending_id, &file_hash, &att_url);
            // A FOREIGN blob's lifetime belongs to its uploader; mirror it to
            // our servers in the background as availability insurance. Never
            // blocks or delays the send — best-effort by design.
            if reused.as_ref().is_some_and(|r| !r.mine) {
                let signer_bg = signer.clone();
                let url_bg = att_url.clone();
                crate::db::spawn_bound(async move {
                    let _ = crate::blossom::mirror_blob_to_servers(
                        signer_bg, &url_bg, crate::state::get_blossom_servers(),
                        1, std::time::Duration::from_secs(8), &[],
                    ).await;
                });
            }
            (att_url.clone(), Vec::new())
        }
        Some(encrypted) => {
            let body = encrypted.clone();
            let accepted = match crate::blossom::upload_body_with_progress_and_failover(
                signer.clone(), servers, encrypted, Some(mime_type),
                /* is_encrypted */ true,
                progress_cb, Some(config.upload_retries), Some(config.upload_retry_delay),
                cancel.clone(),
            ).await {
                Ok(accepted) => accepted,
                Err(e) => {
                    #[cfg(not(target_arch = "wasm32"))]
                    if !cancel.as_ref().is_some_and(|c| c.load(Ordering::Relaxed)) {
                        keep_for_retry(ciphertext_file, &file_hash, &att_key, &att_nonce, mime_type);
                    }
                    return Err(mark_send_failed(&callback, receiver_npub, &pending_id, format!("Upload failed: {}", e)).await);
                }
            };
            // The account keeps media: the blob just uploaded is the copy it keeps.
            #[cfg(not(target_arch = "wasm32"))]
            let kept = crate::media::keep_media() && keep_sent(&body, &file_hash, &att_key, &att_nonce, plain_len, mime_type);
            // The web always keeps it: the sender has no file of their own to show it from.
            #[cfg(target_arch = "wasm32")]
            let kept = keep_sent(&body, &file_hash, &att_key, &att_nonce, plain_len, mime_type).await;
            if kept {
                let mut state = STATE.lock().await;
                state.update_message(&pending_id, |msg| {
                    if let Some(att) = msg.attachments.last_mut() {
                        att.set_downloaded(true);
                    }
                });
            }

            let upload_url = accepted.url.clone();
            {
                let mut state = STATE.lock().await;
                state.update_message(&pending_id, |msg| {
                    if let Some(att) = msg.attachments.last_mut() {
                        att.url = upload_url.clone().into_boxed_str();
                    }
                });
            }
            callback.on_upload_complete(receiver_npub, &pending_id, &file_hash, &upload_url);

            // BUD-04 copies go up behind the send. The rumor names where they will be as NIP-17
            // `fallback` tags, so the message survives its primary host dying later.
            let mirror_urls = if cancel.as_ref().is_some_and(|c| c.load(Ordering::Relaxed)) {
                Vec::new()
            } else {
                crate::blossom_mirrors::mirror_behind(
                    signer.clone(),
                    &upload_url,
                    &crate::state::get_blossom_servers(),
                    2,
                    std::slice::from_ref(&accepted.server),
                )
            };
            if !mirror_urls.is_empty() {
                let mut state = STATE.lock().await;
                state.update_message(&pending_id, |msg| {
                    if let Some(att) = msg.attachments.last_mut() {
                        att.set_fallback_urls(mirror_urls.iter().map(|s| s.as_str().into()));
                    }
                });
            }
            (upload_url, mirror_urls)
        }
    };

    // A cancel after the upload must not deliver; failing the bubble is what removes it.
    if cancel.as_ref().is_some_and(|c| c.load(Ordering::Relaxed)) {
        return Err(mark_send_failed(&callback, receiver_npub, &pending_id, "Upload cancelled".to_string()).await);
    }

    // Build Kind 15
    let mut file_rumor = EventBuilder::new(Kind::from_u16(15), &upload_url)
        .custom_created_at(Timestamp::from_secs(now.as_secs()))
        .tag(Tag::public_key(receiver))
        .tag(Tag::custom("file-type", [mime_type]))
        .tag(Tag::custom("size", [encrypted_size.to_string()]))
        .tag(Tag::custom("encryption-algorithm", ["aes-gcm"]))
        .tag(Tag::custom("decryption-key", [att_key.as_str()]))
        .tag(Tag::custom("decryption-nonce", [att_nonce.as_str()]))
        .tag(Tag::custom("ox", [file_hash.clone()]));
    if let Some(reply_id) = reply_to {
        file_rumor = file_rumor.tag(Tag::custom(
            "e",
            [reply_id.to_string(), String::new(), "reply".to_string()],
        ));
    }
    for fb in &mirror_urls {
        file_rumor = file_rumor.tag(Tag::custom("fallback", [fb.as_str()]));
    }
    if !filename.is_empty() {
        file_rumor = file_rumor.tag(Tag::custom("name", [filename]));
    }
    if let Some(ref topic) = webxdc_topic {
        file_rumor = file_rumor.tag(Tag::custom("webxdc-topic", [topic.as_str()]));
    }
    // Include image preview metadata for compatible rendering across all clients
    if let Some(ref meta) = img_meta {
        if !meta.thumbhash.is_empty() {
            // `thumbhash` names the value accurately; receivers read `thumb` too
            // (legacy), so this stays backward-compatible in both directions.
            file_rumor = file_rumor.tag(Tag::custom("thumbhash", [meta.thumbhash.as_str()]));
        }
        file_rumor = file_rumor.tag(Tag::custom("dim", [format!("{}x{}", meta.width, meta.height)]));
    }
    if let Some((values, duration)) = stream.as_deref().and_then(crate::streamable::attachment_value_to_wire) {
        file_rumor = file_rumor.tag(Tag::custom(crate::streamable::TAG, values));
        if let Some(d) = duration {
            file_rumor = file_rumor.tag(Tag::custom("duration", [d]));
        }
    }
    file_rumor = file_rumor.tag(Tag::custom("ms", [milliseconds.to_string()]));
    // The self-destruct clock starts at publish: resolve the lifespan now that the
    // upload is done, and put the same stamp on the sender's own bubble.
    let expiration = lifespan
        .and_then(crate::self_destruct::expiry_after)
        .or(config.expiration);
    if let Some(exp) = expiration {
        file_rumor = file_rumor.tag(Tag::expiration(Timestamp::from_secs(exp)));
        let mut state = STATE.lock().await;
        state.update_message(&pending_id, |msg| { msg.expiration_secs = exp as u32; });
    }

    let built_rumor = file_rumor.finalize_unsigned_with_id(my_pk);
    let event_id = built_rumor.id.ok_or("Rumor has no id")?.to_hex();

    retry_send_gift_wrap(
        &client, &receiver, receiver_npub, &pending_id,
        built_rumor, &event_id, config, callback, None,
    ).await
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Debug, Clone, PartialEq)]
    enum CbEvent {
        Pending(String),
        UploadProgress(String, u8, u64),
        UploadComplete(String, String),
        Sent(String, String),
        Failed(String, String),
        Persist(String),
    }

    struct MockCallback {
        events: Mutex<Vec<CbEvent>>,
        cancel_at: Option<u8>,
    }

    impl MockCallback {
        fn new() -> Self { Self { events: Mutex::new(vec![]), cancel_at: None } }
        fn with_cancel(pct: u8) -> Self { Self { events: Mutex::new(vec![]), cancel_at: Some(pct) } }
        fn events(&self) -> Vec<CbEvent> { self.events.lock().unwrap().clone() }
    }

    impl SendCallback for MockCallback {
        fn on_pending(&self, cid: &str, _: &Message) {
            self.events.lock().unwrap().push(CbEvent::Pending(cid.into()));
        }
        fn on_upload_progress(&self, pid: &str, pct: u8, bytes: u64) -> Result<(), String> {
            self.events.lock().unwrap().push(CbEvent::UploadProgress(pid.into(), pct, bytes));
            if self.cancel_at.map_or(false, |c| pct >= c) { return Err("Cancelled".into()); }
            Ok(())
        }
        fn on_upload_complete(&self, cid: &str, _: &str, _: &str, url: &str) {
            self.events.lock().unwrap().push(CbEvent::UploadComplete(cid.into(), url.into()));
        }
        fn on_sent(&self, cid: &str, old: &str, _: &Message) {
            self.events.lock().unwrap().push(CbEvent::Sent(cid.into(), old.into()));
        }
        fn on_failed(&self, cid: &str, old: &str, _: &Message) {
            self.events.lock().unwrap().push(CbEvent::Failed(cid.into(), old.into()));
        }
        fn on_persist(&self, cid: &str, _: &Message) {
            self.events.lock().unwrap().push(CbEvent::Persist(cid.into()));
        }
    }

    #[test]
    fn config_default() {
        let c = SendConfig::default();
        assert_eq!(c.max_send_attempts, 1);
        assert!(!c.self_send);
        assert!(c.cancel_token.is_none());
        assert_eq!(c.upload_retries, 3);
    }

    #[test]
    fn config_gui() {
        let c = SendConfig::gui();
        assert_eq!(c.max_send_attempts, 12);
        assert!(c.self_send);
    }

    #[test]
    fn config_headless() {
        let c = SendConfig::headless();
        assert_eq!(c.max_send_attempts, 3);
        assert!(c.self_send);
    }

    #[test]
    fn config_custom_override() {
        let c = SendConfig { max_send_attempts: 5, ..SendConfig::gui() };
        assert_eq!(c.max_send_attempts, 5);
        assert!(c.self_send);
    }

    #[test]
    fn noop_callback_all_methods() {
        let cb = NoOpSendCallback;
        let msg = Message::default();
        cb.on_pending("c", &msg);

        assert!(cb.on_upload_progress("p", 50, 1024).is_ok());
        cb.on_upload_complete("c", "p", "a", "url");
        cb.on_sent("c", "o", &msg);
        cb.on_failed("c", "o", &msg);
        cb.on_persist("c", &msg);
    }

    #[test]
    fn text_dm_sequence() {
        let cb = MockCallback::new();
        let msg = Message::default();
        cb.on_pending("r", &msg);
        cb.on_sent("r", "p-1", &msg);
        cb.on_persist("r", &msg);
        assert_eq!(cb.events(), vec![
            CbEvent::Pending("r".into()),
            CbEvent::Sent("r".into(), "p-1".into()),
            CbEvent::Persist("r".into()),
        ]);
    }

    #[test]
    fn file_dm_sequence() {
        let cb = MockCallback::new();
        let msg = Message::default();
        cb.on_pending("r", &msg);

        cb.on_upload_progress("p", 0, 0).ok();
        cb.on_upload_progress("p", 50, 5000).ok();
        cb.on_upload_progress("p", 100, 10000).ok();
        cb.on_upload_complete("r", "p", "h", "https://blossom/h");
        cb.on_sent("r", "p", &msg);
        cb.on_persist("r", &msg);
        let e = cb.events();
        assert_eq!(e.len(), 7);
        assert!(matches!(&e[4], CbEvent::UploadComplete(_, url) if url.contains("blossom")));
    }

    #[test]
    fn failed_sequence() {
        let cb = MockCallback::new();
        let msg = Message::default();
        cb.on_pending("r", &msg);
        cb.on_failed("r", "p", &msg);
        cb.on_persist("r", &msg);
        assert_eq!(cb.events(), vec![
            CbEvent::Pending("r".into()),
            CbEvent::Failed("r".into(), "p".into()),
            CbEvent::Persist("r".into()),
        ]);
    }

    #[test]
    fn cancel_upload_at_threshold() {
        let cb = MockCallback::with_cancel(50);
        assert!(cb.on_upload_progress("p", 25, 512).is_ok());
        assert!(cb.on_upload_progress("p", 50, 1024).is_err());
        assert_eq!(cb.events().len(), 2);
    }

    #[test]
    fn cancel_triggers_failed() {
        let cb = MockCallback::with_cancel(30);
        let msg = Message::default();
        cb.on_pending("r", &msg);

        cb.on_upload_progress("p", 10, 1000).ok();
        assert!(cb.on_upload_progress("p", 30, 3000).is_err());
        cb.on_failed("r", "p", &msg);
        assert!(matches!(cb.events().last(), Some(CbEvent::Failed(..))));
    }

    #[test]
    fn send_result_serialize() {
        let r = SendResult { pending_id: "p".into(), event_id: Some("e".into()), chat_id: "c".into() };
        let j = serde_json::to_string(&r).unwrap();
        assert!(j.contains("\"pending_id\":\"p\""));
    }

    #[test]
    fn send_result_none_event() {
        let r = SendResult { pending_id: "p".into(), event_id: None, chat_id: "c".into() };
        let j = serde_json::to_string(&r).unwrap();
        assert!(j.contains("null"));
    }

    // ========================================================================
    // File DM callback sequences
    // ========================================================================

    #[test]
    fn file_dm_fresh_upload_full_sequence() {
        let cb = MockCallback::new();
        let msg = Message::default();

        // 1. Pending message created
        cb.on_pending("npub1recv", &msg);
        // 2. Attachment preview added

        // 3. Upload progress (0% → 25% → 50% → 75% → 100%)
        cb.on_upload_progress("pending-42", 0, 0).unwrap();
        cb.on_upload_progress("pending-42", 25, 2500).unwrap();
        cb.on_upload_progress("pending-42", 50, 5000).unwrap();
        cb.on_upload_progress("pending-42", 75, 7500).unwrap();
        cb.on_upload_progress("pending-42", 100, 10000).unwrap();
        // 4. Upload complete
        cb.on_upload_complete("npub1recv", "pending-42", "deadbeef", "https://blossom.example/deadbeef");
        // 5. Gift-wrap sent successfully
        cb.on_sent("npub1recv", "pending-42", &msg);
        // 6. Persisted to DB
        cb.on_persist("npub1recv", &msg);

        let e = cb.events();
        assert_eq!(e.len(), 9);
        assert!(matches!(&e[0], CbEvent::Pending(c) if c == "npub1recv"));
        assert!(matches!(&e[1], CbEvent::UploadProgress(_, 0, 0)));
        assert!(matches!(&e[5], CbEvent::UploadProgress(_, 100, 10000)));
        assert!(matches!(&e[6], CbEvent::UploadComplete(_, url) if url.contains("deadbeef")));
        assert!(matches!(&e[7], CbEvent::Sent(..)));
        assert!(matches!(&e[8], CbEvent::Persist(..)));
    }

    #[test]
    fn file_dm_skip_upload_sequence() {
        let cb = MockCallback::new();
        let msg = Message::default();

        // Dedup hit: no upload, existing URL reused
        // 1. Pending message
        cb.on_pending("npub1recv", &msg);
        // 2. Attachment preview (with reused URL already set)

        // 3. Upload complete (immediate — URL was already known)
        cb.on_upload_complete("npub1recv", "pending-99", "existinghash", "https://blossom.example/existing");
        // 4. Gift-wrap sent
        cb.on_sent("npub1recv", "pending-99", &msg);
        // 5. Persisted
        cb.on_persist("npub1recv", &msg);

        let e = cb.events();
        assert_eq!(e.len(), 4);
        // No UploadProgress events — upload was skipped
        assert!(!e.iter().any(|ev| matches!(ev, CbEvent::UploadProgress(..))));
        assert!(matches!(&e[1], CbEvent::UploadComplete(..)));
    }

    #[test]
    fn file_dm_upload_cancelled_at_30pct() {
        let cb = MockCallback::with_cancel(30);
        let msg = Message::default();

        cb.on_pending("npub1recv", &msg);

        assert!(cb.on_upload_progress("p", 10, 1000).is_ok());
        assert!(cb.on_upload_progress("p", 20, 2000).is_ok());
        // Cancel triggers at 30%
        let err = cb.on_upload_progress("p", 30, 3000);
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("Cancelled"));
        // Pipeline marks as failed
        cb.on_failed("npub1recv", "p", &msg);

        let e = cb.events();
        assert_eq!(e.len(), 5);
        // No Sent, no Persist after cancel — just Failed
        assert!(!e.iter().any(|ev| matches!(ev, CbEvent::Sent(..))));
        assert!(matches!(e.last(), Some(CbEvent::Failed(..))));
    }

    #[test]
    fn file_dm_upload_fails_marks_failed() {
        let cb = MockCallback::new();
        let msg = Message::default();

        cb.on_pending("npub1recv", &msg);

        cb.on_upload_progress("p", 0, 0).ok();
        cb.on_upload_progress("p", 10, 500).ok();
        // Upload fails (server error, all retries exhausted)
        cb.on_failed("npub1recv", "p", &msg);
        cb.on_persist("npub1recv", &msg);

        let e = cb.events();
        assert_eq!(e.len(), 5);
        assert!(matches!(&e[3], CbEvent::Failed(..)));
        assert!(matches!(&e[4], CbEvent::Persist(..)));
        // No UploadComplete, no Sent
        assert!(!e.iter().any(|ev| matches!(ev, CbEvent::UploadComplete(..))));
        assert!(!e.iter().any(|ev| matches!(ev, CbEvent::Sent(..))));
    }

    #[test]
    fn file_dm_gift_wrap_fails_after_upload() {
        let cb = MockCallback::new();
        let msg = Message::default();

        // Upload succeeds but gift-wrap fails
        cb.on_pending("npub1recv", &msg);

        cb.on_upload_progress("p", 100, 10000).ok();
        cb.on_upload_complete("npub1recv", "p", "hash", "https://blossom/hash");
        // Gift-wrap retry exhausted
        cb.on_failed("npub1recv", "p", &msg);
        cb.on_persist("npub1recv", &msg);

        let e = cb.events();
        assert_eq!(e.len(), 5);
        // Upload succeeded but send failed
        assert!(matches!(&e[2], CbEvent::UploadComplete(..)));
        assert!(matches!(&e[3], CbEvent::Failed(..)));
    }

    #[test]
    fn file_dm_with_image_metadata_sequence() {
        let cb = MockCallback::new();
        let msg = Message::default();

        // Image with thumbhash + dimensions
        cb.on_pending("npub1recv", &msg);

        cb.on_upload_progress("p", 0, 0).ok();
        cb.on_upload_progress("p", 50, 50000).ok();
        cb.on_upload_progress("p", 100, 100000).ok();
        cb.on_upload_complete("npub1recv", "p", "imghash", "https://blossom/imghash.jpg");
        cb.on_sent("npub1recv", "p", &msg);
        cb.on_persist("npub1recv", &msg);

        let e = cb.events();
        assert_eq!(e.len(), 7);
        // Verify ordering: pending → progress(3x) → complete → sent → persist
        assert!(matches!(&e[0], CbEvent::Pending(..)));
        assert!(matches!(&e[4], CbEvent::UploadComplete(_, url) if url.ends_with(".jpg")));
        assert!(matches!(&e[5], CbEvent::Sent(..)));
    }

    #[test]
    fn cancel_token_config_with_upload() {
        let token = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let c = SendConfig {
            cancel_token: Some(token.clone()),
            ..SendConfig::gui()
        };
        assert!(c.cancel_token.is_some());
        assert!(!token.load(std::sync::atomic::Ordering::Relaxed));

        // Simulate cancel
        token.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(c.cancel_token.as_ref().unwrap().load(std::sync::atomic::Ordering::Relaxed));
    }
}

#[cfg(test)]
mod seal_tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Stages(Mutex<Vec<(String, Option<u8>)>>);
    impl SendCallback for Stages {
        // As the app's: a send saved while pending, so it can be retried after a restart.
        fn keeps_pending(&self) -> bool {
            true
        }
        fn on_upload_stage(&self, _: &str, stage: &str, pct: Option<u8>) {
            self.0.lock().unwrap().push((stage.to_string(), pct));
        }
    }

    #[tokio::test]
    async fn long_quiet_audio_is_laid_out_however_small() {
        // Six minutes of 32 kb/s MPEG-2 Layer III at 22.05 kHz: about 1.4 MB.
        let frame = 72 * 32_000 / 22_050;
        let mut mp3 = Vec::new();
        for _ in 0..(360 * 22_050 / 576) {
            let mut f = vec![0u8; frame];
            f[..4].copy_from_slice(&[0xFF, 0xF3, 0x48, 0xC0]);
            mp3.extend_from_slice(&f);
        }
        let laid = lay_out(FileSource::Bytes(Arc::new(mp3.clone()))).await;
        assert!(laid.stream.is_some(), "six minutes streams");
        let short = lay_out(FileSource::Bytes(Arc::new(mp3[..mp3.len() / 3].to_vec()))).await;
        assert!(short.stream.is_none(), "two minutes downloads whole");
    }

    #[tokio::test]
    async fn bytes_and_files_seal_to_what_their_key_opens() {
        let plain: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let params = crypto::generate_encryption_params();
        let hash = crypto::sha256_hex(&plain);
        let src = std::env::temp_dir().join(format!("vector-seal-{}.bin", std::process::id()));
        std::fs::write(&src, &plain).unwrap();

        for source in [FileSource::Bytes(Arc::new(plain.clone())), FileSource::Path(src.clone())] {
            let from_file = matches!(source, FileSource::Path(_));
            let stages = Arc::new(Stages::default());
            let sealed = seal_or_reuse(source, &hash, &params.key, &params.nonce, "pending-1", stages.clone(), None).await.unwrap();
            let Sealed::Body(body, guard) = sealed else { panic!("nothing to reuse without a database") };
            let ciphertext = match &body {
                crate::blossom::UploadBody::Memory(b, _) => b.to_vec(),
                crate::blossom::UploadBody::File { path, .. } => std::fs::read(path).unwrap(),
            };
            assert_eq!(body.len(), plain.len() as u64 + 16);
            assert_eq!(crypto::decrypt_data(&ciphertext, &params.key, &params.nonce).unwrap(), plain);
            let stages = stages.0.lock().unwrap().clone();
            assert_eq!(stages.first().unwrap().0, "encrypting");
            assert_eq!(stages.last().unwrap(), &("starting".to_string(), None));
            let guard = guard.expect("on disk before it uploads, however it came");
            let path = guard.0.clone();
            assert_eq!(from_file, matches!(body, crate::blossom::UploadBody::File { .. }));
            assert_eq!(std::fs::read(&path).unwrap(), ciphertext);
            assert!(!path.with_extension("part").exists());
            drop(guard);
            assert!(!path.exists(), "the ciphertext goes with its guard");
        }
        let _ = std::fs::remove_file(&src);
    }

    #[tokio::test]
    async fn a_retry_takes_only_the_copy_sealed_under_its_own_key() {
        let plain = vec![4u8; 5000];
        let hash = crypto::sha256_hex(&plain);
        let (mine, other) = (crypto::generate_encryption_params(), crypto::generate_encryption_params());
        let attachment = Attachment {
            id: hash.clone(), key: mine.key.clone(), nonce: mine.nonce.clone(), size: 5016, ..Default::default()
        };
        crate::db::with_session(crate::db::Session::empty(), async {
            let mut kept = Vec::new();
            for (pending, params) in [("pending-first", &mine), ("pending-second", &other)] {
                let source = FileSource::Bytes(Arc::new(plain.clone()));
                let sealed = seal_or_reuse(source, &hash, &params.key, &params.nonce, pending, Arc::new(Stages::default()), None).await.unwrap();
                let Sealed::Body(_, Some(guard)) = sealed else { panic!("kept while sending") };
                kept.push(guard.keep());
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let Some(FileSource::Sealed { path, .. }) = retry_source(&attachment) else { panic!("nothing to retry from") };
            assert_eq!(path, kept[0]);

            std::fs::remove_file(&kept[0]).unwrap();
            assert!(retry_source(&attachment).is_none(), "another key's copy is never sent under this one");
            std::fs::remove_file(&kept[1]).unwrap();
        })
        .await;
    }

    #[tokio::test]
    async fn a_send_cut_off_mid_upload_has_something_to_retry_from() {
        let plain = vec![9u8; 5000];
        let params = crypto::generate_encryption_params();
        let hash = crypto::sha256_hex(&plain);
        let attachment = Attachment {
            id: hash.clone(), key: params.key.clone(), nonce: params.nonce.clone(), size: 5016, ..Default::default()
        };
        crate::db::with_session(crate::db::Session::empty(), async {
            let source = FileSource::Bytes(Arc::new(plain.clone()));
            let sealed = seal_or_reuse(source, &hash, &params.key, &params.nonce, "pending-cut", Arc::new(Stages::default()), None).await.unwrap();
            let Sealed::Body(_, Some(guard)) = sealed else { panic!("kept while sending") };
            // A killed process runs no destructors.
            let path = guard.keep();
            let Some(FileSource::Sealed { path: found, .. }) = retry_source(&attachment) else { panic!("nothing to retry from") };
            assert_eq!(found, path);

            std::fs::write(&path, [0u8; 40]).unwrap();
            assert!(retry_source(&attachment).is_none(), "a cut-short copy is never sent");
            std::fs::remove_file(&path).unwrap();
        })
        .await;
    }

    #[tokio::test]
    async fn a_private_paste_never_reaches_disk() {
        let plain = vec![3u8; 4000];
        let params = crypto::generate_encryption_params();
        let hash = crypto::sha256_hex(&plain);
        crate::db::with_session(crate::db::Session::empty(), async {
            let seal = || {
                let source = FileSource::Bytes(Arc::new(plain.clone()));
                seal_or_reuse(source, &hash, &params.key, &params.nonce, "pending-private", Arc::new(Stages::default()), None)
            };
            let Sealed::Body(_, held) = off_disk(seal()).await.unwrap() else { panic!("sealed") };
            assert!(held.is_none());
            // Its retry runs outside the scope and still leaves nothing.
            let Sealed::Body(_, held) = seal().await.unwrap() else { panic!("sealed") };
            assert!(held.is_none());
        })
        .await;
    }

    #[tokio::test]
    async fn a_send_nothing_could_retry_writes_no_copy() {
        let plain = vec![5u8; 4000];
        let params = crypto::generate_encryption_params();
        let hash = crypto::sha256_hex(&plain);
        crate::db::with_session(crate::db::Session::empty(), async {
            let source = FileSource::Bytes(Arc::new(plain.clone()));
            let sealed = seal_or_reuse(source, &hash, &params.key, &params.nonce, "pending-bot", Arc::new(NoOpSendCallback), None).await;
            let Sealed::Body(_, held) = sealed.unwrap() else { panic!("sealed") };
            assert!(held.is_none());
        })
        .await;
    }

    #[tokio::test]
    async fn an_upload_shows_the_bytes_in_hand_while_it_goes() {
        struct Shown(Mutex<Option<Message>>);
        impl SendCallback for Shown {
            fn on_pending(&self, _: &str, msg: &Message) {
                *self.0.lock().unwrap() = Some(msg.clone());
            }
        }
        let session = crate::db::Session::empty();
        let me = Keys::generate();
        let file = std::env::temp_dir().join(format!("vector-shown-{}.bin", std::process::id()));
        std::fs::write(&file, vec![7u8; 4096]).unwrap();
        let shown = Arc::new(Shown(Mutex::new(None)));
        crate::db::with_session(session, async {
            crate::state::set_nostr_client(crate::nostr_client_builder().build());
            crate::state::set_my_public_key(me.public_key());
            crate::signer::set_test_signer(Some(crate::signer::ActiveSigner::Keys(me.clone())));
            // Called off before its seal: nothing reaches a server.
            let config = SendConfig { cancel_token: Some(Arc::new(AtomicBool::new(true))), ..SendConfig::default() };
            let to = Keys::generate().public_key().to_bech32().unwrap();
            let sent = send_file_dm_from(&to, FileSource::Path(file.clone()), "a.bin", "bin", None, None, None, &config, shown.clone()).await;
            crate::signer::set_test_signer(None);
            assert!(sent.is_err(), "the cancelled send ends failed");
        })
        .await;
        let _ = std::fs::remove_file(&file);
        let msg = shown.0.lock().unwrap().clone().expect("the bubble went up");
        let att = &msg.attachments[0];
        assert!(!att.downloaded && att.path.is_empty(), "the sender keeps no copy of its own");
        assert!(att.resident, "the bubble draws the bytes it's sending, rather than offering to download them");
    }

    /// A note to self comes back from the relay before its OK: it must not become a second
    /// row, and the sent row must keep what only the send knows (the file it kept).
    #[tokio::test]
    async fn our_own_echo_waits_for_the_send_it_belongs_to() {
        let session = crate::db::Session::empty();
        crate::db::with_session(session, async {
            let me = Keys::generate().public_key().to_bech32().unwrap();
            let rumor = EventBuilder::new(Kind::PrivateDirectMessage, "note").finalize_unsigned_with_id(Keys::generate().public_key());
            let real = rumor.id.unwrap().to_hex();
            let pending_id = "pending-1".to_string();
            let held = Attachment { id: "ab".repeat(32), downloaded: true, ..Default::default() };
            let pending = Message { id: pending_id.clone(), pending: true, mine: true, attachments: vec![held], ..Default::default() };
            assert!(STATE.lock().await.add_message_to_participant(&me, &pending));
            assert!(!settle_own_echo(&real), "nothing in flight yet");

            let wrap_id = EventId::from_byte_array([7; 32]);
            let entry = Arc::new(WrapConfirm {
                wrap_id,
                chat_id: me.clone(),
                pending_id: pending_id.clone(),
                rumor_event_id: real.clone(),
                rumor,
                callback: Arc::new(NoOpSendCallback),
                self_send: false,
                confirmed: AtomicBool::new(false),
                rescued: AtomicBool::new(false),
                loop_exited: AtomicBool::new(false),
                notify: tokio::sync::Notify::new(),
                session: Arc::downgrade(&crate::db::current_session()),
                registered_at: web_time::Instant::now(),
            });
            register_wrap_confirm(entry.clone());

            let echo = Message {
                id: real.clone(), mine: true,
                attachments: vec![Attachment { id: "ab".repeat(32), downloaded: false, ..Default::default() }],
                ..Default::default()
            };
            let added = crate::event_handler::commit_dm_message(
                echo, &me, true, true, &"07".repeat(32), [7; 32], 1_700_000_000, &crate::event_handler::NoOpEventHandler, false,
            ).await;
            assert!(!added, "the echo adds no row");
            assert!(entry.confirmed.load(Ordering::SeqCst), "the echo stands for the relay's OK");

            let (_, sent) = STATE.lock().await.finalize_pending_message(&me, &pending_id, &real).unwrap();
            assert!(sent.attachments[0].downloaded, "the sent row keeps the file");
            assert_eq!(STATE.lock().await.get_chat(&me).unwrap().messages.len(), 1);
            remove_wrap_confirm(&wrap_id);
        })
        .await;
    }

    #[tokio::test]
    async fn a_pending_wrap_confirm_does_not_keep_its_account_alive() {
        let session = crate::db::Session::empty();
        struct NoCallback;
        impl SendCallback for NoCallback {}
        let rumor = EventBuilder::new(Kind::PrivateDirectMessage, "hi").finalize_unsigned_with_id(Keys::generate().public_key());
        crate::db::with_session(session.clone(), async {
            register_wrap_confirm(Arc::new(WrapConfirm {
                wrap_id: EventId::from_byte_array([0; 32]),
                chat_id: String::new(),
                pending_id: String::new(),
                rumor_event_id: String::new(),
                rumor,
                callback: Arc::new(NoCallback),
                self_send: false,
                confirmed: AtomicBool::new(false),
                rescued: AtomicBool::new(false),
                loop_exited: AtomicBool::new(true),
                notify: tokio::sync::Notify::new(),
                session: Arc::downgrade(&crate::db::current_session()),
                registered_at: web_time::Instant::now(),
            }));
            assert_eq!(wrap_confirms().lock().unwrap().len(), 1, "registered on this session");
        })
        .await;
        assert_eq!(Arc::strong_count(&session), 1, "the registry's entry holds no strong reference");
        let weak = Arc::downgrade(&session);
        drop(session);
        assert!(weak.upgrade().is_none(), "the account is freed once nothing else holds it");
    }
}

#[cfg(test)]
mod unsent_tests {
    use super::*;

    struct Kept;
    impl SendCallback for Kept {
        fn keeps_pending(&self) -> bool {
            true
        }
    }

    const PEER: &str = "npub1sn0wdenkukak0d9dfczzeacvhkrgz92ak56egt7vdgzn8pv2wfqqhrjdv9";

    fn account() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let tmp = tempfile::tempdir().unwrap();
        let npub = Keys::generate().public_key().to_bech32().unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(npub.clone()).unwrap();
        crate::db::init_database(&npub).unwrap();
        (tmp, guard)
    }

    fn pending(id: &str) -> Message {
        Message { id: id.into(), content: "quit me".into(), at: 1_800_000_000_123, pending: true, mine: true, ..Default::default() }
    }

    fn rumor() -> (Keys, UnsignedEvent) {
        let me = Keys::generate();
        let rumor = EventBuilder::new(Kind::PrivateDirectMessage, "quit me")
            .tag(Tag::public_key(PublicKey::from_bech32(PEER).unwrap()))
            .finalize_unsigned_with_id(me.public_key());
        (me, rumor)
    }

    /// What a new process knows: nothing is being sent.
    async fn restart() {
        SENDING.lock().unwrap_or_else(|e| e.into_inner()).clear();
        recover_unsent().await.unwrap();
    }

    fn stash(pending_id: &str, rumor: &UnsignedEvent) -> EventId {
        let wrap = EventBuilder::new(Kind::GiftWrap, "wrap").finalize(&Keys::generate()).unwrap();
        let to = PublicKey::from_bech32(PEER).unwrap();
        let secret = Keys::generate();
        let role = crate::db::nip17_keys::WrapRole::Recipient;
        crate::db::nip17_keys::store_wrap_key(&wrap.id, &rumor.id.unwrap(), &to, role, secret.secret_key(), &[]).unwrap();
        crate::db::nip17_keys::stash_resend_payload(&wrap.id, pending_id, &wrap, rumor).unwrap();
        wrap.id
    }

    async fn stored(id: &str) -> Option<Message> {
        crate::db::events::get_message_by_id(id).await.unwrap().map(|(_, m)| m)
    }

    #[tokio::test]
    async fn a_quit_mid_send_leaves_a_failed_message() {
        let (_tmp, _guard) = account();
        keep_pending(&Kept, PEER, &pending("pending-1")).await;
        restart().await;
        let back = stored("pending-1").await.expect("kept");
        assert!(back.failed && !back.pending);
        assert_eq!((back.content.as_str(), back.at), ("quit me", 1_800_000_000_123));
    }

    #[tokio::test]
    async fn a_send_still_running_is_left_alone() {
        let (_tmp, _guard) = account();
        keep_pending(&Kept, PEER, &pending("pending-2")).await;
        recover_unsent().await.unwrap();
        let back = stored("pending-2").await.unwrap();
        assert!(back.pending && !back.failed);
    }

    #[tokio::test]
    async fn a_quit_before_the_relay_answered_keeps_the_same_wrap_to_retry() {
        let (_tmp, _guard) = account();
        let (_me, rumor) = rumor();
        keep_pending(&Kept, PEER, &pending("pending-3")).await;
        let wrap_id = stash("pending-3", &rumor);
        restart().await;
        assert!(stored("pending-3").await.unwrap().failed);
        // Relays drop a duplicate of the same event, so a retry can't post twice.
        let kept = crate::db::nip17_keys::get_resend_payload_by_pending("pending-3").unwrap().unwrap();
        assert_eq!(kept.wrap_event.id, wrap_id);
    }

    #[tokio::test]
    async fn a_quit_between_saving_the_sent_copy_and_dropping_the_pending_one_leaves_one() {
        let (_tmp, _guard) = account();
        let (_me, rumor) = rumor();
        let sent_id = rumor.id.unwrap().to_hex();
        keep_pending(&Kept, PEER, &pending("pending-4")).await;
        stash("pending-4", &rumor);
        let sent = Message { id: sent_id.clone(), pending: false, ..pending("pending-4") };
        crate::db::events::save_message(PEER, &sent).await.unwrap();
        restart().await;
        assert!(stored("pending-4").await.is_none());
        let back = stored(&sent_id).await.unwrap();
        assert!(!back.failed && !back.pending);
    }

    #[tokio::test]
    async fn a_sent_message_replaces_its_pending_row() {
        let (_tmp, _guard) = account();
        let (_me, rumor) = rumor();
        let sent_id = rumor.id.unwrap().to_hex();
        keep_pending(&Kept, PEER, &pending("pending-5")).await;
        let sent = Message { id: sent_id.clone(), pending: false, ..pending("pending-5") };
        settle_pending(&Kept, PEER, "pending-5", Some(&sent)).await;
        restart().await;
        assert!(stored("pending-5").await.is_none());
        assert!(!stored(&sent_id).await.unwrap().failed);
    }

    #[tokio::test]
    async fn a_pending_message_is_sealed_on_disk() {
        let (_tmp, _guard) = account();
        struct Clear;
        impl Drop for Clear {
            fn drop(&mut self) {
                crate::state::set_encryption_enabled(false);
                crate::state::ENCRYPTION_KEY.clear(&[]);
            }
        }
        let _clear = Clear;
        crate::state::ENCRYPTION_KEY.set([0x33; 32], &[]);
        crate::state::set_encryption_enabled(true);
        keep_pending(&Kept, PEER, &pending("pending-6")).await;
        let raw: String = crate::db::get_db_connection_guard_static()
            .unwrap()
            .query_row("SELECT unpack(content) FROM events WHERE id = 'pending-6'", [], |r| r.get(0))
            .unwrap();
        assert!(!raw.is_empty() && !raw.contains("quit me"));
    }

    #[tokio::test]
    async fn a_caller_that_does_not_ask_saves_nothing() {
        let (_tmp, _guard) = account();
        keep_pending(&NoOpSendCallback, PEER, &pending("pending-7")).await;
        assert!(stored("pending-7").await.is_none());
    }

    const CHANNEL: &str = "4c2b0f6d9a1e3b7c5d8f2a4e6c9b1d3f5a7e9c2b4d6f8a1c3e5b7d9f2a4c6e8b";

    fn signed_as(at_ms: u64) -> String {
        let rumor = "ab".repeat(32);
        link_rumor(CHANNEL, at_ms, &rumor);
        rumor
    }

    #[tokio::test]
    async fn a_quit_mid_channel_send_leaves_a_failed_message() {
        let (_tmp, _guard) = account();
        let id = "cd".repeat(32);
        keep_pending(&Kept, CHANNEL, &pending(&id)).await;
        keep_pending(&Kept, CHANNEL, &pending("pending-8")).await;
        restart().await;
        for id in [id.as_str(), "pending-8"] {
            let back = stored(id).await.expect("kept");
            assert!(back.failed && !back.pending);
        }
    }

    #[tokio::test]
    async fn a_signed_channel_send_comes_back_as_the_message_it_was_signed_as() {
        let (_tmp, _guard) = account();
        keep_pending(&Kept, CHANNEL, &pending("pending-9")).await;
        publishing_at(&Kept, CHANNEL, "pending-9", 42);
        let rumor = signed_as(42);
        let wrap = EventBuilder::new(Kind::GiftWrap, "wrap").finalize(&Keys::generate()).unwrap();
        crate::db::set_sql_setting(format!("unconfirmed_wrap:{rumor}"), wrap.as_json()).unwrap();
        restart().await;
        assert!(stored("pending-9").await.is_none());
        let back = stored(&rumor).await.expect("renamed");
        assert!(back.failed && !back.pending);
    }

    #[tokio::test]
    async fn a_channel_send_a_relay_took_leaves_no_second_copy() {
        let (_tmp, _guard) = account();
        let msg = pending("pending-10");
        keep_pending(&Kept, CHANNEL, &msg).await;
        let rumor = signed_as(msg.at);
        restart().await;
        assert!(stored("pending-10").await.is_none() && stored(&rumor).await.is_none());
    }

    #[tokio::test]
    async fn a_channel_message_a_relay_took_comes_back_as_sent() {
        let (_tmp, _guard) = account();
        let id = "12".repeat(32);
        let msg = pending(&id);
        keep_pending(&Kept, CHANNEL, &msg).await;
        link_rumor(CHANNEL, msg.at, &id);
        restart().await;
        let back = stored(&id).await.unwrap();
        assert!(!back.failed && !back.pending);
    }

    #[tokio::test]
    async fn only_a_waiting_row_records_its_rumor() {
        let (_tmp, _guard) = account();
        link_rumor(CHANNEL, 7, &"34".repeat(32));
        assert!(crate::db::get_sql_setting(unsent_rumor_key(CHANNEL, 7)).unwrap().is_none());
    }

    #[tokio::test]
    async fn a_settled_row_keeps_its_own_id() {
        let (_tmp, _guard) = account();
        let id = "ef".repeat(32);
        keep_pending(&Kept, CHANNEL, &pending(&id)).await;
        let sent = Message { pending: false, ..pending(&id) };
        settle_pending(&Kept, CHANNEL, &id, Some(&sent)).await;
        restart().await;
        assert!(!stored(&id).await.unwrap().failed);
    }
}

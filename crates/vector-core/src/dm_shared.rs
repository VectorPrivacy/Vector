//! Settings both people in a DM share. Each change is a kind-30078 rumor under its own `d` tag,
//! gift-wrapped to the other person and to our own devices, with a system line in the chat.
//!
//! Self-Destruct Timer: `["d","vector-timer"]`, `["timer",<secs>]` (0 = off), `["p",<peer>]`,
//! `["ms",<0..999>]`. The newest change wins, ties by rumor id.
//!
//! Pins: `["d","vector-pin"]`, `["e",<message>]`, `["pin","1"|"0"]`, plus the message's own
//! `["expiration",<secs>]` if it has one. Merged per message (see [`crate::dm_pins`]).

use std::sync::Arc;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};

use crate::event_ext::FinalizeUnsignedWithId;
use crate::stored_event::{event_kind, SystemEventType};
use crate::tags::TagsExt;

const TIMER_D: &str = "vector-timer";
pub(crate) const PIN_D: &str = "vector-pin";

/// The shortest timer either side may impose on the other.
pub const MIN_TIMER_SECS: u64 = 10;

/// How far ahead of our clock a change may be dated: a later one would win forever.
const FUTURE_GRACE_SECS: u64 = 10 * 60;

const STAMP_PREFIX: &str = "dm_timer_at:";
const HELD_PREFIX: &str = "dm_timer_held:";

/// One change to something a DM's two people share.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Change {
    /// The Self-Destruct Timer in seconds, 0 = off.
    Timer(u64),
    /// A message pinned or unpinned; `until` is its own expiry (unix secs).
    Pin { target: String, on: bool, until: Option<u64> },
}

impl Change {
    /// The change a DM's application-data rumor carries. `None` for any other rumor, and for a
    /// value nobody can have picked.
    pub fn from_tags(tags: &Tags, created_at: u64) -> Option<Change> {
        if created_at > crate::clock::now_secs() + FUTURE_GRACE_SECS {
            return None;
        }
        match tags.find_kind("d")?.content()? {
            TIMER_D => tags.find_kind("timer")?.content()?.parse().ok().filter(|s| valid_timer(*s)).map(Change::Timer),
            PIN_D => {
                let target = tags.find_kind("e")?.content()?.to_string();
                let on = match tags.find_kind("pin")?.content()? {
                    "1" => true,
                    "0" => false,
                    _ => return None,
                };
                let until = tags.find_kind("expiration").and_then(|t| t.content()).and_then(|s| s.parse().ok());
                crate::dm_pins::is_message_id(&target).then_some(Change::Pin { target, on, until })
            }
            _ => None,
        }
    }
}

fn valid_timer(secs: u64) -> bool {
    secs == 0 || (MIN_TIMER_SECS..=crate::community::v2::community::MAX_TIMER_SECS).contains(&secs)
}

/// Which change set a value: later wins.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Stamp {
    pub at_ms: u64,
    pub id: String,
}

fn stored_stamp(chat_npub: &str) -> Option<Stamp> {
    let raw = crate::db::settings::get_sql_setting(format!("{STAMP_PREFIX}{chat_npub}")).ok()??;
    serde_json::from_str(&raw).ok()
}

/// When the chat's shared timer was last changed, in ms. `None` if it never was.
pub fn timer_changed_at(chat_npub: &str) -> Option<u64> {
    stored_stamp(chat_npub).map(|s| s.at_ms)
}

fn write_timer(chat_npub: &str, secs: u64, stamp: Option<&Stamp>) -> Result<(), String> {
    crate::self_destruct::set_chat_duration_secs(chat_npub, Some(secs))?;
    let key = format!("{STAMP_PREFIX}{chat_npub}");
    match stamp {
        Some(stamp) => {
            let json = serde_json::to_string(stamp).map_err(|e| e.to_string())?;
            crate::db::settings::set_sql_setting(key, json)
        }
        None => crate::db::settings::remove_setting(&key),
    }
}

/// Take the timer if `stamp` beats the one in force, and tell the UI.
fn adopt_timer(chat_npub: &str, secs: u64, stamp: &Stamp) -> Result<bool, String> {
    if stored_stamp(chat_npub).is_some_and(|held| held >= *stamp) {
        return Ok(false);
    }
    write_timer(chat_npub, secs, Some(stamp))?;
    emit_timer(chat_npub, secs);
    Ok(true)
}

fn emit_timer(chat_npub: &str, secs: u64) {
    crate::traits::emit_event("dm_timer_changed", &serde_json::json!({ "chat_id": chat_npub, "secs": secs }));
}

fn my_npub() -> Result<String, String> {
    crate::state::my_public_key()
        .and_then(|pk| pk.to_bech32().ok())
        .ok_or_else(|| "Not logged in".to_string()) // i18n-exempt: developer error
}

/// A shared-change rumor for `chat_npub`, dated `at_ms`.
pub fn rumor(chat_npub: &str, d: &str, extra: Vec<Tag>, at_ms: u64) -> Result<UnsignedEvent, String> {
    let my_pk = crate::state::my_public_key().ok_or("Not logged in")?; // i18n-exempt: developer error
    let peer = PublicKey::from_bech32(chat_npub).map_err(|e| format!("Invalid npub: {e}"))?; // i18n-exempt: developer error
    Ok(EventBuilder::new(Kind::Custom(event_kind::APPLICATION_SPECIFIC), "")
        .tag(Tag::identifier(d))
        // Files our own devices' copy under this chat rather than the self-chat.
        .tag(Tag::public_key(peer))
        .tag(Tag::custom("ms", [(at_ms % 1000).to_string()]))
        .tags(extra)
        .custom_created_at(Timestamp::from_secs(at_ms / 1000))
        .finalize_unsigned_with_id(my_pk))
}

/// Gift-wrap a shared change to the other person and our own devices.
pub async fn deliver(chat_npub: &str, rumor: UnsignedEvent) -> Result<(), String> {
    let config = crate::sending::SendConfig {
        max_send_attempts: 3,
        retry_delay: std::time::Duration::from_secs(2),
        self_send: true,
        ..Default::default()
    };
    let pending_id = format!("pending-shared-{}", rumor.id.ok_or("Rumor has no id")?.to_hex()); // i18n-exempt: developer error
    crate::sending::send_rumor_dm(chat_npub, &pending_id, rumor, &config, Arc::new(crate::sending::NoOpSendCallback))
        .await
        .map(|_| ())
}

/// The chat's system line for a change `by` someone. One row per rumor, however often it arrives.
pub async fn note_line(chat_npub: &str, event_id: &str, kind: SystemEventType, by: &str, at_ms: u64, extra: Vec<Vec<String>>) {
    let timer = extra.iter().find(|t| t.len() >= 2 && t[0] == "timer").map(|t| t[1].clone());
    match crate::db::events::save_system_event_tagged(event_id, chat_npub, kind, by, at_ms / 1000, extra).await {
        Ok(true) => crate::traits::emit_event("system_event", &serde_json::json!({
            "conversation_id": chat_npub,
            "event_id": event_id,
            "event_type": kind.as_u8(),
            "member_pubkey": by,
            "timer": timer,
            "created_at_ms": at_ms,
        })),
        Ok(false) => {}
        Err(e) => crate::log_warn!("[DM] system line for {chat_npub} failed: {e}"),
    }
}

async fn note_timer(chat_npub: &str, secs: u64, by: &str, stamp: &Stamp) {
    let tags = vec![vec!["timer".to_string(), secs.to_string()]];
    note_line(chat_npub, &stamp.id, SystemEventType::TimerChanged, by, stamp.at_ms, tags).await;
}

/// Set a DM's Self-Destruct Timer for both people; `None` or 0 turns it off. It covers
/// messages sent from now on. Fails without changing anything if the change can't be sent.
pub async fn set_timer(chat_npub: &str, secs: Option<u64>) -> Result<(), String> {
    // One account for the whole publish, whoever logs in meanwhile.
    let chat_npub = chat_npub.to_string();
    crate::db::scoped(async move {
        let chat_npub = chat_npub.as_str();
        let secs = secs.unwrap_or(0);
        if !valid_timer(secs) {
            return Err("That Self-Destruct Timer isn't supported".to_string()); // i18n-exempt: developer error
        }
        let me = my_npub()?;
        // Notes to self have nobody to tell.
        if chat_npub == me {
            return crate::self_destruct::set_chat_duration_secs(chat_npub, Some(secs));
        }
        let before = stored_stamp(chat_npub);
        let was = crate::self_destruct::chat_duration_secs(chat_npub).unwrap_or(0);
        if was == secs && before.is_some() {
            return Ok(());
        }
        // Past the change it replaces, even from a device whose clock is behind.
        let at_ms = crate::clock::now_ms().max(before.as_ref().map_or(0, |s| s.at_ms + 1));
        let rumor = rumor(chat_npub, TIMER_D, vec![Tag::custom("timer", [secs.to_string()])], at_ms)?;
        let stamp = Stamp { at_ms, id: rumor.id.ok_or("Rumor has no id")?.to_hex() }; // i18n-exempt: developer error
        // In force at once, so a message sent while this is still publishing carries it.
        write_timer(chat_npub, secs, Some(&stamp))?;
        let sent = deliver(chat_npub, rumor).await;
        if let Err(e) = sent {
            if stored_stamp(chat_npub).as_ref() == Some(&stamp) {
                write_timer(chat_npub, was, before.as_ref())?;
                emit_timer(chat_npub, was);
            }
            return Err(e);
        }
        let _ = crate::db::settings::remove_setting(&format!("{HELD_PREFIX}{chat_npub}"));
        note_timer(chat_npub, secs, &me, &stamp).await;
        Ok(())
    })
    .await
}

#[derive(Serialize, Deserialize)]
struct HeldTimer {
    secs: u64,
    stamp: Stamp,
}

fn held_timer(chat_npub: &str) -> Option<HeldTimer> {
    let raw = crate::db::settings::get_sql_setting(format!("{HELD_PREFIX}{chat_npub}")).ok()??;
    serde_json::from_str(&raw).ok()
}

/// Whether a change from `sender` must wait: a stranger sets nothing on us before we
/// answer or accept.
async fn held_back(chat_npub: &str, sender_npub: &str) -> bool {
    crate::requests::shielded()
        && my_npub().is_ok_and(|me| me != sender_npub)
        && crate::state::STATE.lock().await.dm_unanswered(chat_npub)
}

/// A change that arrived in the DM with `chat_npub`, from them or from another of our devices.
pub async fn apply(chat_npub: &str, sender_npub: &str, event_id: &str, at_ms: u64, change: Change) {
    let stamp = Stamp { at_ms, id: event_id.to_string() };
    match change {
        // Notes to self have no shared timer.
        Change::Timer(_) if my_npub().is_ok_and(|me| me == chat_npub) => {}
        Change::Timer(secs) => {
            note_timer(chat_npub, secs, sender_npub, &stamp).await;
            if held_back(chat_npub, sender_npub).await {
                let newer = held_timer(chat_npub).is_none_or(|h| h.stamp < stamp);
                if let Some(json) = serde_json::to_string(&HeldTimer { secs, stamp }).ok().filter(|_| newer) {
                    let _ = crate::db::settings::set_sql_setting(format!("{HELD_PREFIX}{chat_npub}"), json);
                }
            } else if let Err(e) = adopt_timer(chat_npub, secs, &stamp) {
                crate::log_warn!("[DM] timer for {chat_npub} failed to apply: {e}");
            }
        }
        Change::Pin { target, on, until } => {
            let op = crate::dm_pins::PinOp { target: &target, on, at_ms, rumor_id: event_id, until };
            crate::dm_pins::apply(chat_npub, sender_npub, &op).await;
        }
    }
}

/// What a request held, applied once it's answered or accepted. Safe to call for any chat.
pub async fn release_held(chat_npub: &str) {
    let Some(held) = held_timer(chat_npub) else { return };
    if crate::requests::shielded() && crate::state::STATE.lock().await.dm_unanswered(chat_npub) {
        return;
    }
    if adopt_timer(chat_npub, held.secs, &held.stamp).is_ok() {
        let _ = crate::db::settings::remove_setting(&format!("{HELD_PREFIX}{chat_npub}"));
    }
}

/// Whether a message of theirs, sent after the timer was set, will outlive it: their app
/// doesn't share the timer.
pub fn outlives_timer(secs: u64, changed_at_ms: u64, sent_at_ms: u64, expiration: Option<u64>) -> bool {
    // Slack for a message written as the change was on its way, and for clocks and uploads.
    const IN_FLIGHT_MS: u64 = 30 * 1000;
    const SLACK_SECS: u64 = 5 * 60;
    secs > 0
        && sent_at_ms > changed_at_ms.saturating_add(IN_FLIGHT_MS)
        && expiration.is_none_or(|e| e > sent_at_ms / 1000 + secs + SLACK_SECS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(d: &str, timer: &str) -> Tags {
        Tags::from_list(vec![Tag::identifier(d), Tag::custom("timer", [timer.to_string()])])
    }

    #[test]
    fn only_a_pickable_timer_is_read() {
        let now = crate::clock::now_secs();
        let read = |v: &str| Change::from_tags(&tags(TIMER_D, v), now);
        assert_eq!(read("0"), Some(Change::Timer(0)));
        assert_eq!(read("3600"), Some(Change::Timer(3600)));
        for silly in ["1", "9", "-5", "soon", "18446744073709551615", "99999999999"] {
            assert_eq!(read(silly), None, "{silly}");
        }
        assert_eq!(Change::from_tags(&tags("vector-wallpaper", "3600"), now), None);
        assert_eq!(Change::from_tags(&tags(TIMER_D, "3600"), now + 86_400), None, "dated ahead");
    }

    #[test]
    fn a_message_without_the_timer_shows_only_once_the_change_has_reached_them() {
        let at = 1_700_000_000_000;
        assert!(!outlives_timer(3600, at, at - 1, None), "sent before");
        assert!(!outlives_timer(3600, at, at + 5_000, None), "crossed in flight");
        assert!(outlives_timer(3600, at, at + 60_000, None));
        assert!(!outlives_timer(3600, at, at + 60_000, Some(at / 1000 + 60 + 3600)), "follows it");
        assert!(!outlives_timer(3600, at, at + 60_000, Some(at / 1000 + 70)), "shorter is fine");
        assert!(outlives_timer(3600, at, at + 60_000, Some(at / 1000 + 90 * 86_400)), "much longer");
        assert!(!outlives_timer(0, at, at + 60_000, None), "timer off");
    }

    #[tokio::test]
    async fn the_newest_change_wins_in_any_order_and_a_request_holds_it() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = tempfile::tempdir().unwrap();
        let me = Keys::generate();
        let account = me.public_key().to_bech32().unwrap();
        crate::db::close_database();
        crate::db::set_app_data_dir(tmp.path().to_path_buf());
        std::fs::create_dir_all(tmp.path().join(&account)).unwrap();
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        crate::state::set_my_public_key(me.public_key());
        let peer = Keys::generate().public_key().to_bech32().unwrap();
        let now = |c: &str| crate::self_destruct::chat_duration_secs(c);
        let ids = |n: u8| crate::simd::hex::bytes_to_hex_32(&[n; 32]);

        apply(&peer, &account, &ids(2), 2_000, Change::Timer(60)).await;
        apply(&peer, &account, &ids(1), 1_000, Change::Timer(3600)).await;
        assert_eq!(now(&peer), Some(60), "an older change arriving late");
        apply(&peer, &account, &ids(3), 3_000, Change::Timer(0)).await;
        assert_eq!(now(&peer), None);
        apply(&peer, &account, &ids(2), 2_000, Change::Timer(60)).await;
        assert_eq!(now(&peer), None, "a replay after it was turned off");
        let lines = crate::db::events::get_system_events_for_chat(&peer).unwrap();
        assert_eq!(lines.len(), 3, "one line per change");

        let stranger = Keys::generate().public_key().to_bech32().unwrap();
        crate::requests::enable_shield();
        apply(&stranger, &stranger, &ids(4), 4_000, Change::Timer(10)).await;
        assert_eq!(now(&stranger), None, "held until accepted");
        release_held(&stranger).await;
        assert_eq!(now(&stranger), None, "still unanswered");
        {
            let mut state = crate::state::STATE.lock().await;
            state.create_dm_chat(&stranger);
            let chat = state.chats.iter_mut().find(|c| c.id == stranger).unwrap();
            chat.metadata.insert(crate::chat::ACCEPTED_KEY, "true".into());
        }
        release_held(&stranger).await;
        assert_eq!(now(&stranger), Some(10));
    }
}

//! Sealed push, Vector's half of it: the tickets this device hands its contacts, the tickets
//! contacts hand us, and the notification a delivered DM sends to the recipient's devices.
//! The protocol is the `vector-push` crate.

use std::collections::HashMap;
use std::sync::Arc;

use nostr_sdk::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
pub use vector_push::ticket::TicketList;
pub use vector_push::{Notice, Ticket};

use crate::db::settings::{get_sql_setting, remove_setting, set_sql_setting};
use crate::event_ext::FinalizeUnsignedWithId;
use crate::tags::TagsExt;
use crate::ClientRelayExt;
use crate::state::{my_public_key, nostr_client, STATE};

/// This device's push subscription, as the browser (or a distributor) made it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    /// Names the subscription in every ticket: a new one replaces the old at each contact.
    pub id: String,
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
    /// The VAPID private key the subscription was made with.
    pub vapid: String,
    pub origin: String,
}

/// Make `dev` this account's push subscription, then hand its ticket to every recent contact
/// that lacks the current one, spaced out: a burst of wraps at once ties every recipient to
/// the sender. Every contact still holding an older one is sent it too.
pub async fn adopt(dev: Device) -> Result<(), String> {
    let version = ticket_version(&dev);
    let former_id = device().map(|d| d.id);
    set_device(dev).await?;
    let mut targets = recent_contacts().await;
    prepare(&targets).await?;
    // By what they hold, not by whether this call moved it: a pass cut short is finished later.
    let issued = load_issued();
    let mut former: Vec<String> = issued
        .into_iter()
        .filter(|(n, i)| !i.sent.is_empty() && i.sent != version && !targets.contains(n))
        .map(|(n, _)| n)
        .collect();
    former.sort();
    targets.extend(former);
    crate::db::spawn_bound(async move {
        // One pass at a time: a second waits, then finds its contacts already current.
        let _pass = sharing().lock_owned().await;
        for npub in targets {
            match share_with(&npub).await {
                Ok(true) => crate::rt::time::sleep(std::time::Duration::from_millis(1500)).await,
                Ok(false) => {}
                Err(e) => crate::log_net_fail!("[Push] ticket to {}: {}", npub, e),
            }
        }
    });
    crate::community::bells::busy::note_phone(former_id.as_deref());
    crate::push_desk::phone_changed();
    // Mutes and blocks made on another device, or before this one turned push on.
    controls_changed();
    // A woken phone with no app open keeps nothing else up to date, but its address has to be.
    if !crate::community::bells::started() {
        crate::db::spawn_bound(crate::community::bells::phone::refresh_all());
    }
    Ok(())
}

struct SharingPass;
fn sharing() -> Arc<tokio::sync::Mutex<()>> {
    crate::db::current_session().scoped::<SharingPass, _>()
}

/// The DM contacts written to most recently, from any of this account's devices: a reply sent
/// from another device still earns this one's ticket.
async fn recent_contacts() -> Vec<String> {
    let state = STATE.lock().await;
    let mut chats: Vec<(u64, String)> = state
        .chats
        .iter()
        .filter(|c| matches!(c.chat_type(), crate::ChatType::DirectMessage) && !c.is_unanswered())
        .filter(|c| !state.get_profile(c.id()).is_some_and(|p| p.flags.is_blocked()))
        .map(|c| (c.last_message_time().unwrap_or(0), c.id().clone()))
        .collect();
    chats.sort_by(|a, b| b.0.cmp(&a.0));
    chats.into_iter().take(RECENT_CONTACTS).map(|(_, id)| id).collect()
}

/// A push this device received, checked against what it issued: the contact it came from and
/// what it says, or None when no contact of this account holds that handle or the MAC is wrong.
pub fn receive(message: &[u8]) -> Option<(String, Notice)> {
    let v: serde_json::Value = serde_json::from_slice(message).ok()?;
    let d = &v["notification"]["data"];
    let notice = Notice {
        h: d["h"].as_str()?.to_string(),
        kind: d["k"].as_str()?.to_string(),
        msg: d["m"].as_str()?.to_string(),
        ts: d["t"].as_u64()?,
        text: d["x"].as_str().unwrap_or_default().to_string(),
    };
    let mac = d["a"].as_str()?;
    let issued = load_issued();
    let (npub, i) = issued.iter().find(|(_, i)| i.h == notice.h)?;
    let mk = crate::simd::hex::hex_to_bytes_32_checked(&i.mk)?;
    if notice.mac(&mk).ok()? != mac {
        return None;
    }
    // Locked, the store can't say who a hidden contact is; the keystore's list can, by handle.
    let npub = if crate::db::hide::is_hidden(npub) { crate::lock_names::holder(&notice.h)? } else { npub.clone() };
    Some((npub, notice))
}

/// What this device minted for one contact.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Issued {
    cap: String,
    h: String,
    mk: String,
    /// The device id this contact last received a ticket for.
    #[serde(default)]
    sent: String,
    /// The hold last confirmed at the pusher, unix seconds (0 = none).
    #[serde(default)]
    held: u64,
}

const DEVICE_KEY: &str = "push_device";
const ISSUED_KEY: &str = "push_issued";
const HELD_KEY: &str = "push_held";
/// A contact keeps at most this many devices' tickets.
const MAX_TICKETS_PER_CONTACT: usize = 8;
/// Upper bound of the random wait between delivering a DM and asking for its push.
const SEND_JITTER_MS: u64 = 4000;
/// How long a push service holds a notification for a device that is offline.
const TTL: u32 = 2 * 24 * 3600;
/// A ring is worth nothing once the call stops ringing.
#[cfg(feature = "calls")]
const CALL_TTL: u32 = 60;

/// Contacts checked for a current ticket each time this device's subscription is adopted (on
/// enabling and every sign-in). Everyone else gets one with this device's next message to them.
const RECENT_CONTACTS: usize = 60;

/// Serialises the read-modify-write of the three JSON settings.
struct PushLock;
fn lock() -> Arc<tokio::sync::Mutex<()>> {
    crate::db::current_session().scoped::<PushLock, _>()
}

fn load<T: DeserializeOwned + Default>(key: &str) -> T {
    get_sql_setting(key.into()).ok().flatten().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save<T: Serialize>(key: &str, value: &T) -> Result<(), String> {
    set_sql_setting(key.into(), serde_json::to_string(value).map_err(|e| e.to_string())?)?;
    if key == ISSUED_KEY {
        crate::lock_names::touched();
    }
    Ok(())
}

/// The tickets this device issued, by contact. Stored with each contact hidden; a locked store
/// gives the hidden form, which [`save_issued`] writes back as it is.
fn load_issued() -> HashMap<String, Issued> {
    load::<HashMap<String, Issued>>(ISSUED_KEY).into_iter().map(|(npub, i)| (crate::db::hide::show_text(&npub), i)).collect()
}

fn save_issued(issued: &HashMap<String, Issued>) -> Result<(), String> {
    // Hidden before the write lock, so a PIN change must wait.
    let _seal = crate::crypto::gate::sealing();
    let hidden = issued
        .iter()
        .map(|(npub, i)| Ok((crate::db::hide::hide_text(npub)?, i)))
        .collect::<Result<HashMap<_, _>, String>>()?;
    save(ISSUED_KEY, &hidden)
}

/// The contacts holding a ticket for this device, the only ones whose pushes it can name, each
/// with the handle a push names them by.
pub(crate) fn ticket_holders() -> HashMap<String, String> {
    load_issued().into_iter().map(|(npub, i)| (npub, i.h)).collect()
}

fn random_hex<const N: usize>() -> String {
    use rand::RngCore;
    let mut b = [0u8; N];
    rand::thread_rng().fill_bytes(&mut b);
    crate::simd::hex::bytes_to_hex_string(&b)
}

// ============================================================================
// This device: receiving notifications
// ============================================================================

pub fn device() -> Option<Device> {
    load::<Option<Device>>(DEVICE_KEY)
}

/// Adopt this device's subscription. Contacts holding a ticket for an older one get the new
/// one the next time we write to them.
pub async fn set_device(device: Device) -> Result<(), String> {
    let _g = lock().lock_owned().await;
    save(DEVICE_KEY, &Some(device))
}

/// Notifications off: tell every contact holding our ticket to forget it.
pub async fn disable() -> Result<(), String> {
    let (old, issued) = {
        let _g = lock().lock_owned().await;
        let old = device();
        let issued = load_issued();
        remove_setting(DEVICE_KEY)?;
        remove_setting(ISSUED_KEY)?;
        (old, issued)
    };
    let Some(old) = old else { return Ok(()) };
    crate::community::bells::busy::note_phone(Some(&old.id));
    crate::push_desk::phone_changed();
    crate::db::spawn_bound(crate::community::bells::phone::withdraw(old.clone()));
    let holders: Vec<String> = issued.into_iter().filter(|(_, i)| i.sent.starts_with(&old.id)).map(|(npub, _)| npub).collect();
    crate::db::spawn_bound(async move {
        let list = TicketList { v: 1, tickets: vec![], revoked: vec![old.id] };
        for npub in holders {
            if let Err(e) = send_list(&npub, &list).await {
                crate::log_net_fail!("[Push] revoking at {}: {}", npub, e);
            }
        }
    });
    Ok(())
}

/// Hand this device's ticket to `npub` unless they already hold the current one.
/// Returns whether a ticket was sent.
pub async fn share_with(npub: &str) -> Result<bool, String> {
    let Some(device) = device() else { return Ok(false) };
    if my_public_key().and_then(|pk| pk.to_bech32().ok()).as_deref() == Some(npub) || is_blocked(npub).await {
        return Ok(false);
    }
    let ticket = {
        let _g = lock().lock_owned().await;
        let mut issued = load_issued();
        let version = ticket_version(&device);
        if issued.get(npub).is_some_and(|i| i.sent == version) {
            return Ok(false);
        }
        let fresh = !issued.contains_key(npub);
        let entry = issued.entry(npub.to_string()).or_insert_with(new_issued);
        let ticket = mint(&device, npub, entry)?;
        save_issued(&issued)?;
        if fresh {
            crate::emit_event("push_contacts_changed", &serde_json::json!({}));
            // Someone muted before they ever held a ticket starts out held.
            controls_changed();
        }
        ticket
    };
    send_list(npub, &TicketList { v: 1, tickets: vec![ticket], revoked: vec![] }).await?;
    let _g = lock().lock_owned().await;
    let mut issued = load_issued();
    if let Some(i) = issued.get_mut(npub) {
        i.sent = ticket_version(&device);
    }
    save_issued(&issued)?;
    crate::log_net_info!("[Push] ticket handed to {}", npub);
    Ok(true)
}

fn new_issued() -> Issued {
    Issued { cap: random_hex::<16>(), h: random_hex::<8>(), mk: random_hex::<32>(), sent: String::new(), held: 0 }
}

/// Make the handles and keys for these contacts now, so the device's service worker knows
/// them before their tickets have even gone out.
pub async fn prepare(npubs: &[String]) -> Result<(), String> {
    let _g = lock().lock_owned().await;
    let mut issued = load_issued();
    for npub in npubs {
        issued.entry(npub.clone()).or_insert_with(new_issued);
    }
    save_issued(&issued)
}

/// What a contact's ticket must match to be current: this subscription, at this pusher, on
/// these relays. Any change re-issues tickets with the next message to each contact.
fn ticket_version(device: &Device) -> String {
    let (key, relays) = pusher();
    format!("{}|{}|{}|{}", device.id, &key[..16], relays.join(","), crate::push_desk::ticket_mark())
}

/// The pusher tickets name. A build can point at its own (`VECTOR_PUSHER`, a hex pubkey,
/// and `VECTOR_PUSHER_RELAYS`, comma separated).
pub(crate) fn pusher() -> (&'static str, Vec<String>) {
    let key = option_env!("VECTOR_PUSHER").unwrap_or(vector_push::DEFAULT_PUSHER);
    let relays = match option_env!("VECTOR_PUSHER_RELAYS") {
        Some(r) => r.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        None => vector_push::DEFAULT_PUSHER_RELAYS.iter().map(|r| r.to_string()).collect(),
    };
    (key, relays)
}

fn mint(device: &Device, npub: &str, issued: &Issued) -> Result<Ticket, String> {
    let (key, relays) = pusher();
    let pusher = PublicKey::from_hex(key).map_err(|e| e.to_string())?;
    let (desk, who) = crate::push_desk::labels(npub);
    let cap = vector_push::Capability { endpoint: device.endpoint.clone(), vapid: device.vapid.clone(), cap: issued.cap.clone(), desk, who };
    Ok(Ticket {
        id: device.id.clone(),
        pusher: key.to_string(),
        relays,
        sealed: vector_push::ticket::seal(&pusher, &cap).map_err(|e| e.to_string())?,
        p256dh: device.p256dh.clone(),
        auth: device.auth.clone(),
        origin: device.origin.clone(),
        h: issued.h.clone(),
        mk: issued.mk.clone(),
    })
}

async fn send_list(npub: &str, list: &TicketList) -> Result<(), String> {
    let client = nostr_client().ok_or("Not connected")?;
    let me = my_public_key().ok_or("Not logged in")?;
    let to = PublicKey::from_bech32(npub).map_err(|e| e.to_string())?;
    let rumor = EventBuilder::new(Kind::ApplicationSpecificData, serde_json::to_string(list).map_err(|e| e.to_string())?)
        .tag(Tag::public_key(to))
        .tag(Tag::identifier(vector_push::TICKET_RUMOR_D))
        .finalize_unsigned_with_id(me);
    let out = crate::inbox_relays::send_gift_wrap(&client, &to, rumor, []).await?;
    if out.success.is_empty() {
        return Err("no relay took the ticket".into());
    }
    Ok(())
}

/// Every contact holding a ticket, keyed by the handle a notice names them by: what the
/// device's service worker needs to name and verify a sender. `avatar` is the cached picture's
/// path, left out wherever a notification may not say who wrote.
pub async fn worker_contacts() -> serde_json::Value {
    let issued = {
        let _g = lock().lock_owned().await;
        load_issued()
    };
    let gate = crate::notify::StreamGate::load();
    let named = !matches!(crate::notify::ContentPrivacy::load(), crate::notify::ContentPrivacy::HideSender | crate::notify::ContentPrivacy::HideAll);
    let state = STATE.lock().await;
    let mut out = serde_json::Map::new();
    for (npub, i) in issued {
        let fallback = format!("{}…", &npub[..npub.len().min(12)]);
        let sender = crate::notify::sender(&state, &gate, &npub, &fallback);
        let avatar = sender.avatar.filter(|_| named);
        out.insert(i.h, serde_json::json!({ "npub": npub, "name": sender.name, "avatar": avatar, "mk": i.mk }));
    }
    serde_json::Value::Object(out)
}

// ============================================================================
// Holds: muted, blocked, or on screen right now
// ============================================================================

/// How long "I'm looking at this chat" holds pushes without being renewed. The page renews it
/// well inside this, and a lost release (the app frozen as it left) runs out on its own.
const VIEWING_LEASE: u64 = 45;

/// The chat on screen on this device, and until when that holds its pushes.
struct Viewing;
fn viewing_slot() -> Arc<std::sync::Mutex<Option<(String, u64)>>> {
    crate::db::current_session().scoped::<Viewing, _>()
}

fn now_secs() -> u64 {
    crate::clock::now_secs()
}

async fn is_blocked(npub: &str) -> bool {
    STATE.lock().await.get_profile(npub).is_some_and(|p| p.flags.is_blocked())
}

/// The chat on screen, or None once it isn't. Renewing the same chat extends its lease.
pub async fn viewing(npub: Option<String>) -> Result<(), String> {
    *viewing_slot().lock().unwrap() = npub.map(|n| (n, now_secs() + VIEWING_LEASE));
    reconcile_holds().await
}

/// How long `npub`'s pushes should be held: forever if blocked or muted indefinitely, until a
/// timed mute ends, or while their chat is on screen, whichever is longest.
async fn wanted_hold(npub: &str, now: u64) -> u64 {
    if is_blocked(npub).await {
        return vector_push::HOLD_FOREVER;
    }
    let mute = crate::notify::prefs(npub).mute_until;
    let muted = match mute {
        -1 => vector_push::HOLD_FOREVER,
        ms if ms > 0 && (ms / 1000) as u64 > now => (ms / 1000) as u64,
        _ => 0,
    };
    let seen = viewing_slot().lock().unwrap().as_ref().filter(|(n, until)| n == npub && *until > now).map_or(0, |(_, until)| *until);
    muted.max(seen)
}

/// Mutes, blocks or the chat on screen moved: bring the pusher's holds in line.
pub fn controls_changed() {
    if device().is_none() {
        return;
    }
    crate::community::bells::changed_everywhere();
    crate::db::spawn_bound(async {
        if let Err(e) = reconcile_holds().await {
            crate::log_net_fail!("[Push] holds not updated: {}", e);
        }
    });
}

/// Tell the pusher every hold that differs from what it last confirmed. A hold that ran out on
/// its own already matches "none", so expiry costs nothing.
pub async fn reconcile_holds() -> Result<(), String> {
    if device().is_none() {
        return Ok(());
    }
    let now = now_secs();
    let issued = {
        let _g = lock().lock_owned().await;
        load_issued()
    };
    let mut changes: Vec<(String, vector_push::Hold)> = Vec::new();
    for (npub, i) in &issued {
        let want = wanted_hold(npub, now).await;
        let have = if i.held != vector_push::HOLD_FOREVER && i.held <= now { 0 } else { i.held };
        if want != have {
            changes.push((npub.clone(), vector_push::Hold { c: i.cap.clone(), until: want }));
        }
    }
    if changes.is_empty() {
        return Ok(());
    }
    let (key, relays) = pusher();
    let pusher_pk = PublicKey::from_hex(key).map_err(|e| e.to_string())?;
    let event = vector_push::Control::new(changes.iter().map(|(_, h)| h.clone()).collect())
        .event(&pusher_pk)
        .map_err(|e| e.to_string())?;
    let client = nostr_client().ok_or("Not connected")?;
    publish(&client, &relays, &event).await?;
    let _g = lock().lock_owned().await;
    let mut issued = load_issued();
    for (npub, hold) in changes {
        if let Some(i) = issued.get_mut(&npub).filter(|i| i.cap == hold.c) {
            i.held = hold.until;
        }
    }
    save_issued(&issued)
}

// ============================================================================
// Contacts' devices: sending notifications
// ============================================================================

/// A contact's tickets arrived: keep them, replacing older ones for the same device.
pub(crate) async fn store_tickets(from_npub: &str, content: &str) {
    let Ok(list) = serde_json::from_str::<TicketList>(content) else { return };
    let _g = lock().lock_owned().await;
    let mut held: HashMap<String, Vec<Ticket>> = load(HELD_KEY);
    let entry = held.entry(from_npub.to_string()).or_default();
    entry.retain(|t| !list.revoked.contains(&t.id) && !list.tickets.iter().any(|n| n.id == t.id));
    for t in list.tickets {
        match t.validate() {
            Ok(()) => entry.push(t),
            Err(e) => crate::log_net_fail!("[Push] ticket from {} refused: {}", from_npub, e),
        }
    }
    if entry.len() > MAX_TICKETS_PER_CONTACT {
        let excess = entry.len() - MAX_TICKETS_PER_CONTACT;
        entry.drain(..excess);
    }
    if entry.is_empty() {
        held.remove(from_npub);
    }
    let count = held.get(from_npub).map_or(0, Vec::len);
    match save(HELD_KEY, &held) {
        Ok(()) => crate::log_net_info!("[Push] tickets from {}: {} device(s)", from_npub, count),
        Err(e) => crate::log_net_fail!("[Push] saving tickets: {}", e),
    }
    unticketed().lock().unwrap().remove(from_npub);
}

/// A DM reached `receiver_npub`: wake their devices, and hand them our own ticket if they
/// don't hold the current one.
pub(crate) fn after_delivery(receiver_npub: &str, rumor: &UnsignedEvent) {
    let receiver = receiver_npub.to_string();
    let notice = notice_for(rumor);
    crate::db::spawn_bound(async move {
        if let Some(notice) = notice {
            // A beat apart from the DM landing on the recipient's relays, so the two aren't
            // paired by arrival time alone.
            let jitter = rand::Rng::gen_range(&mut rand::thread_rng(), 0..SEND_JITTER_MS);
            crate::rt::time::sleep(std::time::Duration::from_millis(jitter)).await;
            notify(&receiver, &notice, TTL).await;
        }
        if let Err(e) = share_with(&receiver).await {
            crate::log_net_fail!("[Push] sharing ticket with {}: {}", receiver, e);
        }
    });
}

/// Our call is ringing `receiver`: their devices ring at once, unjittered, since a ring that
/// waits is a missed call.
#[cfg(feature = "calls")]
pub(crate) fn call_ringing(receiver_npub: &str, call_id: &str, video: bool) {
    let notice = call_notice(if video { "video_call" } else { "call" }, call_id);
    let receiver = receiver_npub.to_string();
    crate::db::spawn_bound(async move { notify(&receiver, &notice, CALL_TTL).await });
}

/// Our call stopped ringing unanswered.
#[cfg(feature = "calls")]
pub(crate) fn call_missed(receiver_npub: &str, call_id: &str) {
    let notice = call_notice("missed_call", call_id);
    let receiver = receiver_npub.to_string();
    crate::db::spawn_bound(async move { notify(&receiver, &notice, TTL).await });
}

#[cfg(feature = "calls")]
fn call_notice(kind: &str, call_id: &str) -> Notice {
    Notice { h: String::new(), kind: kind.into(), msg: call_id.into(), ts: now_secs() * 1000, text: String::new() }
}

fn notice_for(rumor: &UnsignedEvent) -> Option<Notice> {
    let (kind, text) = match rumor.kind {
        Kind::PrivateDirectMessage => ("dm", preview_text(&rumor.content)),
        k if k.as_u16() == 15 => {
            let mime = rumor.tags.find_kind("file-type").and_then(|t| t.content()).unwrap_or("");
            ("file", format!("Sent {}", file_label(mime)))
        }
        _ => return None,
    };
    Some(Notice {
        h: String::new(),
        kind: kind.into(),
        msg: rumor.id?.to_hex(),
        ts: rumor.created_at.as_secs() * 1000 + rumor.tags.find_kind("ms").and_then(|t| t.content()).and_then(|v| v.parse::<u64>().ok()).filter(|ms| *ms < 1000).unwrap_or(0),
        text,
    })
}

/// Plain text for a preview: markup and line breaks flattened, mentions left for the
/// receiver's own names. The notice is cut to fit later.
pub(crate) fn preview_text(content: &str) -> String {
    let flat: String = crate::notify::strip_ansi(content).split_whitespace().collect::<Vec<_>>().join(" ");
    flat.chars().take(600).collect()
}

pub(crate) fn file_label(mime: &str) -> &'static str {
    match mime {
        "image/gif" => "a GIF",
        m if m.starts_with("image/") => "a Picture",
        m if m.starts_with("video/") => "a Video",
        "audio/wav" | "audio/x-wav" => "a Voice Message",
        m if m.starts_with("audio/") => "an Audio Clip",
        _ => "a File",
    }
}

/// Contacts already reported as holding none of our tickets, so each is logged once a session.
struct Unticketed;
fn unticketed() -> Arc<std::sync::Mutex<std::collections::HashSet<String>>> {
    crate::db::current_session().scoped::<Unticketed, _>()
}

/// Contacts whose devices we already logged notifying this session.
struct Reported;
fn reported() -> Arc<std::sync::Mutex<std::collections::HashSet<String>>> {
    crate::db::current_session().scoped::<Reported, _>()
}

async fn notify(receiver: &str, notice: &Notice, ttl: u32) {
    let tickets: Vec<Ticket> = {
        let _g = lock().lock_owned().await;
        let held: HashMap<String, Vec<Ticket>> = load(HELD_KEY);
        held.get(receiver).cloned().unwrap_or_default()
    };
    if tickets.is_empty() {
        if unticketed().lock().unwrap().insert(receiver.to_string()) {
            crate::log_net_info!("[Push] no ticket from {}: their devices get no push from us", receiver);
        }
        return;
    }
    let Some(client) = nostr_client() else { return };
    let tickets_len = tickets.len();
    for t in tickets {
        let event = match t.request(notice, ttl) {
            Ok(e) => e,
            Err(e) => {
                crate::log_net_fail!("[Push] building request: {}", e);
                continue;
            }
        };
        match publish(&client, &t.relays, &event).await {
            Ok(()) if reported().lock().unwrap().insert(receiver.to_string()) => {
                crate::log_net_info!("[Push] notifying {}: {} device(s)", receiver, tickets_len)
            }
            Ok(()) => {}
            Err(e) => crate::log_net_fail!("[Push] request to {} not published: {}", receiver, e),
        }
    }
}

/// Publish to the pusher's relays we're already connected to; join them just for this only
/// when we hold none, so a request travels the connections this client already keeps.
pub(crate) async fn publish(client: &Client, relays: &[String], event: &Event) -> Result<(), String> {
    use crate::inbox_relays::normalize_relay_url;
    crate::event_size::check(event)?;
    let pool = client.relays().all().await;
    let wanted: Vec<String> = relays.iter().map(|r| normalize_relay_url(r)).collect();
    let mut targets: Vec<Relay> = pool
        .iter()
        .filter(|(u, r)| wanted.contains(&normalize_relay_url(&u.to_string())) && r.status() == RelayStatus::Connected)
        .map(|(_, r)| r.clone())
        .collect();
    let mut transient: Vec<RelayUrl> = Vec::new();
    if targets.is_empty() {
        for r in relays {
            let norm = normalize_relay_url(r);
            if let Some((_, relay)) = pool.iter().find(|(u, _)| normalize_relay_url(&u.to_string()) == norm) {
                let _ = relay.try_connect().timeout(crate::relay_connect_timeout(std::time::Duration::from_secs(6))).await;
                targets.push(relay.clone());
                continue;
            }
            if client.add_managed_relay(r.as_str()).await.is_ok() {
                if let Ok(Some(relay)) = client.relay(r.as_str()).await {
                    let _ = relay.try_connect().timeout(crate::relay_connect_timeout(std::time::Duration::from_secs(6))).await;
                    transient.push(relay.url().clone());
                    targets.push(relay);
                }
            }
        }
    }
    let results = futures_util::future::join_all(targets.iter().map(|r| async move { r.send_event(event).await })).await;
    for url in transient {
        let _ = client.remove_relay(&url).await;
    }
    if results.iter().any(|r| r.is_ok()) {
        Ok(())
    } else {
        Err(results.into_iter().filter_map(|r| r.err()).map(|e| e.to_string()).next().unwrap_or_else(|| "no relays".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let tmp = tempfile::tempdir().unwrap();
        let account = Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(tmp.path().join(&account)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        (tmp, guard)
    }

    #[tokio::test]
    async fn a_push_reads_only_against_the_ticket_this_device_issued() {
        let (_tmp, _guard) = init_test_db();
        let alice = Keys::generate().public_key().to_bech32().unwrap();
        prepare(std::slice::from_ref(&alice)).await.unwrap();
        let issued = load_issued();
        let i = &issued[&alice];
        let notice = Notice { h: i.h.clone(), kind: "call".into(), msg: "c1".into(), ts: 5, text: String::new() };
        let message = notice.message("https://vectorapp.io", &i.mk).unwrap();

        let (from, got) = receive(&message).expect("a push sealed by our own ticket");
        assert_eq!((from.as_str(), got.kind.as_str(), got.msg.as_str()), (alice.as_str(), "call", "c1"));
        let forged = String::from_utf8(message.clone()).unwrap().replace("\"c1\"", "\"c2\"");
        assert!(receive(forged.as_bytes()).is_none(), "an altered field fails the MAC");
        let stranger = Notice { h: "00".repeat(8), ..notice }.message("https://vectorapp.io", &i.mk).unwrap();
        assert!(receive(&stranger).is_none(), "a handle no contact here holds");
    }

    #[tokio::test]
    async fn the_worker_gets_a_picture_only_where_it_may_name_the_sender() {
        let (_tmp, _guard) = init_test_db();
        let bob = Keys::generate().public_key().to_bech32().unwrap();
        prepare(std::slice::from_ref(&bob)).await.unwrap();
        let slim = crate::SlimProfile { id: bob.as_str().into(), name: "Bob".into(), avatar_cached: "/a/bob.png".into(), ..Default::default() };
        STATE.lock().await.insert_or_replace_profile(&bob, slim.to_profile());
        let only = |v: serde_json::Value| v.as_object().unwrap().values().next().unwrap().clone();

        let shown = only(worker_contacts().await);
        assert_eq!((shown["name"].as_str(), shown["avatar"].as_str()), (Some("Bob"), Some("/a/bob.png")));
        crate::db::settings::set_sql_setting("notif_content_privacy".into(), "hide_sender".into()).unwrap();
        assert!(only(worker_contacts().await)["avatar"].is_null());
        crate::db::settings::remove_setting("notif_content_privacy").unwrap();
    }

    #[test]
    fn previews_flatten_and_files_get_a_label() {
        assert_eq!(preview_text("hi\n\nthere   you"), "hi there you");
        assert_eq!(preview_text(&"x".repeat(900)).len(), 600);
        assert_eq!(file_label("image/png"), "a Picture");
        assert_eq!(file_label("image/gif"), "a GIF");
        assert_eq!(file_label("audio/wav"), "a Voice Message");
        assert_eq!(file_label("application/zip"), "a File");
    }
}

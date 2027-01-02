//! OS notifications for what arrives while Vector isn't in front, through the desktop client's
//! notifier and its native backends. Which messages ring follows the desktop's event handlers.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

#[cfg(target_family = "wasm")]
use wasm_bindgen::JsCast;

use serde_json::json;
use vector_core::notify::{self, MessageClass};
use vector_core::{Message, STATE, VectorCore, db};
use vector_media::services::native_notify;
use vector_media::services::{NotificationData, strip_content_for_preview};

// Android can start the client with no window (at boot, or by a push): nothing is in front until
// one says so, or those notices are dropped as already seen.
static FOCUSED: AtomicBool = AtomicBool::new(!cfg!(target_os = "android"));

/// A game overlay is up. It takes the notices only while its game is in front.
static GAME_OVERLAY: AtomicBool = AtomicBool::new(false);

pub fn set_game_overlay(on: bool) {
    GAME_OVERLAY.store(on, Ordering::Relaxed);
}

static PINNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// The open chat shows its newest message: only then has an arrival been seen.
pub fn set_pinned(pinned: bool) {
    PINNED.store(pinned, Ordering::Relaxed);
}

pub fn pinned() -> bool {
    PINNED.load(Ordering::Relaxed)
}

pub fn set_focused(focused: bool) {
    FOCUSED.store(focused, Ordering::Relaxed);
}

pub fn focused() -> bool {
    FOCUSED.load(Ordering::Relaxed)
}

/// Hooks the notifier up to this client. macOS and Windows register with the OS here, on the
/// main thread, so a click that launches Vector finds it; Linux waits for its first message.
pub fn install() {
    // The Tauri client's identity: this client replaces it, so its toast clicks land here.
    // i18n-exempt: the product name
    tauri::set_config(tauri::Config { identifier: "io.vectorapp".into(), product_name: Some("Vector".into()) });
    tauri::set_window(tauri::WindowHooks {
        focused: || FOCUSED.load(Ordering::Relaxed),
        reveal: || super::emit("notify_reveal", serde_json::Value::Null),
    });
    vector_media::notify_host::set(vector_media::notify_host::Host {
        mark_read: |chat| Box::pin(mark_read(chat)),
        mute: |chat, ms| Box::pin(super::prefs::set_notify_mute(chat, ms)),
        reply: |chat, text| Box::pin(reply(chat, text)),
        open: |chat, message, account| {
            super::emit(
                "deep_link_action",
                json!({ "action_type": "chat", "target": chat, "message": message, "account": account }),
            )
        },
        activation_token: |token| {
            #[cfg(target_os = "linux")]
            gpui::hand_activation_token(token);
            #[cfg(not(target_os = "linux"))]
            let _ = token;
        },
        sound: ring,
        picture: shade_picture,
    });
    #[cfg(not(target_os = "linux"))]
    init();
}

fn init() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        #[cfg(target_family = "wasm")]
        native_notify::init(&());
        #[cfg(not(target_family = "wasm"))]
        if let Some(app) = vector_media::TAURI_APP.get() {
            native_notify::init(app);
        }
    });
}

/// The freedesktop server's signals arrive on the thread that subscribed, which must run a
/// GLib main loop.
fn ready() {
    #[cfg(target_os = "linux")]
    {
        static DONE: OnceLock<()> = OnceLock::new();
        DONE.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel();
            let posted = crate::miniapp::on_glib(move || {
                init();
                let _ = tx.send(());
            });
            if posted.is_ok() {
                let _ = rx.recv_timeout(std::time::Duration::from_secs(5));
            }
        });
    }
}

/// A notification's Mark Read: it covers everything sent until now, held here yet or not.
pub(super) async fn mark_read(chat_id: String) -> bool {
    vector_core::read_sync::local_read(&chat_id, vector_core::clock::now_secs());
    super::messaging::mark_threads_read(&chat_id);
    super::messaging::mark_as_read(chat_id, None).await
}

/// Answering a chat reads it.
pub(super) async fn reply(chat_id: String, text: String) -> Result<String, String> {
    if chat_id.starts_with("npub1") {
        super::messaging::send(chat_id.clone(), text, String::new(), None, None).await?;
    } else {
        super::community::send(chat_id.clone(), text, String::new(), None, None).await?;
    }
    mark_read(chat_id).await;
    Ok(String::new())
}

/// Do Not Disturb holds every sound and banner back; what arrived still counts as unread.
fn dnd() -> bool {
    vector_core::presence::my_status() == vector_core::presence::Manual::Dnd
}

/// [`vector_media::notify_host::Host::picture`].
fn shade_picture(bytes: &[u8]) -> Option<Vec<u8>> {
    let (image, _, _) = crate::media::decode_as(bytes, crate::formats::sniff(bytes)?, (256, 256), true)?;
    let mut pixels = image.as_bytes(0)?.into_owned();
    pixels.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
    let size = image.size(0);
    crate::shared::image::encode_png(&pixels, size.width.0 as u32, size.height.0 as u32).ok()
}

fn ring() {
    if dnd() || super::prefs::sql("notif_global_mute").as_deref() == Some("true") {
        return;
    }
    let sound = super::prefs::sql("notif_sound").unwrap_or_default();
    super::sound::play(super::sound::Sound::parse(&sound));
}

fn shows_sender(privacy: notify::ContentPrivacy) -> bool {
    matches!(privacy, notify::ContentPrivacy::Full | notify::ContentPrivacy::HideContent)
}

/// Core's privacy transform, with its English placeholders said in the reader's language.
fn hide(data: &mut NotificationData, privacy: notify::ContentPrivacy) {
    use notify::ContentPrivacy as P;
    data.apply_content_privacy(privacy);
    match privacy {
        P::Full => {}
        P::HideSender if data.group_name.is_some() => {}
        P::HideSender => data.title = crate::coretext::say(&data.title).into_owned(),
        P::HideContent | P::HideAll => data.body = crate::coretext::say(&data.body).into_owned(),
    }
}

/// Word from Vector about this device, holding nothing of anyone's: shown whatever the chat
/// notification settings say.
#[cfg(target_os = "linux")]
pub fn device(title: String, body: String) {
    ready();
    let data = NotificationData {
        notification_type: vector_media::services::notification_service::NotificationType::DirectMessage,
        title,
        body,
        group_name: None,
        sender_name: None,
        avatar_path: None,
        group_avatar_path: None,
        chat_id: None,
        message_id: None,
        sender_npub: None,
        expires_at: None,
    };
    if let Err(e) = native_notify::show(&data) {
        log::warn!("notification: {e}");
    }
}

/// The desktop notifier's path, applying privacy here: it would apply it again in English.
fn show(data: NotificationData) {
    let direct = matches!(data.notification_type, vector_media::services::notification_service::NotificationType::DirectMessage);
    show_as(data, direct)
}

/// `direct`: a DM or a mention, which the game overlay shows even under Do Not Disturb.
fn show_as(mut data: NotificationData, direct: bool) {
    // A game over a phone's window hides the app's own notices: the game shows them.
    let phone = FOCUSED.load(Ordering::Relaxed) && crate::miniapp::phone_up();
    if FOCUSED.load(Ordering::Relaxed) && !phone {
        went("none, Vector is in front"); // i18n-exempt: log only
        return;
    }
    // Behind another window the overlay is hidden, and the system's banner is the notice.
    if (GAME_OVERLAY.load(Ordering::Relaxed) && crate::overlay::front::any()) || phone {
        let privacy = notify::ContentPrivacy::load();
        hide(&mut data, privacy);
        // The overlay draws the sender's avatar from their npub: none when the sender is hidden.
        let npub = data.sender_npub.clone().or_else(|| data.chat_id.clone().filter(|_| direct && data.group_name.is_none())).filter(|_| shows_sender(privacy));
        super::emit(
            "overlay_toast",
            json!({ "title": data.title, "body": data.body, "chat": data.chat_id, "msg": data.message_id, "npub": npub, "direct": direct, "avatar": data.avatar_path }),
        );
        if !dnd() || direct {
            ring();
        }
        went("the game overlay"); // i18n-exempt: log only
        return;
    }
    if dnd() {
        went("none, Do Not Disturb"); // i18n-exempt: log only
        return;
    }
    ready();
    hide(&mut data, notify::ContentPrivacy::load());
    // The phone's message channel carries its own sound.
    #[cfg(target_os = "android")]
    crate::android::background_sync::post_notification_jni(
        &data.title,
        &data.body,
        data.avatar_path.as_deref(),
        data.chat_id.as_deref(),
        data.sender_name.as_deref(),
        data.group_name.as_deref(),
        data.group_avatar_path.as_deref(),
    );
    #[cfg(not(target_os = "android"))]
    {
        ring();
        match native_notify::show(&data) {
            Ok(()) => went("the system"), // i18n-exempt: log only
            Err(e) => vector_core::log_net_fail!("[Notify] not shown: {e}"), // i18n-exempt: log only
        }
    }
}

/// Where a notice went, never whose or what: a missing banner or ping is traced from the log.
fn went(to: &str) {
    vector_core::log_net_info!("[Notify] {to}"); // i18n-exempt: log only
}

/// False when this message already had its notice: a DM can arrive both live and by push.
fn first_notice(message_id: &str) -> bool {
    static SEEN: std::sync::Mutex<std::collections::VecDeque<String>> = std::sync::Mutex::new(std::collections::VecDeque::new());
    if message_id.is_empty() {
        return true;
    }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if seen.iter().any(|id| id == message_id) {
        return false;
    }
    if seen.len() >= 128 {
        seen.pop_front();
    }
    seen.push_back(message_id.to_string());
    true
}

fn file_body(msg: &Message) -> String {
    let label = match msg.attachments.first() {
        Some(a) => crate::data::attachment_type(a).1,
        None => crate::data::file_type("file").1,
    };
    crate::t::chats_preview_sent(label.as_ref()).into()
}

/// A Mini App's `notify`: addressed to this account it always rings; to everyone, only where
/// the chat isn't muted.
pub async fn app(n: serde_json::Value) {
    let field = |k: &str| n.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let (chat_id, author, text, message_id) = (field("chat_id"), field("author"), field("text"), field("message_id"));
    let personal = n.get("personal").and_then(|v| v.as_bool()).unwrap_or(false);
    if text.is_empty() || chat_id.is_empty() {
        return;
    }
    let gate = notify::StreamGate::load();
    let (name, avatar, rings, place) = {
        let state = STATE.lock().await;
        let Some(chat) = state.get_chat(&chat_id) else { return };
        let rings = personal || !notify::muted_for_chat(chat);
        let sender = notify::sender(&state, &gate, &author, &crate::t::notify_someone());
        (sender.name, sender.avatar, rings, chat.metadata.get_name().map(str::to_string))
    };
    if !rings {
        return;
    }
    let data = match db::community::community_id_for_channel(&chat_id).ok().flatten() {
        Some(_) => NotificationData::community_message(
            name,
            place.unwrap_or_else(|| crate::t::community_unnamed().into()),
            text,
            avatar,
            None,
            chat_id.clone(),
        )
        .with_sender(author),
        None => NotificationData::direct_message(name, text, avatar, chat_id.clone()),
    };
    show(data.with_message_id(message_id));
}

/// A game invite, while a game overlay is up: a notice there, which DND lets through.
async fn game_invite(chat_id: &str, msg: &Message) {
    let Some(invite) = msg.xdc_invite.as_deref() else { return };
    let stale = !vector_core::xdc_state::invite::standing(msg.at, None, vector_core::clock::now_ms());
    if msg.mine || stale || FOCUSED.load(Ordering::Relaxed) || !GAME_OVERLAY.load(Ordering::Relaxed) || !first_notice(&msg.id) {
        return;
    }
    let npub = msg.npub.clone().unwrap_or_else(|| chat_id.to_string());
    let name = {
        let gate = notify::StreamGate::load();
        let state = STATE.lock().await;
        notify::sender(&state, &gate, &npub, &crate::t::notify_new_message()).name
    };
    let mut data = NotificationData::direct_message(name, crate::t::overlay_invite_toast(&invite.name).to_string(), None, chat_id.to_string());
    let privacy = notify::ContentPrivacy::load();
    hide(&mut data, privacy);
    let npub = shows_sender(privacy).then_some(npub);
    super::emit("overlay_toast", json!({ "title": data.title, "body": data.body, "chat": chat_id, "npub": npub, "direct": true, "invite": true }));
    ring();
}

/// A new DM or file from someone else, unless the chat is set quieter than everything.
pub async fn direct(chat_id: &str, msg: &Message) {
    if msg.xdc_invite.is_some() {
        return game_invite(chat_id, msg).await;
    }
    if msg.xdc_info.is_some() || !first_notice(&msg.id) {
        return;
    }
    let rings = STATE
        .lock()
        .await
        .get_chat(chat_id)
        .is_none_or(|c| notify::ring_for_chat(c) == notify::NotifyLevel::All);
    if !rings {
        went("none, chat is muted"); // i18n-exempt: log only
        return;
    }
    let gate = notify::StreamGate::load();
    let (name, body, avatar) = {
        let state = STATE.lock().await;
        let sender = notify::sender(&state, &gate, chat_id, &crate::t::notify_new_message());
        let body = if msg.attachments.is_empty() {
            strip_content_for_preview(&notify::resolve_mentions(&msg.content, &state, &gate))
        } else {
            file_body(msg)
        };
        (sender.name, body, sender.avatar)
    };
    show(
        NotificationData::direct_message(name, body, avatar, chat_id.to_string())
            .with_message_id(msg.id.clone())
            .with_expiry(msg.expiration),
    );
}

/// Someone unlocked the account: what arrived is on screen, so the locked notice goes, whichever
/// process posted it.
pub fn unlocked() {
    #[cfg(target_os = "android")]
    crate::android::background_sync::cancel_generic_notification_jni(&crate::t::notify_new_message(), "");
}

/// How long the locked account's watch waits for a push to name what arrived.
pub const PUSH_GRACE: std::time::Duration = std::time::Duration::from_secs(12);

static PUSH_SPOKE: std::sync::Mutex<Option<web_time::Instant>> = std::sync::Mutex::new(None);

/// A contact's push is giving its own notice.
#[cfg(target_os = "android")]
pub fn push_spoke() {
    *PUSH_SPOKE.lock().unwrap_or_else(|e| e.into_inner()) = Some(web_time::Instant::now());
}

/// Whether a push already speaks for something the watch saw arrive at `arrived`.
pub fn push_covers(arrived: web_time::Instant) -> bool {
    covers(*PUSH_SPOKE.lock().unwrap_or_else(|e| e.into_inner()), arrived)
}

/// A push can overtake the watch's own relay, so one shortly before the arrival counts.
fn covers(spoke: Option<web_time::Instant>, arrived: web_time::Instant) -> bool {
    spoke.is_some_and(|at| at + std::time::Duration::from_secs(10) >= arrived)
}

/// What a contact's push says, for a phone whose connection was down: their words when their
/// app sealed some in, else that they wrote.
#[cfg(target_os = "android")]
pub async fn pushed(npub: &str, message_id: &str, text: String) {
    // Run in Background may have brought it already, rung or chosen not to.
    if db::events::message_exists_in_db(message_id).unwrap_or(false) || !first_notice(message_id) {
        return;
    }
    let (name, avatar) = known_as(npub).await;
    let body = if text.is_empty() { crate::t::core_notify_sent_you_a_message().to_string() } else { text };
    // A push late enough that the locked account's watch already spoke: its generic notice goes,
    // and this one, which names the sender, takes its place.
    if !dnd() {
        crate::android::background_sync::cancel_generic_notification_jni(&crate::t::notify_new_message(), npub);
    }
    show(NotificationData::direct_message(name, body, avatar, npub.to_string()));
}

/// A push no contact here vouches for: that something arrived, and nothing it claims.
#[cfg(target_os = "android")]
pub fn pushed_unknown() {
    crate::android::background_sync::post_notification_jni(
        &crate::t::notify_new_message(),
        &crate::t::notify_you_have_a_new_message(),
        None,
        None,
        None,
        None,
        None,
    );
}

/// Something arrived for a locked account: that much, and nothing it claims.
#[cfg(not(target_os = "android"))]
pub fn pushed_unknown() {
    if FOCUSED.load(Ordering::Relaxed) {
        return;
    }
    ready();
    ring();
    let data = NotificationData {
        notification_type: vector_media::services::notification_service::NotificationType::DirectMessage,
        title: crate::t::notify_new_message().into(),
        body: crate::t::notify_you_have_a_new_message().into(),
        group_name: None,
        sender_name: None,
        avatar_path: None,
        group_avatar_path: None,
        chat_id: None,
        message_id: None,
        sender_npub: None,
        expires_at: None,
    };
    if let Err(e) = native_notify::show(&data) {
        log::warn!("notification: {e}");
    }
}

/// The name and picture `npub` goes by here; a stranger by the start of their npub.
#[cfg(target_os = "android")]
pub async fn known_as(npub: &str) -> (String, Option<String>) {
    let gate = notify::StreamGate::load();
    let fallback = format!("{}…", &npub[..npub.len().min(14)]);
    let state = STATE.lock().await;
    let sender = notify::sender(&state, &gate, npub, &fallback);
    (sender.name, sender.avatar)
}

/// A Community message rings by [`notify::community_rings`].
pub async fn community(chat_id: &str, msg: &Message) {
    if msg.xdc_invite.is_some() {
        return game_invite(chat_id, msg).await;
    }
    if msg.mine || msg.xdc_info.is_some() {
        return;
    }
    let sender_npub = msg.npub.as_deref().unwrap_or_default();
    if sender_npub.is_empty() {
        return;
    }
    let Some(community_id) = db::community::community_id_for_channel(chat_id).ok().flatten() else {
        return;
    };
    let Some(class) = notify::community_rings(&community_id, chat_id, msg).await else { return };
    // Its push may have come first.
    if !first_notice(&authored(sender_npub, &msg.id)) {
        return;
    }
    let body = if msg.attachments.is_empty() { None } else { Some(file_body(msg)) };
    let data = community_notice(&community_id, chat_id, sender_npub, &msg.content, body).await.with_message_id(msg.id.clone()).with_expiry(msg.expiration);
    show_as(data, class != MessageClass::Normal);
}

/// A Community message as its push names it, with its author: a push's id is only their word.
fn authored(npub: &str, id: &str) -> String {
    format!("{npub}{}", id.get(..32).unwrap_or(id))
}

/// What a message by `sender_npub` in a Channel says: `body`, or `text` with its mentions named.
async fn community_notice(community_id: &str, chat_id: &str, sender_npub: &str, text: &str, body: Option<String>) -> NotificationData {
    let gate = notify::StreamGate::load();
    let nickname = VectorCore.member_nickname(community_id, sender_npub);
    // A push read with Vector closed has no chats loaded to name the Community from.
    let stored = || {
        let id = vector_core::simd::hex::hex_to_bytes_32_checked(community_id)?;
        let c = db::community::load_community_v2(&vector_core::community::CommunityId(id)).ok()??;
        Some(c.name).filter(|n| !n.is_empty())
    };
    let (sender, community_name, avatar, content) = {
        let state = STATE.lock().await;
        let notify::Sender { name, avatar } = notify::sender_in(&state, &gate, sender_npub, &crate::t::notify_someone(), nickname);
        let community_name = state
            .get_chat(chat_id)
            .and_then(|c| c.metadata.get_name().map(str::to_string))
            .or_else(stored)
            .unwrap_or_else(|| crate::t::community_unnamed().into());
        let content = body.unwrap_or_else(|| strip_content_for_preview(&notify::resolve_mentions(text, &state, &gate)));
        (name, community_name, avatar, content)
    };
    let icon = db::community::community_image(community_id, false)
        .ok()
        .flatten()
        .and_then(|icon| super::images::cached_avatar(&icon.url));
    NotificationData::community_message(sender, community_name, content, avatar, icon, chat_id.to_string()).with_sender(sender_npub.to_string())
}

/// A Community message's push, for a phone whose connection was down. Whether it rings was
/// settled where it came from, by what this phone last asked for.
#[cfg(target_os = "android")]
pub async fn pushed_community(h: vector_core::community::bells::ring::Heard) {
    // Run in Background may have brought it already, rung or chosen not to.
    let held = <[u8; 16]>::try_from(vector_core::simd::hex::hex_string_to_bytes(&h.message)).ok().and_then(|id| db::events::message_starting(&id));
    if held.is_some() || !first_notice(&authored(&h.npub, &h.message)) {
        return;
    }
    let mut data = community_notice(&h.community, &h.channel, &h.npub, &h.text, h.file.then(|| crate::coretext::say(&h.text).into_owned())).await;
    if h.more > 0 {
        data.body = format!("{} (+{})", data.body, h.more);
    }
    if !dnd() {
        crate::android::background_sync::cancel_generic_notification_jni(&crate::t::notify_new_message(), &h.channel);
    }
    show_as(data, h.called);
}

/// What the dock or taskbar badge shows: chats that ring for everything, as on desktop.
pub fn recount() {
    #[cfg(not(target_family = "wasm"))]
    let Some(rt) = super::RT.get() else { return };
    #[cfg(not(target_family = "wasm"))]
    let _runtime = rt.enter();
    db::spawn_bound(async {
        if !STATE.lock().await.unread_seeded {
            let counts = db::events::unread_counts().await.unwrap_or_default();
            STATE.lock().await.unread_seed(counts);
        }
        let total = STATE.lock().await.sum_unread();
        #[cfg(target_family = "wasm")]
        super::push::badge(total as u64);
        vector_core::emit_event("unread_total", &json!(total));
    });
}

/// The chat was read: its notifications go.
pub fn read(chat_id: &str) {
    #[cfg(target_os = "android")]
    crate::android::background_sync::cancel_notification_jni(chat_id);
    native_notify::remove_chat(chat_id);
}

pub fn deleted(message_id: &str) {
    native_notify::remove_message(message_id);
}

pub fn blocked(npub: &str) {
    // The phone's shade keeps one notification per chat, and a DM's chat is its sender.
    #[cfg(target_os = "android")]
    crate::android::background_sync::cancel_notification_jni(npub);
    native_notify::remove_sender(npub);
}

/// The account is leaving this machine's screen: its notifications leave with it.
pub fn account_gone(npub: &str) {
    #[cfg(target_os = "android")]
    crate::android::background_sync::cancel_all_message_notifications_jni();
    native_notify::remove_account(npub);
}

/// A reply typed into a notification before its account was logged in.
pub fn logged_in() {
    native_notify::flush_pending_reply();
}

/// The browser's notification permission: "granted", "denied", "default" (not asked yet) or
/// "unsupported".
#[cfg(target_family = "wasm")]
pub fn web_permission() -> String {
    let n = js_sys::Reflect::get(&js_sys::global(), &"Notification".into()).unwrap_or_default(); // i18n-exempt: JS global
    if n.is_undefined() {
        return "unsupported".into();
    }
    js_sys::Reflect::get(&n, &"permission".into()).ok().and_then(|p| p.as_string()).unwrap_or_else(|| "unsupported".into())
}

/// The browser's own prompt. Called straight from a tap: it refuses a prompt without one.
#[cfg(target_family = "wasm")]
pub fn web_request_permission() {
    let n = js_sys::Reflect::get(&js_sys::global(), &"Notification".into()).unwrap_or_default(); // i18n-exempt: JS global
    if let Ok(ask) = js_sys::Reflect::get(&n, &"requestPermission".into())
        && let Ok(ask) = ask.dyn_into::<js_sys::Function>()
    {
        let _ = ask.call0(&n);
    }
}

/// Whether to offer notifications in-app now: the browser hasn't been asked, and this account
/// hasn't been offered before. Marks it offered.
#[cfg(target_family = "wasm")]
pub fn web_offer_due() -> bool {
    if web_permission() != "default" || super::prefs::sql("web_notif_prompted").is_some() {
        return false;
    }
    super::prefs::set_sql("web_notif_prompted", "true".into());
    true
}

#[cfg(test)]
mod push_tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_push_speaks_for_arrivals_around_it() {
        let arrived = web_time::Instant::now();
        let secs = Duration::from_secs;
        assert!(!covers(None, arrived));
        assert!(covers(Some(arrived + PUSH_GRACE), arrived));
        assert!(covers(Some(arrived - secs(5)), arrived));
        assert!(!covers(Some(arrived - secs(30)), arrived));
    }
}

#[cfg(test)]
mod privacy_tests {
    use super::*;
    use vector_core::notify::ContentPrivacy as P;

    fn dm() -> NotificationData {
        // i18n-exempt: test fixture
        NotificationData::direct_message("Alice".into(), "see you at 8".into(), None, "npub1x".into())
    }

    fn group() -> NotificationData {
        // i18n-exempt: test fixture
        NotificationData::community_message("Alice".into(), "Book Club".into(), "see you at 8".into(), None, None, "chan".into())
    }

    /// In English it says exactly what core's own transform says, and every placeholder it
    /// puts on screen has a translation.
    #[test]
    fn hidden_previews_match_core_and_are_translated() {
        for privacy in [P::Full, P::HideContent, P::HideSender, P::HideAll] {
            for make in [dm, group] {
                let (mut ours, mut core) = (make(), make());
                hide(&mut ours, privacy);
                core.apply_content_privacy(privacy);
                assert_eq!((&ours.title, &ours.body, &ours.sender_name), (&core.title, &core.body, &core.sender_name));
                let placeholder = match privacy {
                    P::Full => None,
                    P::HideSender if core.group_name.is_some() => None,
                    P::HideSender => Some(core.title.clone()),
                    P::HideContent | P::HideAll => Some(core.body.clone()),
                };
                if let Some(p) = placeholder {
                    assert!(matches!(crate::coretext::say(&p), std::borrow::Cow::Owned(_)), "no translation for {p:?}");
                }
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    /// Needs a session bus with a notification server; run under `dbus-launch` beside one.
    #[test]
    #[ignore]
    fn shows_and_retracts_through_the_session_bus() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        tauri::async_runtime::set(rt.handle().clone());
        tauri::set_data_dir(std::env::temp_dir().join(format!("vector-notify-{}", std::process::id())));
        let _ = vector_media::TAURI_APP.set(tauri::AppHandle::new(|_, _| {}));
        install();
        set_focused(false);
        let chat = "npub1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq".to_string();
        // i18n-exempt: test fixture
        show(NotificationData::direct_message("Alice".into(), "hi **there**".into(), None, chat.clone()).with_message_id("ab".into()));
        std::thread::sleep(std::time::Duration::from_secs(1));
        read(&chat);
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

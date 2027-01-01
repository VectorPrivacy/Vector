//! Vector Web's Mini App core: packages and realtime channels. The
//! page runs each app in a sandboxed iframe on an origin of its own; this side reads packages,
//! keeps history and permissions, and carries the realtime channel (vector-core's `xdc`).

#[allow(dead_code)]
pub mod package;
#[allow(dead_code)]
mod realtime;

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use serde_json::{json, Value};
use vector_core::db;
use vector_core::xdc::wire;

/// Where realtime deliveries go: the page's app frames.
pub mod emitter {
    use std::sync::OnceLock;

    type Sink = Box<dyn Fn(&str, serde_json::Value, Option<&[u8]>) + Send + Sync>;
    static SINK: OnceLock<Sink> = OnceLock::new();

    pub fn set(f: impl Fn(&str, serde_json::Value, Option<&[u8]>) + Send + Sync + 'static) {
        let _ = SINK.set(Box::new(f));
    }

    pub fn emit(event: &str, payload: &impl serde::Serialize) {
        if let (Some(f), Ok(v)) = (SINK.get(), serde_json::to_value(payload)) {
            f(event, v, None);
        }
    }

    pub fn emit_bytes(event: &str, payload: &impl serde::Serialize, bytes: &[u8]) {
        if let (Some(f), Ok(v)) = (SINK.get(), serde_json::to_value(payload)) {
            f(event, v, Some(bytes));
        }
    }
}

/// An open app window, keyed by its label (`miniapp:<chat>:<message>`, as desktop).
struct Instance {
    /// Tells a reopen of the label from the window it replaced.
    id: u64,
    chat_id: String,
    /// Canonical base32, for an app that uses realtime.
    topic: Option<String>,
}

static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
/// Page-thread state only, and a swap ends every window, so one account's at a time.
static OPEN: Mutex<Option<HashMap<String, Instance>>> = Mutex::new(None);
/// Who is playing on each topic, as far as their signals say.
static SESSION_PEERS: Mutex<Option<HashMap<String, Vec<String>>>> = Mutex::new(None);

fn with<K, V, R>(m: &Mutex<Option<HashMap<K, V>>>, f: impl FnOnce(&mut HashMap<K, V>) -> R) -> R {
    f(m.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new))
}

fn session_peers(topic: &str) -> Vec<String> {
    with(&SESSION_PEERS, |m| m.get(topic).cloned().unwrap_or_default())
}

fn add_session_peer(topic: &str, npub: String) {
    with(&SESSION_PEERS, |m| {
        let v = m.entry(topic.to_string()).or_default();
        if !v.contains(&npub) {
            v.push(npub);
        }
    });
}

fn remove_session_peer(topic: &str, npub: &str) {
    with(&SESSION_PEERS, |m| {
        if let Some(v) = m.get_mut(topic) {
            v.retain(|n| n != npub);
        }
    });
}

fn topic_is_open(topic: &str) -> bool {
    with(&OPEN, |m| m.values().any(|i| i.topic.as_deref() == Some(topic)))
}

fn is_solo(chat_id: &str) -> bool {
    chat_id.is_empty() || chat_id == "solo"
}

/// The lobby state for a topic, for the chat's app card.
fn emit_status(topic: &str, is_active: bool) {
    let peers = session_peers(topic);
    vector_core::traits::emit_event_json(
        "miniapp_realtime_status",
        json!({
            "topic": topic, "peer_count": peers.len(), "has_pending_peers": !peers.is_empty(),
            "peers": peers, "is_active": is_active,
        }),
    );
}

/// The icon as a data URL the page can show: an SVG as the pixels it draws, never its markup.
fn icon_data_url(icon: &Option<(Vec<u8>, &'static str)>) -> Value {
    let Some((bytes, mime)) = icon else { return Value::Null };
    let b64 = |b: &[u8]| vector_core::simd::base64::STANDARD.encode_to_string(b);
    if vector_core::svg::looks_like_svg(bytes) {
        return match vector_core::svg::rasterize_png(bytes, 256) {
            Ok(png) => json!(format!("data:image/png;base64,{}", b64(&png))),
            Err(_) => Value::Null,
        };
    }
    json!(format!("data:{mime};base64,{}", b64(bytes)))
}

fn stem(path: &str) -> String {
    std::path::Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("Mini App").to_string()
}

/// A package's bytes and what they hold.
pub async fn read(path: &str) -> Result<(Vec<u8>, package::Package), String> {
    let bytes = vector_core::media::read(path).await?;
    let pkg = package::parse(&bytes, &stem(path))?;
    Ok((bytes, pkg))
}

fn window_label(path: &str, chat_id: &str, message_id: &str) -> String {
    if chat_id == "solo" || (chat_id.is_empty() && message_id.is_empty()) {
        let hash = vector_core::simd::hex::bytes_to_hex_string(&vector_core::crypto::sha256::digest(path.as_bytes()));
        format!("miniapp:solo:miniapp_{}", &hash[..16])
    } else {
        format!("miniapp:{chat_id}:{message_id}")
    }
}

/// An app window to open, as the page takes it.
pub struct Prepared {
    pub label: String,
    /// The page's window description (`web/miniapps.js`).
    pub info: Value,
    pub bytes: Vec<u8>,
    /// The label already had a window: focus it.
    pub open: bool,
}

/// Everything the page needs to open an app window. Warms the realtime channel when the app
/// uses one, so peers are found while it loads. `me` is the account's npub and display name;
/// `listing_of` names the App Store listing a package hash belongs to, which keys its storage.
pub async fn prepare(
    path: &str,
    chat_id: &str,
    message_id: &str,
    topic_id: Option<&str>,
    listing_of: impl FnOnce(&str) -> Option<String>,
    me: (String, String),
) -> Result<Prepared, String> {
    let (bytes, pkg) = read(path).await?;
    let listing = listing_of(&pkg.file_hash);
    let partition = package::partition(&pkg.file_hash, listing.as_deref());
    let label = window_label(path, chat_id, message_id);
    if let Err(e) = db::miniapps::record_miniapp_opened(pkg.manifest.name.clone(), path.to_string(), path.to_string()) {
        vector_core::log_warn!("Failed to record Mini App to history: {e}");
    }

    // Solo play still gets a channel (apps expect one); it just isn't advertised.
    let topic = pkg.uses_realtime.then(|| {
        let bytes = topic_id
            .and_then(|t| wire::decode_topic(t).ok())
            .unwrap_or_else(|| wire::fallback_topic(&pkg.manifest.name, chat_id, message_id));
        wire::encode_topic(&bytes)
    });
    let id = NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed);
    let fresh = with(&OPEN, |m| match m.entry(label.clone()) {
        std::collections::hash_map::Entry::Occupied(_) => false,
        std::collections::hash_map::Entry::Vacant(v) => {
            v.insert(Instance { id, chat_id: chat_id.to_string(), topic: topic.clone() });
            true
        }
    });
    if let (true, Some(topic)) = (fresh, topic.clone()) {
        preconnect(label.clone(), id, chat_id.to_string(), topic, me.0.clone());
    }

    let granted = db::miniapps::get_miniapp_granted_permissions(&pkg.file_hash).unwrap_or_default();
    // The frame grants what the header allows: autoplay, gamepads and WebXR, plus the user's grants.
    let mut allow = vec!["autoplay".to_string(), "gamepad".to_string(), "xr-spatial-tracking".to_string()];
    for p in vector_core::webxdc_permissions::parse_permissions(&granted) {
        // Vector's own, not a frame feature.
        if p == vector_core::webxdc_permissions::MiniAppPermission::VoiceChat {
            continue;
        }
        let name = p.policy_name().to_string();
        if !allow.contains(&name) {
            allow.push(name);
        }
    }
    let isolated = pkg.manifest.cross_origin_isolated;
    let policy = if isolated {
        // Chromium only isolates a cross-origin frame the embedder delegates it to.
        allow.push("cross-origin-isolated".to_string());
        vector_core::webxdc_permissions::build_isolated_permissions_policy(&granted)
    } else {
        vector_core::webxdc_permissions::build_permissions_policy(&granted)
    };
    let info = json!({
        "label": label, "partition": partition, "name": pkg.manifest.name,
        "icon_data": icon_data_url(&pkg.icon), "file_hash": pkg.file_hash,
        "self_addr": me.0, "self_name": me.1,
        "policy": policy, "allow": allow.join("; "),
        "realtime": topic.is_some(), "isolated": isolated,
        "multiplayer": pkg.uses_realtime || pkg.uses_state,
    });
    Ok(Prepared { label, info, bytes, open: !fresh })
}

/// Join the window's session before the app asks (events buffer until it does), and put us
/// in the topic's lobby.
fn preconnect(label: String, id: u64, chat_id: String, topic: String, me: String) {
    db::spawn_bound(async move {
        let w = realtime::Window { label: &label, id, chat_id: &chat_id, topic: &topic, advertise: !is_solo(&chat_id) };
        if let Err(e) = realtime::open(w, false).await {
            return vector_core::log_warn!("[WEBXDC] realtime join failed: {e}");
        }
        if !is_solo(&chat_id) {
            for ad in db::miniapps::get_active_peer_advertisements_in(&topic, &chat_id, &me, 32).unwrap_or_default() {
                add_session_peer(&topic, ad.npub);
            }
        }
        add_session_peer(&topic, me);
        emit_status(&topic, true);
    });
}

fn instance(label: &str) -> Option<(u64, String, String)> {
    with(&OPEN, |m| m.get(label).and_then(|i| Some((i.id, i.chat_id.clone(), i.topic.clone()?))))
}

/// The app joined its channel: attach it, flushing what buffered.
pub async fn rt_join(label: String) -> Result<(), String> {
    let (id, chat_id, topic) = instance(&label).ok_or("This mini app has no realtime channel")?; // i18n-exempt: developer error
    let w = realtime::Window { label: &label, id, chat_id: &chat_id, topic: &topic, advertise: !is_solo(&chat_id) };
    realtime::open(w, true).await
}

/// The window's session, joined if the app hasn't, without delivering to it: the topic it plays.
pub async fn rt_session(label: &str) -> Result<String, String> {
    let (id, chat_id, topic) = instance(label).ok_or("This mini app has no realtime channel")?; // i18n-exempt: developer error
    if is_solo(&chat_id) {
        return Err("Invite someone to the game first".into()); // i18n-exempt: reply to the Mini App's script
    }
    let w = realtime::Window { label, id, chat_id: &chat_id, topic: &topic, advertise: true };
    realtime::open(w, false).await?;
    Ok(topic)
}

pub fn rt_leave(label: &str) {
    realtime::detach(label);
}

pub async fn rt_send(label: &str, bytes: Vec<u8>) -> Result<(), String> {
    if bytes.len() > 128_000 {
        return Err("Realtime message too large".into()); // i18n-exempt: developer error
    }
    realtime::send(label, bytes).await
}

/// The window is gone: end its session (announcing the departure) and leave the lobby.
pub async fn closed(label: String, me: Option<String>) {
    let Some(inst) = with(&OPEN, |m| m.remove(&label)) else { return };
    let Some(topic) = inst.topic else { return };
    realtime::close(&label, inst.id).await;
    if topic_is_open(&topic) {
        return;
    }
    if let Some(me) = me {
        remove_session_peer(&topic, &me);
    }
    emit_status(&topic, false);
}

pub fn open_labels() -> Vec<String> {
    with(&OPEN, |m| m.keys().cloned().collect())
}

/// Every realtime session ends as the account that joined it, while it can still say so.
pub async fn end_sessions() {
    vector_core::xdc::session::leave_all(std::time::Duration::from_secs(4)).await;
}

/// A peer's signal, from a DM or a Community channel: vector-core persists it and dials the
/// peer into a session on its topic; the lobby follows who is playing now.
pub async fn on_signal(contact: &str, npub: &str, topic_id: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
    let Some(sig) = vector_core::xdc::on_signal(contact, npub, topic_id, node_addr, event_id, created_at).await else {
        return;
    };
    if !sig.current {
        return;
    }
    if sig.node_addr.is_some() {
        add_session_peer(&sig.topic, sig.npub);
    } else {
        remove_session_peer(&sig.topic, &sig.npub);
    }
    emit_status(&sig.topic, realtime::is_active(&sig.topic));
}

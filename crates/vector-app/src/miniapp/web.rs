//! Mini Apps on Vector Web: each app in a sandboxed iframe on an origin of its own, over the
//! canvas (`web/miniapps.js`). Packages, permissions and realtime channels are Vector Web's own
//! (`vector_media::web_miniapps`).

use std::path::PathBuf;
use std::sync::OnceLock;

use nostr_sdk::prelude::ToBech32;
use vector_media::web_miniapps as core;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;

#[path = "xdc.rs"]
mod xdc;
#[path = "presence.rs"]
pub mod presence;
#[path = "voice.rs"]
pub mod voice;
pub use xdc::{imported, ImportFilter};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = setApi)]
    fn set_api(api: &JsValue, strings: &str);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = check)]
    fn js_check() -> Option<String>;
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = canIsolate)]
    fn js_can_isolate() -> bool;
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = open)]
    fn js_open(info: &str, bytes: js_sys::Uint8Array, href: Option<String>);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = focus)]
    fn js_focus(label: &str, href: Option<String>);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = close)]
    fn js_close(label: &str);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = overlayClosed)]
    fn js_overlay_closed(label: &str);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = overlayParked)]
    fn js_overlay_parked(label: &str);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = toast)]
    fn js_toast(label: &str, title: &str, body: &str);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = immersive)]
    fn js_immersive() -> bool;
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = player)]
    fn js_player(msg: &str, title: &str, url: &str, audio: bool) -> bool;
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = deliver)]
    fn js_deliver(label: &str, event: &str, data: Option<String>, bytes: Option<js_sys::Uint8Array>);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = ask)]
    fn js_ask(label: &str, title: &str, text: &str, yes: &str, no: &str);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = mic)]
    fn js_mic(label: &str, state: i32);
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = voiceCard)]
    fn js_voice_card(label: &str, title: &str, body: &str, button: &str);
}

/// The page glue loaded: a build without it has no Mini Apps.
fn page() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__vectorMiniApps")).is_ok_and(|v| !v.is_undefined())
}

/// What the main window hears: a Mini App window came or went, or the player's news.
pub enum Notice {
    /// The floating button was pressed over game `.0`, or the overlay over it closed.
    Overlay(String, bool),
    /// Game `.0` is minimised (its play time, untracked here), or no longer is.
    Parked(String, Option<u64>),
    Opened,
    Closed,
    /// `sendToChat`: stage `text` and `file` in chat `chat` (the one on screen when empty).
    SendToChat { chat: String, text: Option<String>, file: Option<PathBuf> },
    /// `importFiles`: a picker whose choice goes to [`imported`] under `id`.
    ImportFiles { id: u64, filter: ImportFilter },
    #[allow(dead_code)]
    Failed(String),
    /// YouTube refused to play message `.0`'s video here, with its error code.
    Refused(String, i64),
    #[allow(dead_code)]
    Browse(String),
    /// The app asked to make its game Public: the player confirms first.
    AskPublic(presence::Game),
    /// `npub` is talking in the party of window `label`, where we arrived muted.
    VoiceNudge { label: String, npub: String },
}

static NOTICES: OnceLock<Box<dyn Fn(Notice) + Send + Sync>> = OnceLock::new();

fn notify(n: Notice) {
    if let Some(f) = NOTICES.get() {
        f(n);
    }
}

fn put(obj: &js_sys::Object, name: &str, f: JsValue) {
    let _ = js_sys::Reflect::set(obj, &JsValue::from_str(name), &f);
}

/// A page call, unbound as a command is: it runs as the account on screen.
fn command(f: impl std::future::Future<Output = ()> + 'static) {
    // spawn-detached: a call from a Mini App frame is a command, unbound as one.
    wasm_bindgen_futures::spawn_local(vector_core::db::scoped(f));
}

/// Wires the page's frames to the core; `notices` reaches the main window.
pub fn init(notices: impl Fn(Notice) + Send + Sync + 'static) {
    let _ = NOTICES.set(Box::new(notices));
    if !page() {
        return;
    }
    core::emitter::set(|event, payload, bytes| {
        if event != "miniapp_rt" {
            return;
        }
        let field = |k: &str| payload.get(k).and_then(|v| v.as_str()).map(str::to_string);
        let (Some(label), Some(kind)) = (field("label"), field("event")) else { return };
        js_deliver(&label, &kind, field("data"), bytes.map(js_sys::Uint8Array::from));
    });
    let api = js_sys::Object::new();
    put(
        &api,
        "closed",
        Closure::<dyn Fn(String)>::new(|label: String| {
            command(async move {
                voice::closed(&label).await;
                presence::closed(&label);
                xdc::close(&label);
                if let Ok(mut c) = CHATS.lock() {
                    c.remove(&label);
                }
                core::closed(label, my_npub()).await;
                notify(Notice::Closed);
            })
        })
        .into_js_value(),
    );
    put(
        &api,
        "rtJoin",
        Closure::<dyn Fn(String)>::new(|label: String| {
            command(async move {
                if let Err(e) = core::rt_join(label).await {
                    vector_core::log_warn!("[WEBXDC] realtime join failed: {e}");
                }
            })
        })
        .into_js_value(),
    );
    put(
        &api,
        "rtSend",
        Closure::<dyn Fn(String, js_sys::Uint8Array)>::new(|label: String, bytes: js_sys::Uint8Array| {
            let bytes = bytes.to_vec();
            command(async move {
                let _ = core::rt_send(&label, bytes).await;
            })
        })
        .into_js_value(),
    );
    put(&api, "rtLeave", Closure::<dyn Fn(String)>::new(|label: String| core::rt_leave(&label)).into_js_value());
    put(&api, "voiceAnswer", Closure::<dyn Fn(String, bool)>::new(|label: String, yes: bool| voice::answer(&label, yes)).into_js_value());
    put(&api, "voiceUnmute", Closure::<dyn Fn(String)>::new(|label: String| voice::unmute(&label)).into_js_value());
    put(
        &api,
        "call",
        Closure::<dyn Fn(String, String)>::new(|label: String, call: String| {
            command(async move {
                let call: serde_json::Value = serde_json::from_str(&call).unwrap_or_default();
                let id = call["id"].clone();
                let (ok, value) = match dispatch(&label, &call).await {
                    Ok(v) => (true, v),
                    Err(e) => (false, serde_json::Value::String(e)),
                };
                let reply = serde_json::json!({ "id": id, "ok": ok, "value": value });
                js_deliver(&label, "reply", Some(reply.to_string()), None);
            })
        })
        .into_js_value(),
    );
    put(
        &api,
        "overlay",
        Closure::<dyn Fn(String, bool)>::new(|label: String, open: bool| notify(Notice::Overlay(label, open))).into_js_value(),
    );
    put(
        &api,
        "parked",
        Closure::<dyn Fn(String, bool)>::new(|label: String, on: bool| notify(Notice::Parked(label, on.then_some(0)))).into_js_value(),
    );
    put(
        &api,
        "playerError",
        Closure::<dyn Fn(String, f64)>::new(|msg: String, code: f64| notify(Notice::Refused(msg, code as i64))).into_js_value(),
    );
    let strings = serde_json::json!({
        "unnamed": crate::t::miniapp_unnamed(),
        "maximize": crate::t::window_maximize(),
        "close": crate::t::window_close(),
        "exit": crate::t::miniapp_web_exit(),
        "overlay": crate::t::miniapp_web_overlay(),
        "reply": crate::t::miniapp_web_reply(),
        "oldBrowser": crate::t::miniapp_web_old_browser(),
        "oldBrowserHint": crate::t::miniapp_web_old_browser_hint(),
        "failed": crate::t::miniapp_web_failed(),
        "failedHint": crate::t::miniapp_web_failed_hint(),
    });
    set_api(&api, &strings.to_string());
}

/// One `window.webxdc` call from frame `label`.
async fn dispatch(label: &str, call: &serde_json::Value) -> Result<serde_json::Value, String> {
    let args = &call["args"];
    match call["op"].as_str().unwrap_or_default() {
        "get_updates" => {
            let serial = args["last_known_serial"].as_u64().unwrap_or(0);
            xdc::get_updates(label, serial, args["channel"].as_u64())
        }
        "send_update" => xdc::send_update(label, args["update"].clone()),
        "send_to_chat" => {
            use base64::Engine;
            let file = match args["file"].as_object() {
                Some(f) => {
                    let bytes = base64::engine::general_purpose::STANDARD
                        .decode(f.get("base64").and_then(|v| v.as_str()).unwrap_or_default())
                        .map_err(|e| e.to_string())?;
                    let name = vector_core::crypto::sanitize_filename(f.get("name").and_then(|v| v.as_str()).unwrap_or_default());
                    Some(crate::backend::pasted::hold_named(bytes, &name))
                }
                None => None,
            };
            let chat = CHATS.lock().ok().and_then(|c| c.get(label).cloned()).unwrap_or_default();
            let text = args["text"].as_str().filter(|t| !t.is_empty()).map(str::to_string);
            notify(Notice::SendToChat { chat, text, file });
            Ok(serde_json::Value::Null)
        }
        "import_files" => {
            let filter: ImportFilter = serde_json::from_value(args.clone()).unwrap_or_default();
            Ok(xdc::import_files(filter, |id, filter| notify(Notice::ImportFiles { id, filter })).await)
        }
        "presence_set" => {
            let rich: presence::Rich = serde_json::from_value(args.clone()).map_err(|e| e.to_string())?;
            presence::set(label, Some(rich));
            Ok(serde_json::Value::Null)
        }
        "presence_clear" => {
            presence::set(label, None);
            Ok(serde_json::Value::Null)
        }
        "voice_join" => voice::join(label, args["unplaced"].as_str()).await,
        "voice_change" => voice::change(label, serde_json::from_value(args["change"].clone()).map_err(|e| e.to_string())?),
        "voice_leave" => voice::leave(label).await,
        op => Err(format!("{op} is not available")), // i18n-exempt: reply to the Mini App's script
    }
}

async fn voice_topic(label: &str) -> Result<String, String> {
    core::rt_session(label).await
}

/// The page's audio, readied before the party opens it.
async fn prepare_voice() -> VoiceAudio {
    let _ = vector_media::calls::page::prepare().await;
    VoiceAudio
}

struct VoiceAudio;

impl VoiceAudio {
    fn failed(self) {
        vector_media::calls::page::release();
    }
}

fn voice_mic(label: &str, mic: voice::Mic) {
    js_mic(label, mic as i32);
}

fn voice_push(label: &str, state: serde_json::Value) {
    js_deliver(label, "voice", Some(state.to_string()), None);
}

fn ask_voice(label: &str, name: &str) {
    js_ask(label, &crate::t::miniapp_voice_title(name), &voice::ask_text(label), &crate::t::miniapp_voice_confirm(), &crate::t::dialog_cancel());
}

fn voice_arrived_muted(label: &str) {
    js_voice_card(label, &crate::t::voice_nobody_hears_yet(), "", &crate::t::start_unmute());
}

fn voice_nudge(label: &str, npub: &str) {
    notify(Notice::VoiceNudge { label: label.to_string(), npub: npub.to_string() });
}

/// Notes are the page's own here, so the overlay never asks.
pub fn pointer_hidden() -> bool {
    false
}

/// A card over the game's frame with an Unmute button, which the game can't press.
pub fn voice_card(label: &str, title: &str, body: &str, button: &str) {
    js_voice_card(label, title, body, button);
}

/// Each open frame's chat, where its `sendToChat` lands.
static CHATS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, String>>> =
    std::sync::LazyLock::new(Default::default);

/// Message `msg`'s video or track in the player window over the canvas, in place of whatever
/// plays there.
pub fn play(msg: String, title: String, url: String, audio: bool) -> Result<(), String> {
    if !page() {
        return Err(crate::t::miniapp_unsupported().into());
    }
    let title = if title.is_empty() { crate::t::miniapp_player().to_string() } else { title };
    match js_player(&msg, &title, &url, audio) {
        true => Ok(()),
        false => Err(crate::t::miniapp_unsupported().into()),
    }
}

fn my_npub() -> Option<String> {
    vector_core::my_public_key().and_then(|pk| pk.to_bech32().ok())
}

/// Who the app's `selfName` names: the account's nickname, display name or name.
fn self_name(npub: &str) -> String {
    let name = vector_core::STATE.try_lock().ok().and_then(|s| {
        s.get_profile(npub).and_then(|p| {
            [p.nickname().to_string(), p.display_name().to_string(), p.name().to_string()].into_iter().find(|n| !n.is_empty())
        })
    });
    name.unwrap_or_else(|| npub.to_string())
}

/// `miniapp_open`: one window per message (or per package, solo), focused when already open.
pub async fn open(
    file_path: String,
    chat_id: String,
    message_id: String,
    href: Option<String>,
    topic_id: Option<String>,
) -> Result<(), String> {
    if !page() {
        return Err(crate::t::miniapp_unsupported().into());
    }
    match js_check().as_deref() {
        Some("worker") => return Err(crate::t::miniapp_web_no_worker().into()),
        Some(_) => return Err(crate::t::miniapp_web_ip_host().into()),
        None => {}
    }
    if file_path.is_empty() {
        return Err(crate::t::miniapp_no_path().into());
    }
    let me = my_npub().ok_or_else(|| crate::t::miniapp_not_ready().to_string())?;
    let name = self_name(&me);
    let listing_of = |hash: &str| crate::backend::market::id_of_hash(hash);
    let p = core::prepare(&file_path, &chat_id, &message_id, topic_id.as_deref(), listing_of, (me.clone(), name)).await;
    let p = p?;
    let app_name = p.info["name"].as_str().unwrap_or_default().to_string();
    let app_id = p.info["file_hash"].as_str().unwrap_or_default().to_string();
    let multiplayer = p.info["multiplayer"].as_bool().unwrap_or(false);
    if p.open {
        js_focus(&p.label, href);
        presence::opened(&p.label, &app_name, &app_id, topic_id, presence::Seat { chat_id: &chat_id, message_id: &message_id, multiplayer });
        notify(Notice::Opened);
        return Ok(());
    }
    if p.info["isolated"].as_bool() == Some(true) && !js_can_isolate() {
        // Prepare started its realtime session; no window will end it.
        core::closed(p.label, Some(me)).await;
        let app = p.info["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string);
        return Err(crate::t::miniapp_web_isolated(app.unwrap_or_else(|| crate::t::miniapp_unnamed().to_string())).into());
    }
    let solo = chat_id.is_empty() || chat_id == "solo";
    let opened = match (solo, vector_core::xdc_state::invite::guest_topic(&chat_id)) {
        (true, _) => None,
        (false, Some(topic)) => vector_core::xdc_state::app::Opened::guest(topic).ok(),
        (false, None) => vector_core::xdc_state::app::Opened::open_at(&chat_id, &message_id, topic_id.as_deref()).await.ok(),
    };
    let key = p.info["partition"].as_str().unwrap_or_default().to_string();
    let mut info = p.info;
    info["app_sender"] = opened.as_ref().is_none_or(|o| o.is_app_sender).into();
    info["broadcast"] = opened.as_ref().is_some_and(|o| o.is_broadcast).into();
    info["send_update_max_size"] = vector_core::xdc_state::SEND_UPDATE_MAX_SIZE.into();
    info["vector_api"] = true.into();
    if let Ok(mut c) = CHATS.lock() {
        c.insert(p.label.clone(), presence::chat_of(&chat_id).unwrap_or_default().to_string());
    }
    let to = p.label.clone();
    xdc::register(
        &p.label,
        match (solo, opened) {
            (true, _) if !key.is_empty() => xdc::Mode::Solo(key),
            (_, Some(o)) => xdc::Mode::Shared(o),
            _ => xdc::Mode::Unshared,
        },
        std::sync::Arc::new(move |channel, list| {
            let msg = serde_json::json!({ "channel": channel, "list": list });
            js_deliver(&to, "updates", Some(msg.to_string()), None);
        }),
    );
    js_open(&info.to_string(), js_sys::Uint8Array::from(&p.bytes[..]), href);
    presence::opened(&p.label, &app_name, &app_id, topic_id, presence::Seat { chat_id: &chat_id, message_id: &message_id, multiplayer });
    notify(Notice::Opened);
    Ok(())
}

pub fn close(label: &str) {
    if page() {
        js_close(label);
    }
}

pub fn unread(_: bool) {}

/// Brings window `label` back in front.
pub fn resume(label: &str) {
    if page() {
        js_focus(label, None);
    }
}

static PHONE_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A Mini App fills the screen with its overlay closed: notices show over it.
pub fn set_phone_up(up: bool) {
    PHONE_UP.store(up, std::sync::atomic::Ordering::Relaxed);
}

pub fn phone_up() -> bool {
    PHONE_UP.load(std::sync::atomic::Ordering::Relaxed) && page() && js_immersive()
}

/// A message notice over game `label`'s window, which a tap turns into the overlay on its chat.
pub fn phone_toast(label: &str, title: &str, body: &str, _avatar: &str, _: &gpui::App) {
    if page() {
        js_toast(label, title, body);
    }
}

/// The browser hid the game window itself as the overlay opened.
pub fn overlay_shown(_label: &str) {}

/// The overlay over `label` closed: its window shows again.
pub fn overlay_closed(label: &str) {
    if page() {
        js_overlay_closed(label);
    }
}

/// The overlay over `label` closed onto Vector: its window stays out of sight.
pub fn overlay_parked(label: &str) {
    if page() {
        js_overlay_parked(label);
    }
}

/// The instance's app message expired or was deleted: its windows close.
pub fn close_instance(topic: Option<&str>, message_id: Option<&str>) {
    for label in xdc::labels_of(topic, message_id) {
        close(&label);
    }
}

/// A Mini App window is open.
pub async fn any_open() -> bool {
    !core::open_labels().is_empty()
}

#[cfg(feature = "devctl")]
pub async fn open_labels() -> Vec<String> {
    core::open_labels()
}

/// An account swap: every session ends while the outgoing client can still say so.
pub async fn end_for_account_swap() {
    core::end_sessions().await;
    for label in core::open_labels() {
        close(&label);
        presence::closed(&label);
        core::closed(label, None).await;
    }
}

/// A peer's realtime signal, from a DM or a Community channel.
pub async fn on_peer_signal(chat_id: &str, npub: &str, topic_id: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
    if node_addr.is_some() && my_npub().is_some_and(|me| me != npub) {
        // `window.vector.presence.onJoin`: someone came in, from a profile's Join or the chat.
        let join = serde_json::json!({ "addr": npub }).to_string();
        for label in presence::labels_for(topic_id) {
            js_deliver(&label, "presence-join", Some(join.clone()), None);
        }
    }
    core::on_signal(chat_id, npub, topic_id, node_addr, event_id, created_at).await;
}

/// What a package's card shows.
#[derive(Clone)]
#[allow(dead_code)]
pub struct Info {
    pub name: String,
    pub icon: Option<PathBuf>,
    pub uses_realtime: bool,
    pub hash: String,
    pub description: String,
    pub version: String,
    pub source: Option<String>,
}

/// The package's icon in the picture cache, sealed as every cached file is.
async fn icon_file(hash: &str, icon: &Option<(Vec<u8>, &'static str)>) -> Option<PathBuf> {
    let (bytes, mime) = icon.as_ref()?;
    let dir = vector_core::db::get_app_data_dir().ok()?.join("cache").join("miniapp_icons");
    let (bytes, ext) = if vector_core::svg::looks_like_svg(bytes) {
        (vector_core::svg::rasterize_png(bytes, 256).ok()?, "png".to_string())
    } else {
        (bytes.clone(), vector_core::crypto::extension_from_mime(mime))
    };
    let path = dir.join(format!("xdc-{}.{ext}", hash.to_ascii_lowercase()));
    if !crate::backend::images::store::has(&path) {
        crate::backend::images::store::put(&path, &bytes).await.ok()?;
    }
    Some(path)
}

/// `miniapp_load_info`: the package's listing, read once and kept per path.
pub async fn info(file_path: String) -> Result<Info, String> {
    if file_path.is_empty() {
        return Err(crate::t::miniapp_no_path().into());
    }
    if let Some(i) = infos().lock().unwrap_or_else(|e| e.into_inner()).get(&file_path) {
        return Ok(i.clone());
    }
    let (_, pkg) = core::read(&file_path).await?;
    let info = Info {
        name: crate::kit::one_line(&pkg.manifest.name).into_owned(),
        icon: icon_file(&pkg.file_hash, &pkg.icon).await,
        uses_realtime: pkg.uses_realtime,
        hash: pkg.file_hash,
        description: pkg.manifest.description,
        version: pkg.manifest.version,
        source: pkg.manifest.source_code_url,
    };
    infos().lock().unwrap_or_else(|e| e.into_inner()).insert(file_path, info.clone());
    Ok(info)
}

/// A listing's icon (`Some(None)`: it has none); None when the package can't be read now.
/// Web packages keep no icon files.
pub fn cached_icon(_hash_hex: &str) -> Option<PathBuf> {
    None
}

pub async fn grid_icon(src: String) -> Option<Option<PathBuf>> {
    info(src).await.ok().map(|i| i.icon)
}

struct Infos;
fn infos() -> std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Info>>> {
    vector_core::db::current_session().scoped::<Infos, _>()
}

/// Browser frames need no warm-up.
pub fn warm_soon() {}

/// The headless SoundCloud widget is desktop and Android only: the web keeps the player window.
pub const SC: &str = "scplayer";

pub fn sc_open(_url: String) -> Result<(), String> {
    Err(crate::t::miniapp_unsupported().to_string())
}

pub fn sc_send(_method: &str, _value: serde_json::Value) {}

pub fn sc_close() {}

pub const INLINE_VIEW: u32 = 1;

pub fn inline_supported() -> bool {
    false
}

pub fn inline_open(_msg: String, _url: String, _window: gpui::AnyWindowHandle) -> Result<(), String> {
    Err(crate::t::miniapp_unsupported().to_string())
}

pub fn inline_pause() {}

pub fn inline_close() {}

pub fn inline_exit_fullscreen() {}

pub fn inline_hole() -> gpui::AnyElement {
    use gpui::IntoElement;
    gpui::Empty.into_any_element()
}

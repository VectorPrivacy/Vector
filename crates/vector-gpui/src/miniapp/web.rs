//! Mini Apps on Vector Web: each app in a sandboxed iframe on an origin of its own, over the
//! canvas (`web/miniapps.js`). Packages, permissions and realtime channels are Vector Web's own
//! (`vector_media::web_miniapps`).

use std::path::PathBuf;
use std::sync::OnceLock;

use nostr_sdk::prelude::ToBech32;
use vector_media::web_miniapps as core;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;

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
    #[wasm_bindgen(js_namespace = __vectorMiniApps, js_name = deliver)]
    fn js_deliver(label: &str, event: &str, data: Option<String>, bytes: Option<js_sys::Uint8Array>);
}

/// The page glue loaded: a build without it has no Mini Apps.
fn page() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__vectorMiniApps")).is_ok_and(|v| !v.is_undefined())
}

/// What the main window hears: a Mini App window came or went, or the player's news.
pub enum Notice {
    Opened,
    Closed,
    #[allow(dead_code)]
    Failed(String),
    /// YouTube refused to play message `.0`'s video here, with its error code.
    #[allow(dead_code)]
    Refused(String, i64),
    #[allow(dead_code)]
    Browse(String),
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
    let strings = serde_json::json!({
        "unnamed": crate::t::miniapp_unnamed(),
        "maximize": crate::t::window_maximize(),
        "close": crate::t::window_close(),
        "exit": crate::t::miniapp_web_exit(),
        "oldBrowser": crate::t::miniapp_web_old_browser(),
        "oldBrowserHint": crate::t::miniapp_web_old_browser_hint(),
        "failed": crate::t::miniapp_web_failed(),
        "failedHint": crate::t::miniapp_web_failed_hint(),
    });
    set_api(&api, &strings.to_string());
}

/// The browser has no player window; link cards open their page instead.
pub fn play(_msg: String, _title: String, _url: String, _audio: bool) -> Result<(), String> {
    Err(crate::t::miniapp_unsupported().into())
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
    let p = core::prepare(&file_path, &chat_id, &message_id, topic_id.as_deref(), None, (me.clone(), name)).await;
    let p = p?;
    if p.open {
        js_focus(&p.label, href);
        return Ok(());
    }
    if p.info["isolated"].as_bool() == Some(true) && !js_can_isolate() {
        // Prepare started its realtime session; no window will end it.
        core::closed(p.label, Some(me)).await;
        let app = p.info["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string);
        return Err(crate::t::miniapp_web_isolated(app.unwrap_or_else(|| crate::t::miniapp_unnamed().to_string())).into());
    }
    js_open(&p.info.to_string(), js_sys::Uint8Array::from(&p.bytes[..]), href);
    notify(Notice::Opened);
    Ok(())
}

pub fn close(label: &str) {
    if page() {
        js_close(label);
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
        core::closed(label, None).await;
    }
}

/// A peer's realtime signal, from a DM or a Community channel.
pub async fn on_peer_signal(chat_id: &str, npub: &str, topic_id: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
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
    let path = dir.join(format!("{hash}.{ext}"));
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

struct Infos;
fn infos() -> std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Info>>> {
    vector_core::db::current_session().scoped::<Infos, _>()
}

/// Browser frames need no warm-up.
pub fn warm_soon() {}

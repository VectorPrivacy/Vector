//! Notify When Closed in the browser (`web/push.js`): the browser's subscription becomes this
//! account's sealed-push device, and `/sw.js` reads the contact names and privacy it shows
//! from Cache Storage, written here.

use std::cell::{Cell, RefCell};
use std::future::Future;

use js_sys::{Array, Function, Promise, Reflect};
use serde_json::json;
use vector_core::community::bells::phone;
use vector_core::push::{self, Device};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Push {
    Off,
    /// Asked for; the subscription is on its way.
    #[allow(dead_code)]
    Busy,
    On,
}

thread_local! {
    static STATUS: Cell<Option<Push>> = const { Cell::new(None) };
    static HOOKS: RefCell<Vec<Closure<dyn Fn(JsValue)>>> = const { RefCell::new(Vec::new()) };
}

/// A push lease renews this often while its chat stays on screen; the pusher holds for 45 s.
const LEASE_RENEW_MS: u64 = 20_000;

fn api() -> Option<JsValue> {
    Reflect::get(&js_sys::global(), &"__vectorPush".into()).ok().filter(JsValue::is_object) // i18n-exempt: JS global
}

fn call(name: &str, args: &[JsValue]) -> Option<JsValue> {
    let api = api()?;
    let f: Function = Reflect::get(&api, &name.into()).ok()?.dyn_into().ok()?;
    f.apply(&api, &args.iter().collect::<Array>()).ok()
}

async fn settle(v: Option<JsValue>) -> Result<JsValue, String> {
    let v = v.ok_or_else(|| crate::t::settings_push_unavailable().to_string())?;
    match v.clone().dyn_into::<Promise>() {
        Ok(p) => JsFuture::from(p).await.map_err(|e| e.as_string().unwrap_or_else(|| format!("{e:?}"))),
        Err(_) => Ok(v),
    }
}

/// This browser's push, or None when it can't deliver one (a private window, or iOS outside
/// the Home Screen).
pub fn status() -> Option<Push> {
    STATUS.with(Cell::get)
}

/// Whether this browser is a phone's, whose use holds no other's pushes.
pub fn on_a_phone() -> bool {
    api().and_then(|a| Reflect::get(&a, &"phone".into()).ok()).is_some_and(|v| v.is_truthy()) // i18n-exempt: JS property
}

async fn recheck() {
    let s = settle(call("status", &[])).await.ok().and_then(|v| v.as_string());
    STATUS.with(|c| {
        c.set(match s.as_deref() {
            Some("on") => Some(Push::On),
            Some("off" | "denied") => Some(Push::Off),
            _ => None,
        })
    });
    super::emit("push_state", json!({}));
}

async fn adopt(device: JsValue) -> Result<(), String> {
    let json = device.as_string().ok_or_else(|| crate::t::settings_push_unavailable().to_string())?;
    let device: Device = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    push::adopt(device).await
}

/// Notification pictures already made, by cached file: the name there changes with the picture.
#[derive(Default)]
struct Icons(std::sync::Mutex<std::collections::HashMap<String, String>>);

/// A small copy of a cached avatar, carried inside the sealed state: the worker can't open the
/// cache, and fetches nothing.
async fn icon(path: &str) -> Option<String> {
    let icons = vector_core::db::current_session().scoped::<Icons, Icons>();
    if let Some(made) = icons.0.lock().unwrap_or_else(|e| e.into_inner()).get(path) {
        return Some(made.clone());
    }
    let sealed = vector_core::webfiles::read(std::path::Path::new(path)).await.ok()?;
    let plain = vector_core::vcache::unseal(sealed).ok()?;
    let made = settle(call("thumb", &[js_sys::Uint8Array::from(plain.as_slice()).into()])).await.ok()?.as_string()?;
    icons.0.lock().unwrap_or_else(|e| e.into_inner()).insert(path.to_string(), made.clone());
    Some(made)
}

/// Who each handle is and how much a notification may show, Streamer Mode included.
async fn write_state() {
    // Locked or switched away, names read as empty: what the worker has stays.
    if vector_core::my_public_key().is_none() || !vector_core::db::writes_to_live_account() {
        return;
    }
    let mut contacts = push::worker_contacts().await;
    for contact in contacts.as_object_mut().into_iter().flat_map(|c| c.values_mut()) {
        let path = contact.as_object_mut().and_then(|c| c.remove("avatar"));
        if let Some(path) = path.as_ref().and_then(|p| p.as_str())
            && let Some(icon) = icon(path).await
        {
            contact["icon"] = icon.into();
        }
    }
    let state = json!({
        "v": 1,
        "enabled": push::device().is_some(),
        "privacy": vector_core::notify::ContentPrivacy::load().as_str(),
        "streamer": vector_core::synced_prefs::load_settings().streamer.on,
        "contacts": contacts,
        "bells": phone::worker_state().await,
    });
    // A lock during the awaits above empties what they read.
    if vector_core::my_public_key().is_none() || !vector_core::db::writes_to_live_account() {
        return;
    }
    let _ = settle(call("writeState", &[state.to_string().into()])).await;
}

/// Rewrites what the service worker shows, as after Streamer Mode went live.
pub fn refresh_state() {
    if push::device().is_some() {
        vector_core::db::spawn_bound(write_state());
    }
}

/// Starts the browser's subscribe before returning: iOS allows it only within the tap.
pub fn enable() -> impl Future<Output = Result<(), String>> {
    let started = call("enable", &[]);
    async move {
        let out = match settle(started).await {
            Ok(device) => adopt(device).await,
            Err(e) => Err(e),
        };
        if out.is_ok() {
            write_state().await;
        }
        recheck().await;
        out
    }
}

/// Every contact holding this browser's ticket is told to forget it.
pub async fn disable() -> Result<(), String> {
    let out = push::disable().await;
    let _ = settle(call("disable", &[])).await;
    write_state().await;
    recheck().await;
    out
}

/// The account is leaving this browser: its subscription and what the worker kept go with it.
pub async fn forget() {
    let _ = push::disable().await;
    let _ = settle(call("forget", &[])).await;
    recheck().await;
}

/// The unread total on the Home Screen icon.
pub fn badge(total: u64) {
    call("badge", &[JsValue::from_f64(total as f64)]);
}

/// Signed in: the subscription re-checked and handed to this account, and the worker's names
/// refreshed.
pub async fn signed_in() {
    hooks();
    let _ = settle(call("prepare", &[])).await;
    if let Ok(device) = settle(call("sync", &[])).await {
        if !device.is_null() {
            if let Err(e) = adopt(device).await {
                vector_core::log_warn!("[Push] subscription not taken: {}", e);
            }
        }
    }
    recheck().await;
    if push::device().is_some() {
        write_state().await;
    }
    vector_core::db::spawn_bound(watch_viewed());
}

/// The chat on screen holds its contact's pushes at the pusher, on a lease renewed while it
/// stays there: iOS shows every push it receives, even for the conversation already open.
async fn watch_viewed() {
    let (mut viewed, mut held): (Option<String>, Option<String>) = (None, None);
    let mut renewed = 0u64;
    let mut written = phone::writes();
    loop {
        vector_core::rt::time::sleep(std::time::Duration::from_secs(5)).await;
        if push::device().is_none() {
            continue;
        }
        if std::mem::replace(&mut written, phone::writes()) != written {
            write_state().await;
        }
        let chat = vector_core::state::get_active_chat().filter(|_| visible());
        if let (Some(c), true) = (&chat, chat != viewed) {
            call("closeChat", &[c.as_str().into()]);
        }
        viewed = chat.clone();
        let contact = chat.filter(|c| c.starts_with("npub1"));
        let now = js_sys::Date::now() as u64;
        if contact != held || (contact.is_some() && now - renewed > LEASE_RENEW_MS) {
            held = contact.clone();
            renewed = now;
            let _ = push::viewing(contact).await;
        }
    }
}

fn visible() -> bool {
    let doc = Reflect::get(&js_sys::global(), &"document".into()).unwrap_or_default();
    Reflect::get(&doc, &"visibilityState".into()).ok().and_then(|v| v.as_string()).as_deref() == Some("visible")
}

fn hooks() {
    let Some(hooks) = api().and_then(|a| Reflect::get(&a, &"hooks".into()).ok()) else { return };
    HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        if !h.is_empty() {
            return;
        }
        let opened = Closure::<dyn Fn(JsValue)>::new(|chat: JsValue| {
            if let Some(chat) = chat.as_string() {
                super::emit("deep_link_action", json!({ "action_type": "chat", "target": chat }));
            }
        });
        // Names change while open; the worker reads them only after the page is gone.
        let hidden = Closure::<dyn Fn(JsValue)>::new(|_| {
            if push::device().is_some() {
                vector_core::db::spawn_bound(write_state());
            }
        });
        let _ = Reflect::set(&hooks, &"opened".into(), opened.as_ref());
        let _ = Reflect::set(&hooks, &"hidden".into(), hidden.as_ref());
        h.push(opened);
        h.push(hidden);
    });
}

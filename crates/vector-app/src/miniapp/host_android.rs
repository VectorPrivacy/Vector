//! Mini Apps on Android: a full-screen WebView over GPUI's surface (`gpui/MiniAppHost.kt`), its
//! files served from here through `shouldInterceptRequest`, its bridge the same `window.ipc`
//! the desktop's wry views speak. One page shows at a time; the player is a page too.

use std::sync::OnceLock;
use std::time::Duration;

use gpui::App;
use jni::JNIEnv;
use jni::objects::{GlobalRef, JByteArray, JClass, JObject, JObjectArray, JString, JValue};
use jni::sys::{jboolean, jlong};

use super::{Event, INLINE, INLINE_VIEW, PLAYER, PlayerSpec, SC, Spec};
use crate::android::utils::{jni_fence, with_android_context};

static EVENTS: OnceLock<Box<dyn Fn(Event) + Send + Sync>> = OnceLock::new();
static CLASS: OnceLock<GlobalRef> = OnceLock::new();

pub fn start(events: impl Fn(Event) + Send + Sync + 'static) {
    let _ = EVENTS.set(Box::new(events));
    gpui::set_native_view_sink(place);
}

pub fn attach(_cx: &mut App) {}

fn emit(e: Event) {
    if let Some(f) = EVENTS.get() {
        f(e);
    }
}

/// Calls static `MiniAppHost.<method>` with string (or null) arguments.
fn call(method: &str, sig: &str, args: &[Option<&str>]) -> Result<(), String> {
    with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let class = host_class(env, ctx)?;
        let mut owned = Vec::with_capacity(args.len());
        for a in args {
            owned.push(match a {
                Some(s) => JObject::from(env.new_string(s).map_err(err)?),
                None => JObject::null(),
            });
        }
        let values: Vec<JValue> = owned.iter().map(JValue::Object).collect();
        let class: &JClass = class.as_obj().into();
        let out = env.call_static_method(class, method, sig, &values);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(drop).map_err(err)
    })
}

const S2: &str = "(Ljava/lang/String;Ljava/lang/String;)V";

/// The player page at `url` in a WebView over GPUI's surface, placed where the window punches
/// the hole for [`INLINE_VIEW`].
pub fn inline(url: &str) -> Result<(), String> {
    call("inline", S2, &[Some(url), Some(super::PLAYER_SHIM)])
}

/// Each frame's hole for the inline player, in device pixels: its whole bounds and the part shown.
fn place(views: &[gpui::NativeView]) {
    let v = views.iter().find(|v| v.id == INLINE_VIEW);
    let px = |f: gpui::ScaledPixels| f.0.round() as i32;
    let ints = v.map_or([0; 8], |v| {
        [
            px(v.bounds.origin.x),
            px(v.bounds.origin.y),
            px(v.bounds.size.width),
            px(v.bounds.size.height),
            px(v.clip.origin.x),
            px(v.clip.origin.y),
            px(v.clip.size.width),
            px(v.clip.size.height),
        ]
    });
    static LAST: std::sync::Mutex<Option<(bool, [i32; 8])>> = std::sync::Mutex::new(None);
    let now = (v.is_some(), ints);
    if LAST.lock().map(|mut l| l.replace(now) == Some(now)).unwrap_or(false) {
        return;
    }
    if cfg!(feature = "test-build") {
        log::warn!("inline place {now:?}"); // i18n-exempt: test build log
    }
    let _ = with_android_context(|env, ctx| {
        let class = host_class(env, ctx)?;
        let mut args = vec![JValue::Bool(u8::from(v.is_some()))];
        args.extend(ints.iter().map(|&i| JValue::Int(i)));
        let class: &JClass = class.as_obj().into();
        if env.call_static_method(class, "place", "(ZIIIIIIII)V", &args).is_err() {
            let _ = env.exception_clear();
        }
        Ok::<(), String>(())
    });
}

pub fn open(spec: Spec) -> Result<(), String> {
    if spec.isolated.is_some() {
        return Err(crate::t::miniapp_unsupported().to_string());
    }
    let host = url::Url::parse(&spec.url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default();
    call(
        "open",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
        &[Some(&spec.label), Some(&host), Some(&spec.url), Some(&spec.init), Some(&spec.farewell), Some(&spec.title)],
    )
}

pub fn player(spec: PlayerSpec) -> Result<(), String> {
    if spec.hidden {
        return call("headless", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", &[Some(spec.label), Some(&spec.url), Some(super::PLAYER_SHIM)]);
    }
    let ratio = (spec.size.1 / spec.size.0.max(1.)).to_string();
    call(
        "player",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
        &[Some(&spec.url), Some(&spec.title), Some(super::PLAYER_SHIM), Some(&ratio)],
    )
}

pub fn focus(label: &str, navigate: Option<String>) {
    let _ = call("focus", S2, &[Some(label), navigate.as_deref()]);
}

pub fn eval(label: &str, js: String) {
    let _ = call("eval", S2, &[Some(label), Some(&js)]);
}

/// Gone at once, with no farewell page: an account swap.
pub fn destroy(label: &str) {
    let _ = call("destroy", "(Ljava/lang/String;)V", &[Some(label)]);
}

pub fn close(label: &str) {
    let _ = call("close", "(Ljava/lang/String;)V", &[Some(label)]);
}

/// A message notice over game `label`'s page, with the sender's picture as ARGB rows.
pub fn toast(label: &str, title: &str, body: &str, face: Option<&super::Face>) {
    let _ = with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let class = host_class(env, ctx)?;
        let class: &JClass = class.as_obj().into();
        let [label, title, body] = [label, title, body].map(|s| env.new_string(s));
        let (label, title, body) = (label.map_err(err)?, title.map_err(err)?, body.map_err(err)?);
        let (argb, width) = face.map_or((&[][..], 0), |f| (&f.argb[..], f.width));
        let pixels = env.new_int_array(argb.len() as i32).map_err(err)?;
        env.set_int_array_region(&pixels, 0, argb).map_err(err)?;
        let args = [JValue::Object(&label), JValue::Object(&title), JValue::Object(&body), JValue::Object(&pixels), JValue::Int(width)];
        let out = env.call_static_method(class, "toast", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;[II)V", &args);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(drop).map_err(err)
    });
}

/// Game `label`'s party microphone on its edge tab: 0 none, 1 live, 2 muted.
pub fn mic(label: &str, state: i32) {
    let _ = with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let class = host_class(env, ctx)?;
        let class: &JClass = class.as_obj().into();
        let label = env.new_string(label).map_err(err)?;
        let out = env.call_static_method(class, "mic", "(Ljava/lang/String;I)V", &[JValue::Object(&label), JValue::Int(state)]);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(drop).map_err(err)
    });
}

/// The host's own yes-or-no over game `label`'s page, which the page can't reach.
pub fn ask(label: &str, title: &str, text: &str, yes: &str, no: &str) {
    let asked = with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let class = host_class(env, ctx)?;
        let class: &JClass = class.as_obj().into();
        let [a, b, c, d, e] = [label, title, text, yes, no].map(|s| env.new_string(s));
        let (a, b, c, d, e) = (a.map_err(err)?, b.map_err(err)?, c.map_err(err)?, d.map_err(err)?, e.map_err(err)?);
        let args = [JValue::Object(&a), JValue::Object(&b), JValue::Object(&c), JValue::Object(&d), JValue::Object(&e)];
        let out = env.call_static_method(class, "ask", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", &args);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(drop).map_err(err)
    });
    if asked.is_err() {
        super::voice::answer(label, false);
    }
}

/// A card over game `label`'s page with an Unmute button, answered through [`voice::unmute`].
///
/// [`voice::unmute`]: super::voice::unmute
pub fn voice_card(label: &str, title: &str, body: &str, button: &str) {
    let _ = call("voiceCard", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", &[Some(label), Some(title), Some(body), Some(button)]);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeVoiceUnmute(mut env: JNIEnv, _class: JClass, label: JString) {
    let label = string(&mut env, &label);
    jni_fence("MiniAppHost.nativeVoiceUnmute", || (), move || super::voice::unmute(&label))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeAnswer(mut env: JNIEnv, _class: JClass, label: JString, yes: jboolean) {
    let label = string(&mut env, &label);
    jni_fence("MiniAppHost.nativeAnswer", || (), move || super::voice::answer(&label, yes != 0))
}

/// Writes game `label`'s page, as it stood when its overlay opened, to `path` as a PNG. Blocking.
pub fn save_shot(label: &str, path: &str) -> bool {
    with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let class = host_class(env, ctx)?;
        let class: &JClass = class.as_obj().into();
        let (label, path) = (env.new_string(label).map_err(err)?, env.new_string(path).map_err(err)?);
        let args = [JValue::Object(&label), JValue::Object(&path)];
        let out = env.call_static_method(class, "saveShot", "(Ljava/lang/String;Ljava/lang/String;)Z", &args).and_then(|v| v.z());
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map_err(err)
    })
    .unwrap_or(false)
}

/// Whether anything is unread in Vector: the edge tab's colour.
pub fn unread(any: bool) {
    let _ = with_android_context(|env, ctx| {
        let class = host_class(env, ctx)?;
        let class: &JClass = class.as_obj().into();
        if env.call_static_method(class, "unread", "(Z)V", &[JValue::Bool(u8::from(any))]).is_err() {
            let _ = env.exception_clear();
        }
        Ok::<(), String>(())
    });
}

/// The overlay over `label` is on screen: its page can step aside.
pub fn overlay_shown(label: &str) {
    let _ = call("overlayShown", "(Ljava/lang/String;)V", &[Some(label)]);
}

/// The overlay over `label` closed: its page resumes.
pub fn overlay_closed(label: &str) {
    let _ = call("overlayClosed", "(Ljava/lang/String;)V", &[Some(label)]);
}

/// The overlay over `label` closed onto Vector: its page is minimised.
pub fn overlay_parked(label: &str) {
    let _ = call("overlayParked", "(Ljava/lang/String;)V", &[Some(label)]);
}

fn host_class(env: &mut JNIEnv, ctx: &JObject) -> Result<&'static GlobalRef, String> {
    if let Some(c) = CLASS.get() {
        return Ok(c);
    }
    let err = |e: jni::errors::Error| format!("{e:?}");
    let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
    let name = env.new_string("io.vectorapp.ui.MiniAppHost").map_err(err)?;
    let class = env
        .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
        .and_then(|v| v.l())
        .map_err(err)?;
    let global = env.new_global_ref(class).map_err(err)?;
    Ok(CLASS.get_or_init(|| global))
}

fn string(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(Into::into).unwrap_or_default()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeIpc(mut env: JNIEnv, _class: JClass, label: JString, body: JString) {
    let label = string(&mut env, &label);
    let body = string(&mut env, &body);
    jni_fence("MiniAppHost.nativeIpc", || (), move || {
        if label == INLINE {
            emit(Event::Inline(body));
        } else if label == PLAYER || label == SC {
            emit(Event::Player(body));
        } else {
            emit(Event::Ipc(label, body));
        }
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeClosed(mut env: JNIEnv, _class: JClass, label: JString) {
    let label = string(&mut env, &label);
    jni_fence("MiniAppHost.nativeClosed", || (), move || emit(Event::Closed(label)))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeOverlay(mut env: JNIEnv, _class: JClass, label: JString, open: jboolean) {
    let label = string(&mut env, &label);
    jni_fence("MiniAppHost.nativeOverlay", || (), move || emit(Event::Overlay(label, open != 0)))
}

/// `played` in milliseconds; negative once the page is no longer parked.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeParked(mut env: JNIEnv, _class: JClass, label: JString, played: jlong) {
    let label = string(&mut env, &label);
    jni_fence("MiniAppHost.nativeParked", || (), move || emit(Event::Parked(label, u64::try_from(played).ok())))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeFailed(mut env: JNIEnv, _class: JClass, label: JString, error: JString) {
    let label = string(&mut env, &label);
    let error = string(&mut env, &error);
    jni_fence("MiniAppHost.nativeFailed", || (), move || emit(Event::Failed(label, error)))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeBrowse(mut env: JNIEnv, _class: JClass, url: JString) {
    let url = string(&mut env, &url);
    jni_fence("MiniAppHost.nativeBrowse", || (), move || emit(Event::Browse(url)))
}

/// The permissions the user granted the app in `label`, comma-separated, for the WebView's own
/// camera and microphone prompts.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeGranted<'a>(mut env: JNIEnv<'a>, _class: JClass<'a>, label: JString<'a>) -> JString<'a> {
    let label = string(&mut env, &label);
    let granted = jni_fence("MiniAppHost.nativeGranted", String::new, move || {
        tauri::async_runtime::block_on(async move {
            let Some(instance) = vector_media::miniapps::apps().get_instance(&label).await else { return String::new() };
            vector_core::db::miniapps::get_miniapp_granted_permissions(&instance.package.hash_hex()).unwrap_or_default()
        })
    });
    env.new_string(granted).unwrap_or_else(|_| JString::from(JObject::null()))
}

/// One request from `label`'s page, answered into `reply` (`MiniAppHost.Served`). Runs on the
/// WebView's request thread, which may block.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_ui_MiniAppHost_nativeServe<'a>(
    mut env: JNIEnv<'a>,
    _class: JClass<'a>,
    label: JString<'a>,
    method: JString<'a>,
    url: JString<'a>,
    headers: JObjectArray<'a>,
    reply: JObject<'a>,
) -> jboolean {
    let label = string(&mut env, &label);
    let method = string(&mut env, &method);
    let url = string(&mut env, &url);
    let mut pairs = Vec::new();
    let n = env.get_array_length(&headers).unwrap_or(0);
    for i in 0..n {
        if let Ok(o) = env.get_object_array_element(&headers, i) {
            pairs.push(string(&mut env, &JString::from(o)));
        }
    }
    let answer = jni_fence("MiniAppHost.nativeServe", || None, move || {
        let mut req = http::Request::builder().method(method.as_str()).uri(url.as_str());
        for kv in pairs.chunks_exact(2) {
            req = req.header(kv[0].as_str(), kv[1].as_str());
        }
        let req = req.body(Vec::new()).ok()?;
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        vector_media::miniapps::serve(&label, req, move |r| {
            let _ = tx.send(r);
        });
        rx.recv_timeout(Duration::from_secs(30)).ok()
    });
    let Some(resp) = answer else { return 0 };
    let status = resp.status();
    let mut flat: Vec<String> = Vec::new();
    for (k, v) in resp.headers() {
        if let Ok(v) = v.to_str() {
            flat.push(k.as_str().to_string());
            flat.push(v.to_string());
        }
    }
    let set = (|| -> jni::errors::Result<()> {
        let strings = env.find_class("java/lang/String")?;
        let arr = env.new_object_array(flat.len() as i32, &strings, JObject::null())?;
        for (i, s) in flat.iter().enumerate() {
            let js = env.new_string(s)?;
            env.set_object_array_element(&arr, i as i32, &js)?;
        }
        let body: JByteArray = env.byte_array_from_slice(resp.body())?;
        let reason = env.new_string(status.canonical_reason().unwrap_or("OK"))?;
        env.call_method(
            &reply,
            "set",
            "(ILjava/lang/String;[Ljava/lang/String;[B)V",
            &[JValue::Int(i32::from(status.as_u16())), JValue::Object(&reason), JValue::Object(&arr), JValue::Object(&body)],
        )?;
        Ok(())
    })();
    if set.is_err() {
        let _ = env.exception_clear();
        return 0;
    }
    1
}

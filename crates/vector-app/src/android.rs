//! The desktop client's Android glue: the media crate's, and the content URIs a share or a
//! picker hands over.

pub use vector_media::android::*;

#[path = "../shared/src/android/filesystem.rs"]
#[allow(dead_code)]
pub mod filesystem;

use std::path::PathBuf;
use std::sync::OnceLock;

/// A folder `Context` names, by its getter.
fn folder(getter: &str) -> Option<PathBuf> {
    utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let dir = env.call_method(ctx, getter, "()Ljava/io/File;", &[]).and_then(|v| v.l()).map_err(err)?;
        let path = env.call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[]).and_then(|v| v.l()).map_err(err)?;
        let path: String = env.get_string(&jni::objects::JString::from(path)).map_err(err)?.into();
        Ok(PathBuf::from(path))
    })
    .ok()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_vectorapp_NetworkWatch_nativeNetwork(_env: jni::JNIEnv, _object: jni::objects::JObject, usable: jni::sys::jboolean) {
    vector_core::netstate::set_usable(usable != 0);
}

/// Whether a keyboard or mouse, and a controller, are attached.
pub fn input_devices() -> (bool, bool) {
    const SOURCE_GAMEPAD: i32 = 0x401;
    const SOURCE_JOYSTICK: i32 = 0x0100_0010;
    const SOURCE_MOUSE: i32 = 0x2002;
    const KEYBOARD_TYPE_ALPHABETIC: i32 = 2;
    utils::with_android_context(|env, _| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let class = env.find_class("android/view/InputDevice").map_err(err)?;
        let ids = env.call_static_method(&class, "getDeviceIds", "()[I", &[]).and_then(|v| v.l()).map_err(err)?;
        let ids = jni::objects::JIntArray::from(ids);
        let mut all = vec![0; env.get_array_length(&ids).map_err(err)? as usize];
        env.get_int_array_region(&ids, 0, &mut all).map_err(err)?;
        let (mut keys, mut pad) = (false, false);
        for id in all {
            env.with_local_frame(4, |env| -> jni::errors::Result<()> {
                let device = env.call_static_method(&class, "getDevice", "(I)Landroid/view/InputDevice;", &[jni::objects::JValue::Int(id)])?.l()?;
                if device.is_null() || env.call_method(&device, "isVirtual", "()Z", &[])?.z()? {
                    return Ok(());
                }
                let sources = env.call_method(&device, "getSources", "()I", &[])?.i()?;
                let keyboard = env.call_method(&device, "getKeyboardType", "()I", &[])?.i()?;
                keys |= keyboard == KEYBOARD_TYPE_ALPHABETIC || sources & SOURCE_MOUSE == SOURCE_MOUSE;
                pad |= sources & SOURCE_GAMEPAD == SOURCE_GAMEPAD || sources & SOURCE_JOYSTICK == SOURCE_JOYSTICK;
                Ok(())
            })
            .map_err(err)?;
        }
        Ok((keys, pad))
    })
    .unwrap_or_default()
}

/// The app's data folder: where the Tauri client keeps its accounts.
pub fn data_dir() -> Option<&'static PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| folder("getDataDir")).as_ref()
}

pub fn cache_dir() -> Option<&'static PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| folder("getCacheDir")).as_ref()
}

/// The shell's own text in the app's language, kept by `io.vectorapp.Strings` for its
/// notifications, channels and prompts.
pub fn send_strings() {
    use crate::t;
    use jni::objects::{JClass, JValue};
    let table: [(&str, gpui::SharedString); 57] = [
        ("android-call-incoming", t::android_call_incoming()),
        ("android-call-incoming-video", t::android_call_incoming_video()),
        ("android-call-missed", t::android_call_missed()),
        ("android-call-decline", t::android_call_decline()),
        ("android-call-answer", t::android_call_answer()),
        ("android-call-voice", t::android_call_voice()),
        ("android-call-video", t::android_call_video()),
        ("android-call-muted", t::android_call_muted()),
        ("android-call-mute", t::android_call_mute()),
        ("android-call-unmute", t::android_call_unmute()),
        ("android-call-ongoing", t::android_call_ongoing()),
        ("android-call-return", t::android_call_return()),
        ("android-call-leave", t::android_call_leave()),
        ("android-call-connecting", t::call_connecting()),
        ("android-call-ended", t::call_ended()),
        ("android-call-hang-up", t::call_hang_up()),
        ("android-call-unlock", t::android_call_unlock()),
        ("android-call-camera", t::call_stream_camera()),
        ("android-call-speaker", t::call_sound_speaker()),
        ("android-call-bluetooth", t::call_sound_bluetooth()),
        ("android-call-headset", t::call_sound_headset()),
        ("android-call-earpiece", t::call_sound_earpiece()),
        ("android-notify-someone", t::android_notify_someone()),
        ("android-notify-me", t::android_notify_me()),
        ("android-notify-reply", t::android_notify_reply()),
        ("android-notify-mark-read", t::android_notify_mark_read()),
        ("android-service-listening", t::android_service_listening()),
        ("android-service-tagline-watch", t::android_service_tagline_watch()),
        ("android-service-tagline-miss", t::android_service_tagline_miss()),
        ("android-service-tagline-standby", t::android_service_tagline_standby()),
        ("android-channel-ring", t::android_channel_ring()),
        ("android-channel-ring-about", t::android_channel_ring_about()),
        ("android-channel-missed", t::android_channel_missed()),
        ("android-channel-missed-about", t::android_channel_missed_about()),
        ("android-channel-calls", t::android_channel_calls()),
        ("android-channel-calls-about", t::android_channel_calls_about()),
        ("android-channel-messages", t::android_channel_messages()),
        ("android-channel-messages-about", t::android_channel_messages_about()),
        ("android-channel-service", t::android_channel_service()),
        ("android-channel-service-about", t::android_channel_service_about()),
        ("android-open-with", t::android_open_with()),
        ("android-share", t::android_share()),
        ("android-biometric-use", t::android_biometric_use()),
        ("android-biometric-screen-lock", t::android_biometric_screen_lock()),
        ("android-biometric-enable", t::android_biometric_enable()),
        ("android-biometric-unlock", t::android_biometric_unlock()),
        ("android-miniapp-overlay", t::android_miniapp_overlay()),
        ("android-miniapp-crashed", t::android_miniapp_crashed()),
        ("android-player-crashed", t::android_player_crashed()),
        ("android-work-channel", t::android_work_channel()),
        ("android-work-channel-about", t::android_work_channel_about()),
        ("android-work-urgent-channel", t::android_work_urgent_channel()),
        ("android-work-urgent-channel-about", t::android_work_urgent_channel_about()),
        ("android-work-moving", t::android_work_moving()),
        ("android-work-keep", t::android_work_keep()),
        ("android-work-urgent", t::android_work_urgent()),
        ("android-work-urgent-text", t::android_work_urgent_text()),
    ];
    let json = serde_json::Value::Object(table.into_iter().map(|(k, v)| (k.to_string(), serde_json::Value::from(v.as_ref()))).collect()).to_string();
    let sent = utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
        let name = env.new_string("io.vectorapp.Strings").map_err(err)?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
            .and_then(|v| v.l())
            .map_err(err)?;
        let json = env.new_string(&json).map_err(err)?;
        let out = env.call_static_method(&JClass::from(class), "set", "(Landroid/content/Context;Ljava/lang/String;)V", &[JValue::Object(ctx), JValue::Object(&json)]);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(drop).map_err(err)
    });
    if let Err(e) = sent {
        log::warn!("android strings: {e}");
    }
}

/// Starts or stops `io.vectorapp.WorkService`, which keeps the process alive while something
/// that shouldn't be cut short runs.
pub fn work_service(on: bool) {
    use jni::objects::{JClass, JValue};
    static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if RUNNING.swap(on, std::sync::atomic::Ordering::SeqCst) == on {
        return;
    }
    let done = utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
        let name = env.new_string("io.vectorapp.WorkService").map_err(err)?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
            .and_then(|v| v.l())
            .map_err(err)?;
        let out = env.call_static_method(&JClass::from(class), if on { "start" } else { "stop" }, "(Landroid/content/Context;)V", &[JValue::Object(ctx)]);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(drop).map_err(err)
    });
    if let Err(e) = done {
        log::warn!("work service: {e}");
    }
}

/// Calls a static `VectorBatteryHelper` method taking the context and maybe a flag; a void one
/// reads as false.
/// A system property (`ro.product.model`), empty when unset.
pub fn prop(name: &std::ffi::CStr) -> String {
    use std::ffi::{CStr, c_char, c_int};
    unsafe extern "C" {
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    }
    let mut value = [0 as c_char; 92];
    // SAFETY: PROP_VALUE_MAX (92) bytes is the most the call writes, NUL included.
    unsafe {
        __system_property_get(name.as_ptr(), value.as_mut_ptr());
        CStr::from_ptr(value.as_ptr())
    }
    .to_string_lossy()
    .into_owned()
}

/// Text through the share sheet (ACTION_SEND, EXTRA_TEXT): no file is written.
pub fn share_text(text: &str) -> bool {
    use jni::objects::{JClass, JValue};
    utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
        let name = env.new_string("io.vectorapp.VectorFiles").map_err(err)?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
            .and_then(|v| v.l())
            .map_err(err)?;
        let text = env.new_string(text).map_err(err)?;
        let out = env.call_static_method(
            &JClass::from(class),
            "shareText",
            "(Landroid/content/Context;Ljava/lang/String;)Z",
            &[JValue::Object(ctx), JValue::Object(&text)],
        );
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(|v| v.z().unwrap_or(false)).map_err(err)
    })
    .unwrap_or(false)
}

/// Whether the clipboard holds files (content URIs), without reading them.
pub fn clipboard_has_files() -> bool {
    use jni::objects::{JClass, JValue};
    utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
        let name = env.new_string("io.vectorapp.VectorFiles").map_err(err)?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
            .and_then(|v| v.l())
            .map_err(err)?;
        let out = env.call_static_method(&JClass::from(class), "clipboardHasFiles", "(Landroid/content/Context;)Z", &[JValue::Object(ctx)]);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(|v| v.z().unwrap_or(false)).map_err(err)
    })
    .unwrap_or(false)
}

fn battery_helper(method: &str, sig: &str, flag: Option<bool>) -> bool {
    use jni::objects::{JClass, JValue};
    utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
        let name = env.new_string("io.vectorapp.VectorBatteryHelper").map_err(err)?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
            .and_then(|v| v.l())
            .map_err(err)?;
        let mut args = vec![JValue::Object(ctx)];
        args.extend(flag.map(|f| JValue::Bool(f.into())));
        let out = env.call_static_method(&JClass::from(class), method, sig, &args);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map(|v| v.z().unwrap_or(false)).map_err(err)
    })
    .unwrap_or(false)
}

/// The system back gesture gives way on the screen's left edge across `span` (top, bottom),
/// else where a thumb swipes.
pub fn claim_left_edge(span: Option<(f32, f32)>) {
    use jni::objects::JValue;
    // i18n-exempt: log label and JNI signatures
    bridge("edge claim", |env, class| match span {
        // i18n-exempt: JNI signature
        Some((top, bottom)) => env.call_static_method(class, "claimLeft", "(FF)V", &[JValue::Float(top), JValue::Float(bottom)]).map(drop),
        None => env.call_static_method(class, "releaseLeft", "()V", &[]).map(drop),
    });
}

/// Hides the status and navigation bars while something fills the screen; a swipe peeks at them.
pub fn immersive(on: bool) {
    static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ON.swap(on, std::sync::atomic::Ordering::Relaxed) != on {
        // i18n-exempt: log label and JNI signatures
        bridge("immersive", |env, class| env.call_static_method(class, "immersive", "(Z)V", &[jni::objects::JValue::Bool(on.into())]).map(drop));
    }
}

/// Draws the status and navigation bar icons for a light or a dark app.
pub fn paper(light: bool) {
    static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ON.swap(light, std::sync::atomic::Ordering::Relaxed) != light {
        // i18n-exempt: log label and JNI signatures
        bridge("paper", |env, class| env.call_static_method(class, "paper", "(Z)V", &[jni::objects::JValue::Bool(light.into())]).map(drop));
    }
}

/// Calls into the Kotlin bridge from outside GPUI's JNI edge.
fn bridge(what: &str, call: impl FnOnce(&mut jni::JNIEnv, &jni::objects::JClass) -> jni::errors::Result<()>) {
    use jni::objects::{JClass, JValue};
    let done = utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
        let name = env.new_string("io.vectorapp.ui.Bridge").map_err(err)?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
            .and_then(|v| v.l())
            .map_err(err)?;
        let out = call(env, &JClass::from(class));
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.map_err(err)
    });
    if let Err(e) = done {
        log::warn!("android {what}: {e}");
    }
}

fn battery_flag(method: &str) -> bool {
    battery_helper(method, "(Landroid/content/Context;)Z", None)
}

/// Settings' Run in Background: whether the service keeps the client connected while away.
pub fn background_enabled() -> bool {
    battery_flag("getBackgroundServiceEnabled")
}

/// Android may stop a service it is allowed to optimise for battery.
pub fn battery_exempt() -> bool {
    battery_flag("isIgnoringBatteryOptimizations")
}

/// The system's dialog asking to let Vector run unoptimised; the answer shows on return.
pub fn request_battery_exemption() {
    battery_helper("requestBatteryOptimization", "(Landroid/content/Context;)V", None);
}

/// Remembered, and the service started or stopped to match.
pub fn set_background(on: bool) {
    battery_helper("setBackgroundServiceEnabled", "(Landroid/content/Context;Z)V", Some(on));
    let method = if on { "startBackgroundService" } else { "stopBackgroundService" };
    battery_helper(method, "(Landroid/content/Context;)V", None);
}

/// Once per install, after sign-in: whether to offer Run in Background, which notifications need
/// while the app is away.
fn offer_background() -> bool {
    if battery_flag("getBackgroundServicePrompted") {
        return false;
    }
    battery_helper("setBackgroundServicePrompted", "(Landroid/content/Context;)V", None);
    true
}

pub enum Offer {
    Push,
    Background,
}

/// Once per account after sign-in: Notify When Closed, else, for a phone push can't reach, Run
/// in Background.
pub fn offer_notifications() -> Option<Offer> {
    use crate::backend::push::{self, Push};
    static ASKED: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
    let npub = vector_core::db::get_current_account().ok()?;
    {
        let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        if asked.as_deref() == Some(npub.as_str()) {
            return None;
        }
        *asked = Some(npub);
    }
    match push::status() {
        Some(Push::Off) => {
            const PROMPTED: &str = "push_prompted";
            let prompted = vector_core::db::get_sql_setting(PROMPTED.into()).ok().flatten().is_some();
            // Running in the background already brings their notifications.
            if prompted || background_enabled() {
                return None;
            }
            let _ = vector_core::db::set_sql_setting(PROMPTED.into(), "true".into());
            Some(Offer::Push)
        }
        None => offer_background().then_some(Offer::Background),
        Some(_) => None,
    }
}

/// Test builds: `adb shell setprop debug.vector.fixtures 1` starts on the desktop's fixtures
/// (no account, no relays), as an app can't be handed `--fixtures`. Their media isn't shipped;
/// `keep` starts on a `fixtures.json` (and its media) already pushed into the cache directory.
#[cfg(feature = "test-build")]
pub fn fixtures() -> Option<PathBuf> {
    use std::ffi::{CStr, c_char, c_int};
    unsafe extern "C" {
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    }
    let mut value = [0 as c_char; 92];
    // SAFETY: PROP_VALUE_MAX (92) bytes is the most the call writes, NUL included.
    let on = unsafe {
        __system_property_get(c"debug.vector.fixtures".as_ptr(), value.as_mut_ptr());
        CStr::from_ptr(value.as_ptr())
    }
    .to_bytes()
    .to_vec();
    let path = cache_dir()?.join("fixtures.json");
    if on == b"1" || on == b"keep" {
        // SAFETY: at launch, before the client starts the threads that read the environment.
        unsafe { std::env::set_var("VECTOR_PLAYERS", "1") };
    }
    if on == b"keep" && path.exists() {
        log::info!("debug.vector.fixtures: starting on the fixtures pushed");
        return Some(path);
    }
    if on != b"1" {
        return None;
    }
    std::fs::write(&path, include_bytes!("../reference/fixtures.json")).ok()?;
    log::info!("debug.vector.fixtures: starting on fixtures");
    Some(path)
}

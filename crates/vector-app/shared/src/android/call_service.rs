//! The call's foreground service (`CallService.kt`): it keeps a backgrounded call's
//! microphone and playback live, and puts Leave in the notification shade.

use std::sync::Mutex;

use jni::objects::{JClass, JObject, JString, JValue};
use jni::JNIEnv;

fn class<'a>(env: &mut JNIEnv<'a>, ctx: &JObject<'a>) -> Result<JClass<'a>, String> {
    let loader = env
        .call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])
        .and_then(|v| v.l())
        .map_err(|e| format!("{e:?}"))?;
    let name = env.new_string("io.vectorapp.CallService").map_err(|e| format!("{e:?}"))?;
    let class = env
        .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
        .and_then(|v| v.l())
        .map_err(|e| format!("{e:?}"))?;
    Ok(JClass::from(class))
}

fn call(method: &str) {
    let out = super::utils::with_android_context(|env, ctx| {
        let class = class(env, ctx)?;
        env.call_static_method(&class, method, "(Landroid/content/Context;)V", &[JValue::Object(ctx)])
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    });
    if let Err(e) = out {
        vector_core::log_warn!("[calls] CallService.{method}: {e}");
    }
}

pub fn start() {
    call("start");
}

pub fn stop() {
    call("stop");
}

pub fn keep_screen_on(on: bool) {
    let _ = super::utils::with_android_activity(|env, activity| {
        let class = class(env, activity)?;
        env.call_static_method(&class, "keepScreenOn", "(Landroid/app/Activity;Z)V", &[JValue::Object(activity), JValue::Bool(on as u8)])
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    });
}

/// A 1:1 call under way, as the notification shows it.
#[derive(Clone, PartialEq)]
struct Dm {
    name: String,
    avatar: Option<String>,
    muted: bool,
    video: bool,
    since_ms: u64,
}

/// A voice Channel's call, or a game's party.
#[derive(Clone, PartialEq)]
struct Voice {
    channel: String,
    community: String,
    muted: bool,
    since_ms: u64,
}

#[derive(Clone, PartialEq)]
enum Shown {
    Dm(Dm),
    Voice(Voice),
    None,
}

/// There is one notification and there can be two calls: a 1:1 call takes it, and gives it
/// back to whatever else is still running.
static CALLS: Mutex<(Option<Dm>, Option<Voice>)> = Mutex::new((None, None));

fn text<'a>(env: &mut JNIEnv<'a>, s: &str) -> Result<JString<'a>, String> {
    env.new_string(s).map_err(|e| format!("{e:?}"))
}

/// Post what should show now, only when that changed.
fn post() {
    static POSTED: Mutex<Shown> = Mutex::new(Shown::None);
    // Held across the post, so two changes never land out of order.
    let mut posted = POSTED.lock().unwrap_or_else(|e| e.into_inner());
    let shown = match &*CALLS.lock().unwrap_or_else(|e| e.into_inner()) {
        (Some(dm), _) => Shown::Dm(dm.clone()),
        (None, Some(voice)) => Shown::Voice(voice.clone()),
        (None, None) => Shown::None,
    };
    if *posted == shown {
        return;
    }
    *posted = shown.clone();
    let avatar = match &shown {
        Shown::Dm(dm) => super::background_sync::notification_image(dm.avatar.clone()).unwrap_or_default(),
        _ => String::new(),
    };
    let out = super::utils::with_android_context(|env, ctx| {
        let class = class(env, ctx)?;
        match &shown {
            Shown::Dm(dm) => {
                let name = text(env, &dm.name)?;
                let avatar = text(env, &avatar)?;
                env.call_static_method(
                    &class,
                    "show",
                    "(Ljava/lang/String;Ljava/lang/String;ZZJ)V",
                    &[JValue::Object(&name), JValue::Object(&avatar), JValue::Bool(dm.muted as u8), JValue::Bool(dm.video as u8), JValue::Long(dm.since_ms as i64)],
                )
            }
            Shown::Voice(v) => {
                let channel = text(env, &v.channel)?;
                let community = text(env, &v.community)?;
                env.call_static_method(
                    &class,
                    "showVoice",
                    "(Ljava/lang/String;Ljava/lang/String;ZJ)V",
                    &[JValue::Object(&channel), JValue::Object(&community), JValue::Bool(v.muted as u8), JValue::Long(v.since_ms as i64)],
                )
            }
            Shown::None => env.call_static_method(&class, "clear", "()V", &[]),
        }
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
    });
    if let Err(e) = out {
        vector_core::log_warn!("[calls] CallService: {e}");
    }
}

/// The 1:1 call for the notification: shown once it is under way, cleared as it ends.
pub fn ongoing(state: &vector_core::calls::session::CallState) {
    use vector_core::calls::session::Phase;
    let dm = (state.phase == Phase::Active).then(|| Dm {
        name: state.name.clone(),
        avatar: state.avatar.clone(),
        muted: state.muted,
        video: state.video_offered || state.video_mine.any() || state.video_peer.any(),
        since_ms: state.active_ms,
    });
    CALLS.lock().unwrap_or_else(|e| e.into_inner()).0 = dm;
    post();
}

/// The voice Channel's call or the game's party for the notification.
pub fn voice(call: Option<&vector_core::calls::session::VoiceShown>) {
    let voice = call.map(|c| Voice { channel: c.channel.to_string(), community: c.community.to_string(), muted: c.muted, since_ms: c.since_ms });
    CALLS.lock().unwrap_or_else(|e| e.into_inner()).1 = voice;
    post();
}

/// Whether the notification is showing a 1:1 call, whose buttons then act on it alone.
fn on_dm() -> bool {
    CALLS.lock().unwrap_or_else(|e| e.into_inner()).0.is_some()
}

/// Mute from the notification, in the call it shows.
#[no_mangle]
pub extern "C" fn Java_io_vectorapp_CallService_nativeSetMuted(_env: JNIEnv, _class: JClass, on: jni::sys::jboolean) {
    super::utils::jni_fence("Java_io_vectorapp_CallService_nativeSetMuted", || (), move || {
        // spawn-detached: one toggle on whichever call runs; it resolves its own session.
        tauri::async_runtime::spawn(vector_core::db::scoped(async move {
            if !on_dm() && vector_core::calls::voice::snapshot().is_some() {
                let _ = vector_core::calls::voice::set_muted(on != 0);
            } else {
                let _ = vector_core::calls::session::set_muted(on != 0).await;
            }
        }));
    })
}

/// Leave from the notification ends the call it shows; with the app swiped away, `all` end.
#[no_mangle]
pub extern "C" fn Java_io_vectorapp_CallService_nativeLeaveCall(_env: JNIEnv, _class: JClass, all: jni::sys::jboolean) {
    super::utils::jni_fence("Java_io_vectorapp_CallService_nativeLeaveCall", || (), move || {
        // spawn-detached: one hang-up on whichever call runs; it resolves its own session.
        tauri::async_runtime::spawn(vector_core::db::scoped(async move {
            use vector_core::calls::{party, session, voice};
            if all != 0 {
                voice::leave().await;
                if session::snapshot().is_some() {
                    let _ = session::hangup().await;
                }
            } else if on_dm() || (voice::snapshot().is_none() && session::snapshot().is_some()) {
                let _ = session::hangup().await;
            } else if voice::channel_snapshot().is_some() {
                voice::leave_channels().await;
            } else {
                party::leave().await;
            }
        }));
    })
}

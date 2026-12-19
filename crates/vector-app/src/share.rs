//! What another app shares into Vector (Android's share sheet): held until the user picks a
//! chat, which then previews the file or takes the text into its composer.

use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shared {
    /// Readable by path: held in memory where the system allows, else copies in the cache.
    pub files: Vec<PathBuf>,
    pub text: String,
}

static PENDING: Mutex<Option<Shared>> = Mutex::new(None);

/// Keeps `shared` for the window, and tells it when it is up.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn arrived(shared: Shared) {
    if shared.files.is_empty() && shared.text.is_empty() {
        return;
    }
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(shared);
    crate::backend::emit("share_received", serde_json::Value::Null);
}

pub fn take() -> Option<Shared> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).take()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_io_vectorapp_MainActivity_nativeOnShare(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    files: jni::objects::JObjectArray,
    text: jni::objects::JString,
) {
    crate::android::utils::jni_fence("Java_io_vectorapp_MainActivity_nativeOnShare", || (), move || {
        let n = env.get_array_length(&files).unwrap_or(0);
        let mut paths = Vec::new();
        for i in 0..n {
            let Ok(o) = env.get_object_array_element(&files, i) else { continue };
            if let Ok(s) = env.get_string(&jni::objects::JString::from(o)) {
                paths.push(PathBuf::from(String::from(s)));
            }
        }
        let text = env.get_string(&text).map(String::from).unwrap_or_default();
        arrived(Shared { files: paths, text });
    })
}

/// Test builds: the launch asked for Settings' performance benchmark, which the window starts
/// once it is up (`ui_perf.rs`).
pub static BENCH_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_io_vectorapp_MainActivity_nativeOnBench(_env: jni::JNIEnv, _class: jni::objects::JClass) {
    if cfg!(feature = "test-build") {
        BENCH_ASKED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Test builds: the launch named a Mini App file to open alone (`--es io.vectorapp.XDC <path>`).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_io_vectorapp_MainActivity_nativeOnXdc(mut env: jni::JNIEnv, _class: jni::objects::JClass, path: jni::objects::JString) {
    if !cfg!(feature = "test-build") {
        return;
    }
    let path: String = env.get_string(&path).map(Into::into).unwrap_or_default();
    crate::android::utils::jni_fence("Java_io_vectorapp_MainActivity_nativeOnXdc", || (), move || {
        // spawn-detached: a test launch's Mini App, opened as a command is, unbound.
        tauri::async_runtime::spawn(async move {
            let opened = crate::miniapp::open(path, "solo".into(), String::new(), None, None).await;
            log::warn!("xdc launch: {opened:?}"); // i18n-exempt: test build log
        });
    })
}

/// Test builds: steps a launch asked the window to take (`--es io.vectorapp.DEV "a;b"`), run in
/// order once the main screen is up: `chat:<id>`, `play:<msg>`, `scroll:<dy>`, `wait:<ms>`.
pub static DEV_ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Test builds: the player news fixtures have no backend to carry, for the window to take.
pub static DEV_EVENTS: Mutex<Vec<(String, serde_json::Value)>> = Mutex::new(Vec::new());

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_io_vectorapp_MainActivity_nativeOnDev(mut env: jni::JNIEnv, _class: jni::objects::JClass, steps: jni::objects::JString) {
    if !cfg!(feature = "test-build") {
        return;
    }
    let steps: String = env.get_string(&steps).map(Into::into).unwrap_or_default();
    let mut q = DEV_ASKED.lock().unwrap_or_else(|e| e.into_inner());
    q.extend(steps.split(';').filter(|s| !s.is_empty()).map(str::to_string));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_waits_once_and_an_empty_one_is_dropped() {
        arrived(Shared::default());
        assert_eq!(take(), None);
        arrived(Shared { files: vec![], text: "hi".into() });
        assert_eq!(take().map(|s| s.text), Some("hi".into()));
        assert_eq!(take(), None);
    }
}

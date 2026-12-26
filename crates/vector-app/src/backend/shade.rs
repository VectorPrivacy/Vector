//! The notification shade's Reply and Mark Read, in whatever process Android delivers them to:
//! the window's, the background service's, or one started for the tap alone.

use jni::objects::{GlobalRef, JClass, JObject, JString};
use jni::{JNIEnv, JavaVM};
use vector_core::{STATE, db};

use crate::android::background_sync::{hold_context, post_reply_jni};
use crate::android::utils::jni_fence;

/// Past this the broadcast is let go, and the shade told the send is still on its way.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(45);

/// The receiver's `goAsync` result: Android keeps the process until it is finished.
struct Pending(JavaVM, GlobalRef);

impl Drop for Pending {
    fn drop(&mut self) {
        if let Ok(mut env) = self.0.attach_current_thread()
            && env.call_method(&self.1, "finish", "()V", &[]).is_err()
        {
            let _ = env.exception_clear();
        }
    }
}

/// Keeps what outlives the call, and starts core if the tap started the process.
fn begin(env: &mut JNIEnv, context: &JObject, pending: &JObject) -> Option<(&'static tokio::runtime::Runtime, Pending)> {
    let pending = Pending(env.get_java_vm().ok()?, env.new_global_ref(pending).ok()?);
    hold_context(env, context);
    Some((super::core(crate::android::data_dir()?.clone()), pending))
}

fn string(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(String::from).unwrap_or_default()
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_io_vectorapp_NotificationActionReceiver_nativeMarkAsRead(
    mut env: JNIEnv,
    _class: JClass,
    context: JObject,
    chat_id: JString,
    pending: JObject,
) {
    jni_fence("Java_io_vectorapp_NotificationActionReceiver_nativeMarkAsRead", || (), move || {
        let Some((rt, pending)) = begin(&mut env, &context, &pending) else { return };
        let chat_id = string(&mut env, &chat_id);
        // spawn-detached: a read for whichever account is live, as the notification was.
        rt.spawn(async move {
            // The marker needs no key, so a locked account takes it too.
            if super::account::open_headless().await {
                db::scoped(super::notify::mark_read(chat_id)).await;
            }
            drop(pending);
        });
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_io_vectorapp_NotificationActionReceiver_nativeSendReply(
    mut env: JNIEnv,
    _class: JClass,
    context: JObject,
    chat_id: JString,
    content: JString,
    pending: JObject,
) {
    jni_fence("Java_io_vectorapp_NotificationActionReceiver_nativeSendReply", || (), move || {
        let Some((rt, pending)) = begin(&mut env, &context, &pending) else { return };
        let (chat_id, content) = (string(&mut env, &chat_id), string(&mut env, &content));
        // spawn-detached: signs in if nothing has; the send binds to that session.
        rt.spawn(answer(chat_id, content, pending));
    })
}

/// Sends the reply, then says under the conversation what became of it.
async fn answer(chat_id: String, content: String, pending: Pending) {
    let (chat, text) = (chat_id.clone(), content.clone());
    let send = async move {
        if !super::account::ready_to_send().await {
            return crate::t::notify_reply_locked(&text).to_string();
        }
        match db::scoped(super::notify::reply(chat, text.clone())).await {
            Ok(_) => text,
            Err(e) => {
                vector_core::log_warn!("notification reply: {e}");
                crate::t::notify_reply_failed(&text).to_string()
            }
        }
    };
    let mut send = std::pin::pin!(send);
    let line = match tokio::time::timeout(PATIENCE, &mut send).await {
        Ok(line) => line,
        Err(_) => {
            say(&chat_id, &crate::t::notify_reply_slow(&content)).await;
            drop(pending);
            let line = send.await;
            return say(&chat_id, &line).await;
        }
    };
    say(&chat_id, &line).await;
    drop(pending);
}

/// One line of ours under the chat's notification.
async fn say(chat_id: &str, body: &str) {
    let npub = vector_core::my_public_key().and_then(|pk| nostr_sdk::prelude::ToBech32::to_bech32(&pk).ok());
    let npub = npub.or_else(|| db::get_current_account().ok()).unwrap_or_default();
    let (me, avatar, group) = {
        let state = STATE.lock().await;
        let mine = state.get_profile(&npub);
        let name = mine.and_then(|p| [p.display_name(), p.name()].into_iter().find(|n| !n.is_empty()));
        let me = name.map_or_else(|| crate::t::android_notify_me().to_string(), |n| format!("{} ({n})", crate::t::android_notify_me()));
        let avatar = mine.filter(|p| p.has_avatar_cached()).map(|p| p.avatar_cached().into_owned());
        let group = state.get_chat(chat_id).filter(|_| !chat_id.starts_with("npub1")).and_then(|c| c.metadata.get_name().map(str::to_string));
        (me, avatar, group)
    };
    post_reply_jni(&me, body, avatar.as_deref(), chat_id, group.as_deref());
}

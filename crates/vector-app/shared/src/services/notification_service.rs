//! OS notification service for the Vector application.
//!
//! This module provides a unified notification system that handles:
//! - Direct message notifications
//! - Group message notifications
//! - Group invite notifications
//!
//! Notifications are shown only when the app is not focused, and include
//! platform-specific handling for Android vs desktop.

#[cfg(not(target_os = "android"))]
use tauri::Manager;
#[cfg(not(target_os = "android"))]
use tauri_plugin_notification::NotificationExt;

#[cfg(not(target_os = "android"))]
use crate::audio;
#[cfg(not(target_os = "android"))]
use crate::TAURI_APP;

#[path = "notification_data.rs"]
mod notification_data;
pub use notification_data::*;

/// Revoke the OS notification for a chat once it's been read (opened in-app) or answered on
/// another device. Android: cancels the per-chat notification via JNI (no-op if none is showing).
/// Desktop: retracts it through the native backend, where the platform has one.
pub fn cancel_chat_notification(chat_id: &str) {
    #[cfg(target_os = "android")]
    crate::android::background_sync::cancel_notification_jni(chat_id);

    #[cfg(not(target_os = "android"))]
    super::native_notify::remove_chat(chat_id);
}

/// [`cancel_chat_notification`] for a read the *user* performed, rather than one
/// inferred from activity elsewhere.
///
/// While soft-backgrounded the frontend still runs, so a message arriving in the
/// open chat fires its markAsRead and revokes the notification for that very
/// message microseconds before it is posted. Cancelling also drops the chat's
/// MessagingStyle history, so each notification shows a single message instead of
/// the conversation. The user hasn't seen anything yet, so there is nothing to
/// revoke: `nativeOnResume` clears the active chat's notification when they
/// actually return.
pub fn cancel_chat_notification_on_user_read(chat_id: &str) {
    #[cfg(target_os = "android")]
    if !crate::android::background_sync::is_activity_in_foreground() {
        return;
    }
    cancel_chat_notification(chat_id);
}

/// Show an OS notification with generic notification data
pub fn show_notification_generic(mut data: NotificationData) {
    // Apply the user's content-privacy preference up front so every platform
    // path inherits it. Android's background-sync service posts straight to
    // post_notification_jni, which re-applies it (the transform is idempotent).
    data.apply_content_privacy(vector_core::notify::ContentPrivacy::load());

    // On Android, always use our native JNI notification path.
    // Tauri's notification plugin is unreliable on Android (requires Activity).
    // post_notification_jni checks is_activity_in_foreground() to suppress
    // notifications when the user is actively using the app.
    #[cfg(target_os = "android")]
    {
        crate::android::background_sync::post_notification_jni(
            &data.title,
            &data.body,
            data.avatar_path.as_deref(),
            data.chat_id.as_deref(),
            data.sender_name.as_deref(),
            data.group_name.as_deref(),
            data.group_avatar_path.as_deref(),
        );
        return;
    }

    #[cfg(not(target_os = "android"))]
    {
        let handle = match TAURI_APP.get() {
            Some(h) => h,
            None => return,
        };

        // Check if the app is focused — skip notification if user is looking at it
        let is_focused = handle
            .get_webview_window("main")
            .and_then(|w| w.is_focused().ok())
            .unwrap_or(false);

        if is_focused {
            return;
        }

        // Play notification sound (non-blocking)
        #[cfg(desktop)]
        {
            let handle_clone = handle.clone();
            std::thread::spawn(move || {
                if let Err(e) = audio::play_notification_if_enabled(&handle_clone) {
                    eprintln!("Failed to play notification sound: {}", e);
                }
            });
        }

        if super::native_notify::show(&data).is_ok() {
            return;
        }

        handle
            .notification()
            .builder()
            .title(&data.title)
            .body(&data.body)
            .large_body(&data.body)
            .show()
            .unwrap_or_else(|e| eprintln!("Failed to send notification: {}", e));
    }
}


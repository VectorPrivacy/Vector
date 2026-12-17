//! Interface zoom and chat text size, in whole percent. Device settings, like motion.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use gpui::{App, Pixels, px};

use crate::backend::device;

pub const ZOOM_KEY: &str = "ui_zoom";
pub const CHAT_KEY: &str = "chat_text";

pub const ZOOMS: [u32; 8] = [80, 90, 100, 110, 125, 150, 175, 200];
pub const CHAT_SIZES: [u32; 10] = [75, 90, 100, 110, 125, 150, 175, 200, 250, 300];
const ZOOM_VALUES: [&str; 8] = ["80", "90", "100", "110", "125", "150", "175", "200"];
const CHAT_VALUES: [&str; 10] = ["75", "90", "100", "110", "125", "150", "175", "200", "250", "300"];

pub fn zoom_values() -> &'static [&'static str] {
    &ZOOM_VALUES
}

pub fn chat_values() -> &'static [&'static str] {
    &CHAT_VALUES
}

static CHAT: AtomicU32 = AtomicU32::new(100);

fn read(key: &str, env: &str, allowed: &[u32]) -> u32 {
    std::env::var(env)
        .ok()
        .or_else(|| device::get(key))
        .and_then(|v| v.parse().ok())
        .filter(|v| allowed.contains(v))
        .unwrap_or(100)
}

pub fn init(cx: &mut App) {
    CHAT.store(read(CHAT_KEY, "VECTOR_CHAT_TEXT", &CHAT_SIZES), Relaxed);
    cx.set_ui_zoom(zoom() as f32 / 100.);
}

pub fn zoom() -> u32 {
    read(ZOOM_KEY, "VECTOR_ZOOM", &ZOOMS)
}

pub fn chat() -> u32 {
    CHAT.load(Relaxed)
}

pub fn set_zoom(value: &str, cx: &mut App) {
    device::set(ZOOM_KEY, value);
    cx.set_ui_zoom(zoom() as f32 / 100.);
}

/// Whether the chat size changed.
pub fn set_chat(value: &str) -> bool {
    device::set(CHAT_KEY, value);
    let new = read(CHAT_KEY, "VECTOR_CHAT_TEXT", &CHAT_SIZES);
    CHAT.swap(new, Relaxed) != new
}

/// A size in the chat's text, which Chat Text Size scales and Zoom does not.
pub fn chat_px(size: f32) -> Pixels {
    px(size * chat() as f32 / 100.)
}

pub fn chat_f(size: f32) -> f32 {
    size * chat() as f32 / 100.
}

/// The message box's look: the default field's, at the chat's text size.
pub fn composer_look() -> crate::composer::Look {
    crate::composer::Look { size: chat_px(15.), line_height: chat_px(21.), ..Default::default() }
}

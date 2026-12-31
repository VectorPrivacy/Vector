//! What an element holds, for the browser's own context menu on Vector Web (Firefox's
//! Shift + right-click). Vector's own menus are untouched; elsewhere this does nothing.

use gpui::InteractiveElement;

#[cfg(target_family = "wasm")]
pub use gpui_web::native_menu::{PROBE, Under, offer};

/// A decoded picture drawn by `el`.
pub fn picture<E: InteractiveElement>(el: E, image: &std::sync::Arc<gpui::RenderImage>) -> E {
    #[cfg(target_family = "wasm")]
    {
        let image = image.clone();
        el.on_mouse_down(PROBE, move |_, _, _| offer(Under::Picture(image.clone())))
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = image;
        el
    }
}

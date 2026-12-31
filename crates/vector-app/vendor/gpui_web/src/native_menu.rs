//! What stands under the pointer for a context menu the page can't refuse (Firefox's
//! Shift + right-click): the browser builds that menu from the element there. The app is asked
//! what it draws at the point by a press no other handler listens for.

use std::cell::RefCell;
use std::sync::Arc;

use gpui::{MouseButton, NavigationDirection, RenderImage};
use wasm_bindgen::prelude::*;

/// The button an element listens on to say what it holds, with [`offer`].
pub const PROBE: MouseButton = MouseButton::Navigate(NavigationDirection::Forward);

pub enum Under {
    /// A text field: its Cut, Copy and Paste act on the app's own.
    Field,
    /// Selected text.
    Text(String),
    Link(String),
    /// A picture already decoded. It reaches the page only as pixels in a canvas.
    Picture(Arc<RenderImage>),
}

thread_local! {
    static ASKING: RefCell<Option<Option<Under>>> = const { RefCell::new(None) };
}

/// Answers a probe. The first answer stands: elements hear a press innermost first.
pub fn offer(under: Under) {
    ASKING.with(|asking| {
        if let Some(found @ None) = asking.borrow_mut().as_mut() {
            *found = Some(under);
        }
    });
}

pub(crate) fn probe(press: impl FnOnce()) -> Option<Under> {
    ASKING.with(|asking| *asking.borrow_mut() = Some(None));
    press();
    ASKING.with(|asking| asking.borrow_mut().take()).flatten()
}

#[wasm_bindgen(inline_js = r#"
let standing = null;

// Everything it held goes with it, a picture's pixels included.
export function stand_down() {
    if (!standing) return;
    const { element, field, away, inert } = standing;
    standing = null;
    removeEventListener('pointerdown', away, true);
    removeEventListener('keydown', away, true);
    removeEventListener('pointermove', inert, true);
    const selection = getSelection();
    if (selection.rangeCount && element.contains(selection.anchorNode)) selection.removeAllRanges();
    element.remove();
    if (element instanceof HTMLCanvasElement) element.width = 0;
    field.focus({ preventScroll: true });
}

function stand(element, field, x, y) {
    stand_down();
    element.style.cssText = 'position:fixed;width:16px;height:16px;overflow:hidden;opacity:0;margin:0;z-index:2147483647;'
        + `user-select:text;left:${x - 8}px;top:${y - 8}px`;
    document.body.append(element);
    const away = () => stand_down();
    // The menu has its element by the time the pointer moves: from then on the canvas takes it.
    const inert = () => { element.style.pointerEvents = 'none'; };
    standing = { element, field, away, inert };
    addEventListener('pointerdown', away, true);
    addEventListener('keydown', away, true);
    addEventListener('pointermove', inert, true);
}

export function stand_page(field, x, y) {
    stand(document.createElement('div'), field, x, y);
}

export function stand_text(field, text, x, y) {
    const element = document.createElement('div');
    element.textContent = text;
    element.style.whiteSpace = 'pre-wrap';
    stand(element, field, x, y);
    element.style.whiteSpace = 'pre-wrap';
    // The menu's Copy takes the focused selection, which must be this one and not the field's.
    element.tabIndex = -1;
    element.focus({ preventScroll: true });
    getSelection().selectAllChildren(element);
}

export function stand_link(field, url, x, y) {
    const element = document.createElement('a');
    element.href = url;
    element.rel = 'noreferrer';
    element.textContent = '\u00a0\u00a0\u00a0';
    stand(element, field, x, y);
}

export function stand_picture(field, bgra, width, height, x, y) {
    const pixels = new Uint8ClampedArray(bgra);
    for (let i = 0; i < pixels.length; i += 4) {
        const blue = pixels[i];
        pixels[i] = pixels[i + 2];
        pixels[i + 2] = blue;
    }
    const element = document.createElement('canvas');
    element.width = width;
    element.height = height;
    element.getContext('2d').putImageData(new ImageData(pixels, width, height), 0, 0);
    stand(element, field, x, y);
}
"#)]
extern "C" {
    pub(crate) fn stand_down();
    fn stand_page(field: &web_sys::EventTarget, x: f64, y: f64);
    fn stand_text(field: &web_sys::EventTarget, text: &str, x: f64, y: f64);
    fn stand_link(field: &web_sys::EventTarget, url: &str, x: f64, y: f64);
    fn stand_picture(field: &web_sys::EventTarget, bgra: &[u8], width: u32, height: u32, x: f64, y: f64);
}

/// A stranger chose the address: only kinds that are safe to open from the browser's menu.
fn openable(url: &str) -> bool {
    let scheme = url.split_once(':').map(|(scheme, _)| scheme.to_ascii_lowercase());
    matches!(scheme.as_deref(), Some("http" | "https" | "mailto" | "nostr"))
}

/// Stands the element for `under` at the point. `field` takes the focus back afterwards.
/// A [`Under::Field`] is the hidden field itself, which the caller offers.
pub(crate) fn stand(field: &web_sys::EventTarget, under: Option<Under>, x: f64, y: f64) {
    match under {
        Some(Under::Text(text)) => stand_text(field, &text, x, y),
        Some(Under::Link(url)) if openable(&url) => stand_link(field, &url, x, y),
        Some(Under::Picture(image)) => {
            let size = image.size(0);
            match image.as_bytes(0) {
                Some(bgra) => stand_picture(field, &bgra, size.width.0 as u32, size.height.0 as u32, x, y),
                None => stand_page(field, x, y),
            }
        }
        _ => stand_page(field, x, y),
    }
}

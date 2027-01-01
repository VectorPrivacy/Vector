//! What stands under the pointer for a context menu the page can't refuse (Firefox's
//! Shift + right-click): the browser builds that menu from the element there. The app is asked
//! what it draws at the point by a press no other handler listens for.

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use gpui::{Bounds, MouseButton, NavigationDirection, Pixels, RenderImage};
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
    Video(Box<Video>),
}

pub struct Video {
    pub src: VideoSource,
    /// Where the app draws it, in the window.
    pub bounds: Bounds<Pixels>,
    /// Milliseconds in.
    pub at: u64,
}

pub enum VideoSource {
    /// The file and its type, held by the page only while the element stands.
    Bytes(Vec<u8>, String),
    Url(String),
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

thread_local!(static ELSEWHERE: Cell<Option<fn() -> Option<Under>>> = const { Cell::new(None) });

/// What a press nothing answered holds, such as the page's selection.
pub fn set_elsewhere(f: fn() -> Option<Under>) {
    ELSEWHERE.set(Some(f));
}

pub(crate) fn probe(press: impl FnOnce()) -> Option<Under> {
    ASKING.with(|asking| *asking.borrow_mut() = Some(None));
    press();
    let found = ASKING.with(|asking| asking.borrow_mut().take()).flatten();
    found.or_else(|| ELSEWHERE.get().and_then(|f| f()))
}

#[wasm_bindgen(inline_js = r#"
let standing = null;

// Everything it held goes with it, a picture's pixels included.
export function stand_down() {
    if (!standing) return;
    const { element, field, away, inert, url } = standing;
    standing = null;
    removeEventListener('pointerdown', away, true);
    removeEventListener('keydown', away, true);
    removeEventListener('pointermove', inert, true);
    const selection = getSelection();
    if (selection.rangeCount && element.contains(selection.anchorNode)) selection.removeAllRanges();
    element.remove();
    if (element instanceof HTMLCanvasElement) element.width = 0;
    if (element instanceof HTMLVideoElement) {
        element.pause();
        element.removeAttribute('src');
        element.load();
        if (url) URL.revokeObjectURL(url);
    }
    field.focus({ preventScroll: true });
}

function stand(element, field, x, y) {
    stand_down();
    element.style.cssText = 'position:fixed;width:16px;height:16px;overflow:hidden;opacity:0;margin:0;z-index:2147483647;'
        + `user-select:text;left:${x - 8}px;top:${y - 8}px`;
    document.body.append(element);
    // A video in use stays for clicks and keys of its own.
    const away = (e) => { if (!(standing.shown && e.target === element && e.key !== 'Escape')) stand_down(); };
    // The menu has its element by the time the pointer moves: from then on the canvas takes it.
    const inert = () => { if (!standing.shown) element.style.pointerEvents = 'none'; };
    standing = { element, field, away, inert };
    addEventListener('pointerdown', away, true);
    addEventListener('keydown', away, true);
    addEventListener('pointermove', inert, true);
}

// Unseen until the menu plays it or fills the screen with it; then it lies over the app's player.
export function stand_video(field, bytes, mime, address, left, top, width, height, at, x, y) {
    const element = document.createElement('video');
    const url = address ? null : URL.createObjectURL(new Blob([bytes.slice()], { type: mime }));
    element.playsInline = true;
    // A remote clip is fetched only once the menu asks for it.
    element.preload = address ? 'none' : 'auto';
    element.src = address || url;
    if (at) element.addEventListener('loadedmetadata', () => { element.currentTime = at / 1000; }, { once: true });
    stand(element, field, x, y);
    standing.url = url;
    const show = () => {
        if (!standing || standing.element !== element || standing.shown) return;
        standing.shown = true;
        element.controls = true;
        element.style.cssText = `position:fixed;left:${left}px;top:${top}px;width:${width}px;height:${height}px;`
            + 'margin:0;background:#000;z-index:2147483647';
    };
    element.addEventListener('play', show);
    element.addEventListener('fullscreenchange', show);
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
    #[allow(clippy::too_many_arguments)]
    fn stand_video(
        field: &web_sys::EventTarget,
        bytes: &[u8],
        mime: &str,
        address: &str,
        left: f64,
        top: f64,
        width: f64,
        height: f64,
        at: f64,
        x: f64,
        y: f64,
    );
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
/// `origin` is the window's corner on the page.
pub(crate) fn stand(field: &web_sys::EventTarget, under: Option<Under>, x: f64, y: f64, origin: (f64, f64)) {
    match under {
        Some(Under::Video(video)) => {
            let b = video.bounds;
            let (left, top) = (origin.0 + f64::from(f32::from(b.origin.x)), origin.1 + f64::from(f32::from(b.origin.y)));
            let (w, h) = (f64::from(f32::from(b.size.width)), f64::from(f32::from(b.size.height)));
            let (bytes, mime, address) = match &video.src {
                VideoSource::Bytes(bytes, mime) => (&bytes[..], mime.as_str(), ""),
                VideoSource::Url(url) => (&[][..], "", url.as_str()),
            };
            stand_video(field, bytes, mime, address, left, top, w, h, video.at as f64, x, y);
        }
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

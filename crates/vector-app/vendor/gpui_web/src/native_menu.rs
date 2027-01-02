//! What stands under the pointer for a context menu the page can't refuse (Firefox's
//! Shift + right-click): the browser builds that menu from the element there. The app is asked
//! what it draws at the point by a press no other handler listens for.

use std::cell::{Cell, RefCell};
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
    Video(Box<Video>),
}

pub struct Video {
    pub src: VideoSource,
    /// Milliseconds in.
    pub at: u64,
    pub playing: bool,
    pub muted: bool,
    pub rate: f32,
    pub looped: bool,
    /// Told what the menu asked of the clip; the app's own player does it.
    pub on: Box<dyn Fn(Said)>,
}

/// An item chosen from the browser's video menu.
#[derive(Clone, Copy, Debug)]
pub enum Said {
    Play(bool),
    Muted(bool),
    Rate(f32),
    Loop(bool),
    Controls,
    /// Taken full screen by the element itself, which plays on there.
    Full,
    /// Back from full screen, this many milliseconds in.
    Left(u64, bool),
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
    const { element, field, away, inert, url, watch } = standing;
    if (watch) watch.disconnect();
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
    // A video filling the screen keeps its clicks and keys.
    const away = () => { if (!standing.full) stand_down(); };
    // The menu has its element by the time the pointer moves: from then on the canvas takes it.
    const inert = () => { if (!standing.full) element.style.pointerEvents = 'none'; };
    standing = { element, field, away, inert };
    addEventListener('pointerdown', away, true);
    addEventListener('keydown', away, true);
    addEventListener('pointermove', inert, true);
}

// Never seen over the app: it only shows the menu the clip's state and hands back what was chosen.
export function stand_video(field, bytes, mime, address, at, playing, muted, rate, loop, x, y, on) {
    const element = document.createElement('video');
    const url = address ? null : URL.createObjectURL(new Blob([bytes.slice()], { type: mime }));
    element.playsInline = true;
    // A remote clip is fetched only once the menu asks for it.
    element.preload = address ? 'none' : 'auto';
    element.src = address || url;
    element.loop = loop;
    element.muted = muted;
    element.volume = 0;
    element.defaultPlaybackRate = rate;
    element.playbackRate = rate;
    const asked = performance.now();
    // A remote one stands paused: playing it would fetch it a second time.
    const was = { paused: !(playing && !address), muted, loop, rate: element.playbackRate };
    element.addEventListener('loadedmetadata', () => {
        const since = was.paused ? 0 : ((performance.now() - asked) / 1000) * rate;
        element.currentTime = at / 1000 + since;
    }, { once: true });
    stand(element, field, x, y);
    const mine = standing;
    mine.url = url;
    const live = () => standing === mine && !mine.full;
    const chose = (kind, value) => {
        if (!live()) return;
        on(kind, value);
        stand_down();
    };
    if (!was.paused) element.play().catch(() => { was.paused = true; });
    element.addEventListener('play', () => { if (was.paused) chose('play', 1); });
    element.addEventListener('pause', () => { if (!was.paused && !element.ended) chose('play', 0); });
    element.addEventListener('volumechange', () => { if (element.muted !== was.muted) chose('muted', element.muted ? 1 : 0); });
    element.addEventListener('ratechange', () => { if (element.playbackRate !== was.rate) chose('rate', element.playbackRate); });
    mine.watch = new MutationObserver(() => {
        if (element.loop !== was.loop) chose('loop', element.loop ? 1 : 0);
        else if (element.controls) chose('controls', 0);
    });
    mine.watch.observe(element, { attributes: true, attributeFilter: ['loop', 'controls'] });
    element.addEventListener('fullscreenchange', () => {
        if (standing !== mine) return;
        if (document.fullscreenElement === element) {
            mine.full = true;
            element.controls = true;
            element.volume = 1;
            element.style.opacity = '1';
            element.style.pointerEvents = 'auto';
            on('full', 0);
        } else if (mine.full) {
            on(element.paused ? 'left-paused' : 'left-playing', element.currentTime * 1000);
            stand_down();
        }
    });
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
        at: f64,
        playing: bool,
        muted: bool,
        rate: f32,
        looped: bool,
        x: f64,
        y: f64,
        on: &js_sys::Function,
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

#[cfg(target_family = "wasm")]
thread_local!(static TOLD: Cell<Option<Closure<dyn Fn(String, f64)>>> = const { Cell::new(None) });

/// Stands the element for `under` at the point. `field` takes the focus back afterwards.
/// A [`Under::Field`] is the hidden field itself, which the caller offers.
#[cfg(target_family = "wasm")]
pub(crate) fn stand(field: &web_sys::EventTarget, under: Option<Under>, x: f64, y: f64) {
    match under {
        Some(Under::Video(video)) => {
            let (bytes, mime, address) = match &video.src {
                VideoSource::Bytes(bytes, mime) => (&bytes[..], mime.as_str(), ""),
                VideoSource::Url(url) => (&[][..], "", url.as_str()),
            };
            let Video { at, playing, muted, rate, looped, .. } = *video;
            let on = video.on;
            let told = Closure::<dyn Fn(String, f64)>::new(move |kind: String, value: f64| {
                on(match kind.as_str() {
                    "play" => Said::Play(value != 0.),
                    "muted" => Said::Muted(value != 0.),
                    "rate" => Said::Rate(value as f32),
                    "loop" => Said::Loop(value != 0.),
                    "controls" => Said::Controls,
                    "full" => Said::Full,
                    "left-playing" => Said::Left(value as u64, true),
                    _ => Said::Left(value as u64, false),
                })
            });
            stand_video(field, bytes, mime, address, at as f64, playing, muted, rate, looped, x, y, told.as_ref().unchecked_ref());
            // Held until the next one stands: the element is dropped before it is.
            TOLD.set(Some(told));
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

//! Video on Vector Web: the browser decodes. A muted `<video>` over the file's bytes plays
//! ahead of the clock and each new frame is drawn into a canvas at the size the clip shows,
//! handed on as the BGRA the native decoders give. Its sound plays through the audio engine.

use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::Arc;
use std::time::Duration;

use gpui::RenderImage;
use vector_media::audio_engine::AudioInput;
use wasm_bindgen::prelude::*;

use super::{Cmd, Frame, Info, Out, Target};

#[wasm_bindgen(inline_js = r#"
function ready(el, event) {
    return new Promise((resolve, reject) => {
        const done = () => { el.removeEventListener(event, done); el.removeEventListener('error', fail); resolve(); };
        const fail = () => { el.removeEventListener(event, done); el.removeEventListener('error', fail); reject('Failed to load video'); };
        el.addEventListener(event, done);
        el.addEventListener('error', fail);
    });
}
// Copied out of the module's memory: a Blob refuses a view of shared memory.
export async function open(view, mime) {
    const url = URL.createObjectURL(new Blob([view.slice()], { type: mime }));
    const el = document.createElement('video');
    el.muted = true;
    el.playsInline = true;
    el.preload = 'auto';
    const loaded = ready(el, 'loadeddata');
    el.src = url;
    try { await loaded; } catch (e) { URL.revokeObjectURL(url); throw e; }
    return { el, url, canvas: null, ctx: null, ended: false };
}
// Width, height, milliseconds, and whether it carries sound where the browser says.
export function info(h) {
    const el = h.el;
    let sound = true;
    if (typeof el.mozHasAudio === 'boolean') sound = el.mozHasAudio;
    else if (el.audioTracks) sound = el.audioTracks.length > 0;
    return [el.videoWidth, el.videoHeight, Number.isFinite(el.duration) ? Math.round(el.duration * 1000) : 0, sound];
}
export async function seek(h, ms) {
    h.ended = false;
    const at = ms / 1000;
    if (Math.abs(h.el.currentTime - at) < 0.001 && h.el.readyState >= 2) return;
    const done = ready(h.el, 'seeked');
    h.el.currentTime = at;
    await done.catch(() => {});
}
export function grab(h, w, hgt) {
    if (!h.canvas || h.canvas.width !== w || h.canvas.height !== hgt) {
        h.canvas = new OffscreenCanvas(w, hgt);
        h.ctx = h.canvas.getContext('2d', { willReadFrequently: true });
    }
    h.ctx.drawImage(h.el, 0, 0, w, hgt);
    return h.ctx.getImageData(0, 0, w, hgt).data;
}
export function play(h) { if (h.el.paused && !h.ended) h.el.play().catch(() => {}); }
export function pause(h) { h.el.pause(); }
// The next frame's time once it is ready to draw, or -1 at the end.
export function next(h) {
    return new Promise((resolve) => {
        const el = h.el;
        let settled = false;
        const finish = (v) => { if (!settled) { settled = true; el.removeEventListener('ended', ended); resolve(v); } };
        const ended = () => { h.ended = true; finish(-1); };
        el.addEventListener('ended', ended);
        if (el.ended) return ended();
        if (el.requestVideoFrameCallback) el.requestVideoFrameCallback((_, meta) => finish(Math.round(meta.mediaTime * 1000)));
        else setTimeout(() => finish(Math.round(el.currentTime * 1000)), 16);
    });
}
export function close(h) {
    h.el.pause();
    h.el.removeAttribute('src');
    h.el.load();
    URL.revokeObjectURL(h.url);
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn open(view: &[u8], mime: &str) -> Result<JsValue, JsValue>;
    fn info(h: &JsValue) -> js_sys::Array;
    async fn seek(h: &JsValue, ms: f64);
    fn grab(h: &JsValue, w: u32, hgt: u32) -> js_sys::Uint8ClampedArray;
    fn play(h: &JsValue);
    fn pause(h: &JsValue);
    async fn next(h: &JsValue) -> JsValue;
    fn close(h: &JsValue);
}

struct Clip(JsValue);

impl Drop for Clip {
    fn drop(&mut self) {
        close(&self.0);
    }
}

fn mime(input: &AudioInput) -> String {
    match input {
        AudioInput::Held(src) => src.mime().to_string(),
        AudioInput::File(_) => String::new(),
    }
}

async fn load(input: &AudioInput) -> Option<Clip> {
    let bytes = input.read_all().ok()?;
    open(&bytes, &mime(input)).await.ok().map(Clip)
}

/// The canvas's RGBA as the BGRA a frame carries.
fn frame(h: &JsValue, (w, hgt): (u32, u32)) -> Option<image::RgbaImage> {
    let mut px = grab(h, w, hgt).to_vec();
    for p in px.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    image::RgbaImage::from_raw(w, hgt, px)
}

/// The clip's size, length and the frame at `at`, made for a box `within` device pixels.
pub async fn probe(input: AudioInput, within: (f32, f32), at: u64) -> Option<Info> {
    let clip = load(&input).await?;
    let i = info(&clip.0);
    let (w, h) = (i.get(0).as_f64()? as u32, i.get(1).as_f64()? as u32);
    if w == 0 || h == 0 {
        return None;
    }
    if at > 0 {
        seek(&clip.0, at as f64).await;
    }
    let poster = frame(&clip.0, super::pixels_in(within, w, h)).map(|f| Arc::new(RenderImage::new(vec![image::Frame::new(f)])));
    Some(Info {
        w,
        h,
        duration: i.get(2).as_f64().unwrap_or(0.) as u64,
        audio: i.get(3).as_bool().unwrap_or(true),
        poster,
    })
}

/// Frames from `from` on, as the native decoders send them: a full queue holds the player.
pub async fn decode(input: AudioInput, target: Target, from: u64, cmds: Receiver<Cmd>, out: SyncSender<Out>) {
    let Some(clip) = load(&input).await else { return };
    let h = &clip.0;
    let mut epoch = 0;
    let mut start = Some(from);
    let mut held = None;
    // A drag: each target shows once and holds.
    let mut scrubbing = false;
    loop {
        // Only the newest word counts.
        let mut got = held.take().map_or_else(|| cmds.try_recv(), Ok);
        loop {
            match got {
                Ok(Cmd::Seek(ms, e)) => (epoch, start, scrubbing) = (e, Some(ms), false),
                Ok(Cmd::Scrub(ms, e)) => (epoch, start, scrubbing) = (e, Some(ms), true),
                Ok(Cmd::Stop) | Err(TryRecvError::Disconnected) => return,
                Err(TryRecvError::Empty) => break,
            }
            got = cmds.try_recv();
        }
        if scrubbing && start.is_none() {
            vector_core::rt::time::sleep(Duration::from_millis(8)).await;
            continue;
        }
        let reached = start.filter(|_| scrubbing);
        let (pts, image) = if let Some(ms) = start.take() {
            pause(h);
            seek(h, ms as f64).await;
            (ms, frame(h, target.get()))
        } else {
            play(h);
            let t = next(h).await.as_f64().unwrap_or(-1.);
            if t < 0. {
                if out.send(Out::End { epoch }).is_err() {
                    return;
                }
                // Ended: wait for a seek back or the end of the clip.
                loop {
                    match cmds.try_recv() {
                        Ok(c @ (Cmd::Seek(..) | Cmd::Scrub(..))) => {
                            held = Some(c);
                            break;
                        }
                        Ok(Cmd::Stop) | Err(TryRecvError::Disconnected) => return,
                        Err(TryRecvError::Empty) => vector_core::rt::time::sleep(Duration::from_millis(30)).await,
                    }
                }
                continue;
            }
            (t as u64, frame(h, target.get()))
        };
        let Some(image) = image else { continue };
        let mut item = Out::Frame { epoch, pts, image: Frame::Rgba(image) };
        loop {
            match out.try_send(item) {
                Ok(()) => break,
                Err(TrySendError::Disconnected(_)) => return,
                Err(TrySendError::Full(back)) => {
                    pause(h);
                    match cmds.try_recv() {
                        // A seek or stop: handled at the top, this frame is stale.
                        Ok(c) => {
                            held = Some(c);
                            break;
                        }
                        Err(TryRecvError::Disconnected) => return,
                        Err(TryRecvError::Empty) => {}
                    }
                    item = back;
                    vector_core::rt::time::sleep(Duration::from_millis(8)).await;
                }
            }
        }
        if let Some(ms) = reached {
            // A full queue drains within a draw; the bar polls until this arrives.
            while let Err(TrySendError::Full(_)) = out.try_send(Out::Reached { epoch, ms }) {
                vector_core::rt::time::sleep(Duration::from_millis(8)).await;
            }
        }
    }
}
